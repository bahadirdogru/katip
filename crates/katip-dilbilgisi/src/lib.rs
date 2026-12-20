//! Katip'in LLM'siz Türkçe dil bilgisi denetimi.
//!
//! GECTurk dizi etiketleyicisi (`GGLab/gec-tr-seq-tagger`, Apache-2.0) hatalı
//! kelimeyi ve hatanın türünü bulur; düzeltmeyi `kurallar` üretir. Ağırlıklar
//! pakete girmez, [`MODEL`] ile tanımlı tek dosya olarak indirilir. Çıkarım
//! saf Rust'tır (candle, yalnızca işlemci); ek çalıştırıcı gerekmez.
//!
//! [`Siralayici`] aynı BERT gövdesinin maskeli dil modeli başlığıyla (BERTurk,
//! MIT) eş anlamlıları cümleye uygunluğuna göre sıralar; o da ayrı indirilir.
//!
//! Aynı gövdeyle çalışan, ayrı indirilen öteki modeller:
//! - [`Varlikci`]: kişi, yer ve kurum adları; [`dizin`] kitap boyunca ad dizini.
//! - [`Noktalayici`]: eksik virgül, nokta ve soru işareti önerileri.
//! - [`Duygucu`]: paragrafın olumlu–olumsuz tonu (sıfır-atış çıkarım).

mod baglam;
mod duygu;
mod kurallar;
mod model;
mod noktalama;
mod parcala;
mod siniflama;
mod varlik;

use std::path::Path;

pub use baglam::{cumle_sinirla, Siralayici, BAGLAM_MODELI};
pub use duygu::{Duygucu, DUYGU_MODELI};
pub use noktalama::{
    NoktalamaOnerisi, NoktalamaTuru, Noktalayici, CUMLE_SONU_ESIGI, NOKTALAMA_MODELI, SORU_ESIGI,
    VIRGUL_ESIGI,
};
pub use varlik::{dizin, DizinKaydi, Varlik, VarlikTuru, Varlikci, VARLIK_MODELI};

use akana_core::TurkishMorphology;
use kurallar::Bilinen;

/// İndirilecek model dosyası (sürümü sabitlenmiştir).
pub struct ModelDosyasi {
    pub ad: &'static str,
    pub url: &'static str,
    pub boyut: u64,
    pub sha256: &'static str,
}

pub const MODEL: ModelDosyasi = ModelDosyasi {
    ad: "gec-tr-seq-tagger.bin",
    url: "https://huggingface.co/GGLab/gec-tr-seq-tagger/resolve/96fe05e71a8f52c951004fd41a800f487d3d2ab6/pytorch_model.bin",
    boyut: 440_256_301,
    sha256: "7946f2feb1e8fb3b7be28385916b7492e3a9eaf5e19a69f79bba271ae6870a94",
};

pub(crate) const CLS: u32 = 2;
pub(crate) const SEP: u32 = 3;
/// Daha uzun "kelimeler" çözümleyiciye verilmez (yapıştırılmış çöp metin).
const EN_UZUN_KELIME: usize = 80;
/// Bulunma ekinin ayrı yazılması; doğru yazılmış “de/da”yı da sık işaretler.
pub const KURAL_AYRI_DE: u8 = 6;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Etiket {
    /// 0: hata yok, 1–25: GECTurk kuralı.
    pub kural: u8,
    pub guven: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bulgu {
    /// Metindeki yeri, UTF-16 birimi (JavaScript dizini) olarak.
    pub bas: usize,
    pub son: usize,
    pub asil: String,
    pub oneri: String,
    pub kural: u8,
    pub aciklama: &'static str,
    pub guven: f32,
}

pub struct Denetleyici {
    parcalayici: parcala::Parcalayici,
    model: model::Etiketleyici,
}

/// Boşlukla ayrılmış kelime: modele giden biçimi ve noktalamasız çekirdeği.
struct Kelime {
    /// Çekirdeğin metindeki bayt aralığı.
    bas: usize,
    son: usize,
    /// Kesme ve tırnakları tekleştirilmiş tam biçim (model girdisi).
    tam: String,
    /// Çekirdeğin kesmesi tekleştirilmiş biçimi.
    cekirdek: String,
    onu_temiz: bool,
    sonu_temiz: bool,
    satir_sonu: bool,
}

fn tekle(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '’' | '‘' | 'ʼ' | '´' | '`' => '\'',
            '“' | '”' | '„' => '"',
            _ => c,
        })
        .collect()
}

