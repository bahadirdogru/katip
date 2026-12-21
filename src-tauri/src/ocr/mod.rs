//! Metin tanıma (OCR): taranmış PDF sayfalarını ve görüntü dosyalarını Tesseract 5 ve
//! indirilebilir Türkçe modeliyle (tessdata_fast, ~4,5 MB) okur. Metni olan PDF sayfaları
//! olduğu gibi alınır; metinsiz sayfalar hayro ile ~300 DPI gri tonlamalı görüntüye çizilip
//! tanınır. Sayfalar birkaç iş parçacığında, her birinin kendi Tesseract'ıyla tanınır; sayfa
//! sırası korunur. Tanınan metin `duzelt` katmanından geçer (Türkçe harf karışmaları).

mod duzelt;
mod sayfa;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use katip_dilbilgisi::ModelDosyasi;
use tesseract_rs::{TessPageSegMode, TesseractAPI};

use crate::dilbilgisi::DilBilgisiDurumu;
use crate::ice_aktar::{self, IceAktarilan, PdfSayfasi};
use crate::llm::downloader::part_path;

use duzelt::Duzeltici;
pub(crate) use duzelt::{gecerli, gecerli_ya_da_duzeltilebilir};
pub(crate) use sayfa::{pdf_sayfa_sayisi, taranmis_sayfalar};

/// Tesseract Türkçe modeli (tessdata_fast, Apache-2.0).
pub const OCR_MODELI: ModelDosyasi = ModelDosyasi {
    ad: "tur.traineddata",
    url: "https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/87416418657359cb625c412a48b6e1d6d41c29bd/tur.traineddata",
    boyut: 4_550_554,
    sha256: "7393381111e1152420fc4092cb44eef4237580d21b92bf30d7d221aad192c6b7",
};

pub const MODEL_EKSIK: &str = "Metin tanıma modeli kurulu değil.";
pub const IPTAL_EDILDI: &str = "İptal edildi.";
const MESGUL: &str = "Başka bir metin tanıma işi sürüyor.";

/// Tesseract'ın LSTM motoru (fast modeller yalnızca bunu içerir).
const OEM_LSTM: i32 = 1;
/// Taranmış sayfaların çözünürlüğü.
pub(crate) const DPI: u16 = 300;

/// İş parçacığı sayısı: mantıksal çekirdeklerin yarısı, en çok 4.
fn isci_sayisi() -> usize {
    let n = std::thread::available_parallelism().map_or(2, |n| n.get());
    (n / 2).clamp(1, 4)
}

pub struct Ocr {
    dizin: PathBuf,
    /// Süren işi sayfa sınırında durdurur.
    iptal: AtomicBool,
    /// Aynı anda tek iş.
    mesgul: AtomicBool,
}

/// Tanınacak sayfanın kaynağı.
enum Kaynak {
    /// Görüntü dosyası; çok sayfalı TIFF'te sayfaların yerleri (tek sayfada boş)
    Goruntu(Vec<u8>, Vec<u64>),
    Pdf(Arc<Vec<u8>>),
}

/// İş bitince meşgul bayrağını indirir.
struct MesgulBekcisi<'a>(&'a AtomicBool);

impl Drop for MesgulBekcisi<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Ocr {
    pub fn new(dizin: PathBuf) -> Self {
        Self {
            dizin,
            iptal: AtomicBool::new(false),
            mesgul: AtomicBool::new(false),
        }
    }

    pub fn dosya(&self) -> PathBuf {
        self.dizin.join(OCR_MODELI.ad)
    }

    fn kurulu(&self) -> bool {
        std::fs::metadata(self.dosya()).is_ok_and(|m| m.len() == OCR_MODELI.boyut)
    }

    pub fn durum(&self) -> DilBilgisiDurumu {
        DilBilgisiDurumu {
            kurulu: self.kurulu(),
            boyut: OCR_MODELI.boyut,
        }
    }