fn kelimeler(metin: &str) -> Vec<Kelime> {
    let mut out: Vec<Kelime> = Vec::new();
    let mut yer = 0;
    for parca in metin.split(char::is_whitespace) {
        let bas = yer;
        yer += parca.len();
        let ayirici = metin[yer..].chars().next();
        yer += ayirici.map_or(0, char::len_utf8);
        if !parca.is_empty() {
            let harf = |c: char| c.is_alphanumeric();
            let i = parca.find(harf).unwrap_or(0);
            let j = parca
                .char_indices()
                .rev()
                .find(|(_, c)| harf(*c))
                .map_or(0, |(j, c)| j + c.len_utf8());
            out.push(Kelime {
                bas: bas + i,
                son: bas + j,
                tam: tekle(parca),
                cekirdek: tekle(&parca[i..j.max(i)]),
                onu_temiz: i == 0 && j > 0,
                sonu_temiz: j == parca.len(),
                satir_sonu: false,
            });
        }
        if ayirici == Some('\n') {
            if let Some(k) = out.last_mut() {
                k.satir_sonu = true;
            }
        }
    }
    out
}

/// Bu kelimeden sonra yeni cümle başlıyor mu?
fn cumle_biter(k: &Kelime, sonraki: Option<&Kelime>) -> bool {
    let Some(sonraki) = sonraki else { return true };
    if k.satir_sonu {
        return true;
    }
    let son = k.tam.trim_end_matches(['"', '\'', ')', ']', '»']);
    if !son.ends_with(['.', '!', '?', '…']) {
        return false;
    }
    let kucuk_surer = sonraki
        .cekirdek
        .chars()
        .next()
        .is_some_and(char::is_lowercase);
    // "Dr.", "A." gibi kısaltmalar ve "3." gibi sıra sayıları cümle bitirmez.
    let kisaltma = son.ends_with('.')
        && !son.ends_with("..")
        && (k.cekirdek.chars().count() <= 2 || k.cekirdek.chars().all(|c| c.is_ascii_digit()));
    !kucuk_surer && !kisaltma
}

/// Kuralın önerilmesi için gereken en düşük güven.
fn esik(kural: u8, kelime: &str) -> f32 {
    match kural {
        // Düzeltmesi sabit kalıba bağlı olanlar: yanlış alarm veremez.
        4 | 8 | 10 | 22 => 0.5,
        1 if kurallar::kucuk(kelime) == "yada" => 0.5,
        3 => 0.7,
        _ => 0.9,
    }
}

impl Denetleyici {
    pub fn yukle(dosya: &Path) -> Result<Self, String> {
        Ok(Self {
            parcalayici: parcala::Parcalayici::new(),
            model: model::Etiketleyici::yukle(dosya, model::SINIF)
                .map_err(|e| format!("dil bilgisi modeli açılamadı: {e}"))?,
        })
    }

    /// Bir cümlenin kelimelerini etiketler. Modelin sınırını aşan cümle bölünür.
    pub fn etiketle(&self, kelimeler: &[&str]) -> Result<Vec<Etiket>, String> {
        let mut out = Vec::with_capacity(kelimeler.len());
        let mut parcalar = vec![CLS];
        let mut ilkler: Vec<Option<usize>> = Vec::new();
        for k in kelimeler {
            let mut p = self.parcalayici.kelime(k);
            p.truncate(model::EN_COK_PARCA - 2);
            if parcalar.len() + p.len() + 1 > model::EN_COK_PARCA {
                self.calistir(&mut parcalar, &mut ilkler, &mut out)?;
            }
            // Etiket kelimenin ilk parçasındadır; baştaki tırnak vb. atlanır.
            let onek = k
                .find(char::is_alphanumeric)
                .map(|i| self.parcalayici.kelime(&k[..i]).len());
            ilkler.push(onek.filter(|n| *n < p.len()).map(|n| parcalar.len() + n));
            parcalar.extend(p);
        }
        self.calistir(&mut parcalar, &mut ilkler, &mut out)?;
        Ok(out)
    }

    fn calistir(
        &self,
        parcalar: &mut Vec<u32>,
        ilkler: &mut Vec<Option<usize>>,
        out: &mut Vec<Etiket>,
    ) -> Result<(), String> {
        const YOK: Etiket = Etiket {
            kural: 0,
            guven: 1.0,
        };
        if parcalar.len() > 1 {
            parcalar.push(SEP);
            let olasilik = self
                .model
                .olasiliklar(parcalar)
                .map_err(|e| format!("dil bilgisi denetimi çalışmadı: {e}"))?;
            // Kelimenin etiketi ilk parçasınınkidir (model böyle eğitildi).
            out.extend(ilkler.iter().map(|i| {
                i.and_then(|i| {
                    olasilik[i]
                        .iter()
                        .enumerate()
                        .max_by(|a, b| a.1.total_cmp(b.1))
                })
                .map_or(YOK, |(s, g)| Etiket {
                    kural: s as u8,
                    guven: *g,
                })
            }));
        } else {
            out.extend(ilkler.iter().map(|_| YOK));
        }
        parcalar.truncate(1);
        ilkler.clear();
        Ok(())
    }