    pub fn sil(&self) -> Result<(), String> {
        if self.mesgul.load(Ordering::Acquire) {
            return Err(MESGUL.into());
        }
        let dosya = self.dosya();
        let _ = std::fs::remove_file(part_path(&dosya));
        match std::fs::remove_file(&dosya) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("model silinemedi: {e}"))
            }
            _ => Ok(()),
        }
    }

    /// Süren işi iptal eder (o anda tanınan sayfalar bitince durur).
    pub fn iptal_et(&self) {
        self.iptal.store(true, Ordering::Release);
    }

    /// Görüntü dosyasını ya da PDF'i metin tanıma ile aktarır. `ilerleme(biten, toplam)`
    /// her tanınan sayfadan sonra çağrılır.
    pub fn ice_aktar(
        &self,
        yol: &Path,
        ilerleme: &(dyn Fn(usize, usize) + Sync),
    ) -> Result<IceAktarilan, String> {
        if self
            .mesgul
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err(MESGUL.into());
        }
        let _bekci = MesgulBekcisi(&self.mesgul);
        self.iptal.store(false, Ordering::Release);

        if !self.kurulu() {
            return Err(MODEL_EKSIK.into());
        }
        let uzanti = ice_aktar::uzanti(yol);
        let goruntu = ice_aktar::GORUNTU_UZANTILARI.contains(&uzanti.as_str());
        if !goruntu && uzanti != "pdf" {
            return Err(
                "Metin tanıma yalnızca PDF ve görüntü dosyalarında (PNG, JPEG, TIFF, BMP, WebP) kullanılır."
                    .into(),
            );
        }
        let veri = ice_aktar::dosya_oku(yol)?;
        let model = std::fs::read(self.dosya()).map_err(|e| format!("model okunamadı: {e}"))?;

        let (kaynak, sayfalar) = if goruntu {
            let yerler = sayfa::tiff_sayfalari(&veri);
            let sayfalar = (0..yerler.len().max(1))
                .map(|_| PdfSayfasi {
                    metin: String::new(),
                    taranmis: true,
                })
                .collect();
            (Kaynak::Goruntu(veri, yerler), sayfalar)
        } else {
            let veri = Arc::new(veri);
            let sayfalar = ice_aktar::pdf_oku(&veri)?;
            (Kaynak::Pdf(veri), sayfalar)
        };

        let taninacak: Vec<usize> = (0..sayfalar.len())
            .filter(|&i| sayfalar[i].taranmis)
            .collect();
        let taninan = self.tani(&kaynak, &model, &taninacak, ilerleme)?;
        let okunamayan: Vec<usize> = taninacak
            .iter()
            .zip(&taninan)
            .filter(|(_, t)| t.is_none())
            .map(|(&i, _)| i + 1)
            .collect();

        // Paragraflar sayfa sayfa kurulur; sayfa sonunda bölünen paragraf birleştirilir.
        let mut paragraflar = Vec::new();
        // Her paragrafın parçaları: (başladığı yer, metin tanımadan mı geldi).
        let mut parcalar: Vec<Vec<(usize, bool)>> = Vec::new();
        let mut taninan = taninan.into_iter();
        for s in sayfalar {
            let tanima = if s.taranmis {
                taninan.next().flatten()
            } else {
                None
            };
            // Tanınamayan ya da PDF'teki kısa metinden azı okunan sayfada PDF'in metni kalır.
            let (metin, ocr) = match tanima {
                Some(t) if ice_aktar::bosluk_disi(&t) >= ice_aktar::bosluk_disi(&s.metin) => {
                    (t, true)
                }
                _ => (s.metin, false),
            };
            let satirlar: Vec<String> = metin.lines().map(str::to_owned).collect();
            let yeni = ice_aktar::satir_paragraflari(&satirlar, ocr);
            let birlesme = ice_aktar::sayfa_ekle(&mut paragraflar, yeni);
            if let (Some(yer), Some(son)) = (birlesme, parcalar.last_mut()) {
                son.push((yer, ocr));
            }
            parcalar.resize(paragraflar.len(), vec![(0, ocr)]);
        }
        // Düzeltme, sayfa sonunda bölünen sözcükler birleştikten sonra yapılır; PDF'in kendi
        // metnine dokunulmaz.
        let mut duzeltme = 0;
        let duzeltici = Duzeltici::new(paragraflar.iter().map(String::as_str));
        for (p, parcalar) in paragraflar.iter_mut().zip(&parcalar) {
            let (yeni, n) = duzeltici.duzelt(p, |bas, son| tanimadan_mi(parcalar, bas, son));
            *p = yeni;
            duzeltme += n;
        }
        let html = ice_aktar::paragraflari_html(paragraflar);
        let paragraf = ice_aktar::paragraf_say(&html);
        let n = taninacak.len();
        let okunan = n - okunamayan.len();
        let mut not = if n == 0 {
            ice_aktar::PDF_NOTU.to_owned()
        } else if paragraf == 0 {
            format!("Metin tanıma (OCR) ile okundu: {okunan} sayfa, ancak metin bulunamadı.")
        } else {
            format!(
                "Metin tanıma (OCR) ile okundu: {okunan} sayfa, {duzeltme} otomatik düzeltme. Metni gözden geçirin."
            )
        };
        if !okunamayan.is_empty() {
            not.push(' ');
            not.push_str(&okunamayan_notu(&okunamayan));
        }
        Ok(IceAktarilan {
            html,
            ad: ice_aktar::belge_adi(yol),
            paragraf,
            not: Some(not),
            taranmis_sayfa: if goruntu { 0 } else { n },
            duzeltme,
        })
    }

    /// `sayfalar`daki sayfaları paralel tanır; sonuçlar aynı sırayla döner. Tek tek
    /// okunamayan sayfalar `None` olur; hiçbiri okunamadıysa hata döner.
    fn tani(
        &self,
        kaynak: &Kaynak,
        model: &[u8],
        sayfalar: &[usize],
        ilerleme: &(dyn Fn(usize, usize) + Sync),
    ) -> Result<Vec<Option<String>>, String> {
        let toplam = sayfalar.len();
        if toplam == 0 {
            return Ok(Vec::new());
        }
        ilerleme(0, toplam);
        let sonuclar: Vec<Mutex<Option<Result<String, String>>>> =
            (0..toplam).map(|_| Mutex::new(None)).collect();
        let sonraki = AtomicUsize::new(0);
        let biten = AtomicUsize::new(0);
        let hata: Mutex<Option<String>> = Mutex::new(None);
        let dur = || self.iptal.load(Ordering::Acquire) || hata_var(&hata);

        std::thread::scope(|kapsam| {
            for _ in 0..isci_sayisi().min(toplam) {
                kapsam.spawn(|| {
                    let sonuc = (|| -> Result<(), String> {
                        let api = tesseract_kur(model)?;
                        let mut cizici = match kaynak {
                            Kaynak::Pdf(veri) => Some(sayfa::PdfCizici::ac(veri.clone())?),
                            Kaynak::Goruntu(..) => None,
                        };
                        loop {
                            if dur() {
                                return Ok(());
                            }
                            let k = sonraki.fetch_add(1, Ordering::AcqRel);
                            let Some(&no) = sayfalar.get(k) else {
                                return Ok(());
                            };
                            let gri = match (&kaynak, cizici.as_mut()) {
                                (Kaynak::Goruntu(veri, yerler), _) => {
                                    sayfa::goruntu_coz(veri, yerler.get(no).copied())
                                }
                                (Kaynak::Pdf(_), Some(c)) => c.ciz(no),
                                (Kaynak::Pdf(_), None) => unreachable!(),
                            };
                            // Bozuk bir sayfa bütün işi düşürmez.
                            let metin = gri.and_then(|g| sayfa_tani(&api, &g));
                            *sonuclar[k].lock().unwrap_or_else(|e| e.into_inner()) = Some(metin);
                            let n = biten.fetch_add(1, Ordering::AcqRel) + 1;
                            ilerleme(n, toplam);
                        }
                    })();
                    if let Err(e) = sonuc {
                        hata.lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .get_or_insert(e);
                    }
                });
            }
        });

        if let Some(e) = hata.into_inner().unwrap_or_else(|e| e.into_inner()) {
            return Err(e);
        }
        if self.iptal.load(Ordering::Acquire) {
            return Err(IPTAL_EDILDI.into());
        }
        let sonuclar: Vec<Result<String, String>> = sonuclar
            .into_iter()
            .map(|s| {
                s.into_inner()
                    .unwrap_or_else(|e| e.into_inner())
                    .unwrap_or_else(|| Err("metin tanıma tamamlanamadı".to_owned()))
            })
            .collect();
        if let (Some(Err(e)), true) = (sonuclar.first(), sonuclar.iter().all(Result::is_err)) {
            return Err(e.clone());
        }
        Ok(sonuclar.into_iter().map(Result::ok).collect())
    }
}

/// Paragrafın `bas..son` aralığı bütünüyle metin tanımadan mı geldi.
fn tanimadan_mi(parcalar: &[(usize, bool)], bas: usize, son: usize) -> bool {
    parcalar.iter().enumerate().all(|(i, &(yer, ocr))| {
        let bitis = parcalar.get(i + 1).map_or(usize::MAX, |p| p.0);
        ocr || yer >= son || bitis <= bas
    })
}

/// "2 sayfa okunamadı (12, 280)." (en çok on numara yazılır)
fn okunamayan_notu(sayfalar: &[usize]) -> String {
    let nolar: Vec<String> = sayfalar.iter().take(10).map(usize::to_string).collect();
    let kalan = if sayfalar.len() > 10 { ", …" } else { "" };
    format!(
        "{} sayfa okunamadı ({}{kalan}).",
        sayfalar.len(),
        nolar.join(", ")
    )
}

fn hata_var(hata: &Mutex<Option<String>>) -> bool {
    hata.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

/// Tesseract'ı model verisinden (bellekten) kurar: dosya yolu Tesseract'a hiç verilmez,
/// böylece ASCII dışı kullanıcı adlı yollar (C:\Users\Bahadır\...) sorun çıkarmaz.
pub(crate) fn tesseract_kur(model: &[u8]) -> Result<TesseractAPI, String> {
    let boyut = i32::try_from(model.len()).map_err(|_| "model dosyası çok büyük".to_owned())?;
    let api = TesseractAPI::new();
    api.init_5(model, boyut, "tur", OEM_LSTM, &[])
        .map_err(|e| format!("metin tanıma başlatılamadı: {e}"))?;
    // API'nin varsayılanı tek blok kipidir; iki sütunda ve açık kitapta satırlar karışır.
    api.set_page_seg_mode(TessPageSegMode::PSM_AUTO)
        .map_err(|e| format!("metin tanıma ayarlanamadı: {e}"))?;
    // Sözcükler arası boşluklar tek boşluğa iner (sütun hizası değil, düz yazı).
    api.set_variable("preserve_interword_spaces", "0")
        .map_err(|e| format!("metin tanıma ayarlanamadı: {e}"))?;
    Ok(api)
}

/// Gri tonlamalı tek sayfayı tanır.
pub(crate) fn sayfa_tani(api: &TesseractAPI, gri: &image::GrayImage) -> Result<String, String> {
    let (g, y) = gri.dimensions();
    let (g, y) = (
        i32::try_from(g).map_err(|_| "görüntü çok büyük")?,
        i32::try_from(y).map_err(|_| "görüntü çok büyük")?,
    );
    api.set_image(gri.as_raw(), g, y, 1, g)
        .map_err(|e| format!("görüntü metin tanımaya verilemedi: {e}"))?;
    let _ = api.set_source_resolution(i32::from(DPI));
    api.get_utf8_text()
        .map_err(|e| format!("metin tanınamadı: {e}"))
}

#[cfg(test)]
mod tests;