    /// Metni cümle cümle denetler. `ayri_de`, 6. kuralı (ayrı yazılmış bulunma
    /// eki) da önerir. Dönen aralıklar sıralıdır ve çakışmaz.
    pub fn denetle(
        &self,
        metin: &str,
        ayri_de: bool,
        motor: &TurkishMorphology,
    ) -> Result<Vec<Bulgu>, String> {
        let bilinen: Bilinen = &|k| gecerli(motor, k);
        let hepsi = kelimeler(metin);
        let mut bulgular = Vec::new();
        let mut utf16 = Utf16::new(metin);
        let mut bas = 0;
        for i in 0..hepsi.len() {
            if !cumle_biter(&hepsi[i], hepsi.get(i + 1)) {
                continue;
            }
            let cumle = &hepsi[bas..=i];
            bas = i + 1;
            let tamlar: Vec<&str> = cumle.iter().map(|k| k.tam.as_str()).collect();
            let etiketler = self.etiketle(&tamlar)?;
            for (ilk, son, oneri, e) in cumle_onerileri(cumle, &etiketler, ayri_de, bilinen) {
                let (b, s) = (cumle[ilk].bas, cumle[son].son);
                bulgular.push(Bulgu {
                    bas: utf16.cevir(b),
                    son: utf16.cevir(s),
                    asil: metin[b..s].to_owned(),
                    oneri,
                    kural: e.kural,
                    aciklama: kurallar::aciklama(e.kural),
                    guven: e.guven,
                });
            }
        }
        Ok(bulgular)
    }
}

/// Kelime Türkçede bu yazımla var mı? Çözümleyici "başlıyacak" gibi daralmış
/// biçimleri de hoş görür; bu yüzden çözümün yüzeyi yazımla karşılaştırılır.
fn gecerli(motor: &TurkishMorphology, kelime: &str) -> bool {
    let duz = |s: &str| -> String {
        kurallar::kucuk(s)
            .chars()
            .filter(|c| *c != '\'')
            .map(|c| match c {
                'â' => 'a',
                'î' => 'i',
                'û' => 'u',
                _ => c,
            })
            .collect()
    };
    let aranan = duz(kelime);
    !aranan.is_empty()
        && kelime.chars().count() <= EN_UZUN_KELIME
        && motor.analyze(kelime).iter().any(|p| {
            let ekler = p.analysis.split_once("] ").map_or("", |(_, e)| e);
            let yuzey: String = ekler
                .split(['+', '|'])
                .filter_map(|e| e.split('→').next()?.rsplit_once(':'))
                .map(|(bicim, _)| bicim)
                .collect();
            duz(&yuzey) == aranan
        })
}

fn cumle_onerileri(
    cumle: &[Kelime],
    etiketler: &[Etiket],
    ayri_de: bool,
    bilinen: Bilinen,
) -> Vec<(usize, usize, String, Etiket)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < cumle.len() {
        let (k, e) = (&cumle[i], etiketler[i]);
        i += 1;
        if e.kural == 0
            || e.guven < esik(e.kural, &k.cekirdek)
            || k.cekirdek.is_empty()
            || (e.kural == KURAL_AYRI_DE && !ayri_de)
        {
            continue;
        }
        if kurallar::birlestirir(e.kural) {
            // İki kelime de aynı kuralla işaretlenmeli ve arada noktalama olmamalı.
            let Some(k2) = cumle.get(i).filter(|k2| {
                etiketler[i].kural == e.kural
                    && k.sonu_temiz
                    && k2.onu_temiz
                    && !k2.cekirdek.is_empty()
            }) else {
                continue;
            };
            if let Some(o) = kurallar::iki(e.kural, &k.cekirdek, &k2.cekirdek, i == 1, bilinen) {
                out.push((i - 1, i, o, e));
                i += 1;
            }
        } else if let Some(o) = kurallar::tek(e.kural, &k.cekirdek, i == 1, bilinen) {
            out.push((i - 1, i - 1, o, e));
        }
    }
    out
}

/// Artan bayt konumlarını UTF-16 konumuna çevirir.
struct Utf16<'a> {
    metin: &'a str,
    bayt: usize,
    birim: usize,
}

impl<'a> Utf16<'a> {
    fn new(metin: &'a str) -> Self {
        Self {
            metin,
            bayt: 0,
            birim: 0,
        }
    }

    fn cevir(&mut self, bayt: usize) -> usize {
        self.birim += self.metin[self.bayt..bayt].encode_utf16().count();
        self.bayt = bayt;
        self.birim
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cekirdekler(metin: &str) -> Vec<String> {
        kelimeler(metin).into_iter().map(|k| k.cekirdek).collect()
    }

    /// Cümle sonu sayılan kelimelerin sıraları.
    fn sonlar(metin: &str) -> Vec<usize> {
        let k = kelimeler(metin);
        (0..k.len())
            .filter(|&i| cumle_biter(&k[i], k.get(i + 1)))
            .collect()
    }

    #[test]
    fn kelimelere_ayirir() {
        assert_eq!(
            cekirdekler("“Ayşe’de   geldi,”\n— dedi..."),
            ["Ayşe'de", "geldi", "", "dedi"]
        );
        assert!(kelimeler(" \n ").is_empty());
    }

    #[test]
    fn cumlelere_ayirir() {
        assert_eq!(sonlar("Geldi. Gitti! Kaldı"), [0, 1, 2]);
        assert_eq!(sonlar("“Gel!” dedi. Sonra gitti."), [1, 3]);
        assert_eq!(sonlar("Dr. Ali 3. Kata çıktı."), [4]);
        assert_eq!(sonlar("Başlık\nMetin burada"), [0, 2]);
    }

    fn etiket(kural: u8, guven: f32) -> Etiket {
        Etiket { kural, guven }
    }

    #[test]
    fn oneriler_suzulur() {
        let motor = TurkishMorphology::new();
        let b: Bilinen = &|k| gecerli(&motor, k);
        let k = kelimeler("Kitabım sen de kalmış babasıda.");
        let e = [
            etiket(0, 1.0),
            etiket(6, 1.0),
            etiket(6, 1.0),
            etiket(0, 1.0),
            etiket(1, 0.99),
        ];
        let oneriler = |e: &[Etiket], de| -> Vec<String> {
            cumle_onerileri(&k, e, de, b)
                .into_iter()
                .map(|o| o.2)
                .collect()
        };
        assert_eq!(oneriler(&e, true), ["sende", "babası da"]);
        assert_eq!(oneriler(&e, false), ["babası da"]);
        let mut dusuk = e;
        dusuk[4].guven = 0.6;
        assert!(oneriler(&dusuk, false).is_empty());
        // Yalnız ilk kelimesi işaretli birleştirme önerilmez.
        let mut tek = e;
        tek[2].kural = 0;
        assert_eq!(oneriler(&tek, true), ["babası da"]);
    }

    #[test]
    fn gecerli_daralmis_yazimi_kabul_etmez() {
        let m = TurkishMorphology::new();
        for k in [
            "başlayacak",
            "kitabı",
            "Kanununda",
            "İstanbul'da",
            "hikâye",
            "hikaye",
        ] {
            assert!(gecerli(&m, k), "{k}");
        }
        for k in ["başlıyacak", "kitapı", "", "asdfg", &"a".repeat(200)] {
            assert!(!gecerli(&m, k), "{k}");
        }
    }

    #[test]
    fn utf16_konumu() {
        let m = "😀 İyi günler";
        let mut u = Utf16::new(m);
        assert_eq!(u.cevir(m.find("İyi").unwrap()), 3);
        assert_eq!(u.cevir(m.find("günler").unwrap()), 7);
    }

    /// Gerçek ağırlıklarla uçtan uca; dosya yoksa atlanır:
    /// `KATIP_GEC_MODEL=<yol> cargo test --release`
    #[test]
    fn gercek_model() {
        let Ok(yol) = std::env::var("KATIP_GEC_MODEL") else {
            eprintln!("KATIP_GEC_MODEL yok, atlandı");
            return;
        };
        let d = Denetleyici::yukle(yol.as_ref()).unwrap();
        let m = TurkishMorphology::new();
        let metin = "😀 Bende seninle gelmek istiyorum. Akşama bize geliyormusun?\n“Hiç bir şey eskisi gibi değildi,” dedi. Ahmet de Ayşe de bu işe razı değildi.";
        let b = d.denetle(metin, false, &m).unwrap();
        let ozet: Vec<_> = b
            .iter()
            .map(|x| (x.asil.as_str(), x.oneri.as_str()))
            .collect();
        assert_eq!(
            ozet,
            [
                ("Bende", "Ben de"),
                ("geliyormusun", "geliyor musun"),
                ("Hiç bir", "Hiçbir")
            ]
        );
        let u: Vec<u16> = metin.encode_utf16().collect();
        for x in &b {
            assert_eq!(String::from_utf16(&u[x.bas..x.son]).unwrap(), x.asil);
        }
        assert!(d.denetle("", true, &m).unwrap().is_empty());
        // 512 parçayı aşan tek cümle bölünerek işlenir.
        assert!(d.denetle(&"uzun cümle ".repeat(900), true, &m).is_ok());
        assert!(d.denetle(&"-".repeat(3000), true, &m).is_ok());
    }
}
