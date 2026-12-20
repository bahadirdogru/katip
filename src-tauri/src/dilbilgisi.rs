//! İndirilebilir küçük modellerin yaşam döngüsü: GECTurk (dil bilgisi denetimi)
//! ve BERTurk (eş anlamlıları cümleye göre sıralama); öteki modeller
//! `cozumleme` modülündedir. Çıkarım `katip-dilbilgisi`
//! kitaplığındadır. Model ilk kullanımda yüklenir (~½ sn), bir süre
//! kullanılmayınca bellekten bırakılır.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use katip_dilbilgisi::{Denetleyici, ModelDosyasi, Siralayici, BAGLAM_MODELI, MODEL};
use serde::Serialize;
use sha2::{Digest as _, Sha256};

use crate::dil;
use crate::llm::downloader::{
    download_resumable, part_path, DownloadProgress, ProgressFn, ResumableDownload,
};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DilBilgisiDurumu {
    pub kurulu: bool,
    /// İndirilecek (ya da kurulu) model dosyasının boyutu.
    pub boyut: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DilBilgisiBulgusu {
    /// Metindeki yeri (UTF-16 dizini).
    pub bas: usize,
    pub son: usize,
    pub asil: String,
    pub oneri: String,
    pub aciklama: &'static str,
}

/// İndirilebilir bir modelin türü: dosyası ve nasıl yükleneceği.
pub trait YerelModelTuru: Sized {
    const DOSYA: &'static ModelDosyasi;
    /// Model kurulu değilken kullanılmak istenince verilen hata.
    const EKSIK: &'static str;
    fn yukle(dosya: &Path) -> Result<Self, String>;
}

impl YerelModelTuru for Denetleyici {
    const DOSYA: &'static ModelDosyasi = &MODEL;
    const EKSIK: &'static str = "Dil bilgisi modeli kurulu değil; Ayarlar'dan indirin.";
    fn yukle(dosya: &Path) -> Result<Self, String> {
        Denetleyici::yukle(dosya)
    }
}

impl YerelModelTuru for Siralayici {
    const DOSYA: &'static ModelDosyasi = &BAGLAM_MODELI;
    const EKSIK: &'static str = "Bağlam modeli (BERTurk) kurulu değil; Ayarlar'dan indirin.";
    fn yukle(dosya: &Path) -> Result<Self, String> {
        Siralayici::yukle(dosya)
    }
}

pub struct YerelModel<T> {
    dizin: PathBuf,
    model: Mutex<Option<T>>,
    /// Kaçıncı kullanımda olunduğu; boşta bırakma bununla anlaşılır.
    sira: AtomicU64,
}

pub type DilBilgisi = YerelModel<Denetleyici>;
pub type BaglamSiralama = YerelModel<Siralayici>;

impl<T: YerelModelTuru> YerelModel<T> {
    pub fn new(dizin: PathBuf) -> Self {
        Self {
            dizin,
            model: Mutex::new(None),
            sira: AtomicU64::new(0),
        }
    }

    pub fn dosya(&self) -> PathBuf {
        self.dizin.join(T::DOSYA.ad)
    }

    fn kilit(&self) -> MutexGuard<'_, Option<T>> {
        self.model.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn kurulu(&self) -> bool {
        std::fs::metadata(self.dosya()).is_ok_and(|m| m.len() == T::DOSYA.boyut)
    }

    pub fn durum(&self) -> DilBilgisiDurumu {
        DilBilgisiDurumu {
            kurulu: self.kurulu(),
            boyut: T::DOSYA.boyut,
        }
    }

    pub fn sira(&self) -> u64 {
        self.sira.load(Ordering::Acquire)
    }

    /// Modeli (gerekirse yükleyerek) kullanır.
    pub(crate) fn kullan<R>(&self, f: impl FnOnce(&T) -> Result<R, String>) -> Result<R, String> {
        let mut model = self.kilit();
        self.sira.fetch_add(1, Ordering::AcqRel);
        if model.is_none() {
            if !self.kurulu() {
                return Err(T::EKSIK.into());
            }
            *model = Some(T::yukle(&self.dosya())?);
        }
        f(model.as_ref().ok_or("model yüklenemedi")?)
    }

    /// `sira`dan sonra kullanılmadıysa modeli bellekten bırakır.
    pub fn bosta_birak(&self, sira: u64) {
        let mut model = self.kilit();
        if self.sira() == sira {
            *model = None;
        }
    }

    pub fn sil(&self) -> Result<(), String> {
        let mut model = self.kilit();
        *model = None;
        let dosya = self.dosya();
        let _ = std::fs::remove_file(part_path(&dosya));
        match std::fs::remove_file(&dosya) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("model silinemedi: {e}"))
            }
            _ => Ok(()),
        }
    }
}

impl DilBilgisi {
    pub fn denetle(
        &self,
        metinler: &[String],
        ayri_de: bool,
    ) -> Result<Vec<Vec<DilBilgisiBulgusu>>, String> {
        self.kullan(|denetleyici| {
            metinler
                .iter()
                .map(|metin| {
                    let bulgular = denetleyici.denetle(metin, ayri_de, dil::motor())?;
                    Ok(bulgular
                        .into_iter()
                        .map(|b| DilBilgisiBulgusu {
                            bas: b.bas,
                            son: b.son,
                            asil: b.asil,
                            oneri: b.oneri,
                            aciklama: b.aciklama,
                        })
                        .collect())
                })
                .collect()
        })
    }
}

/// Cümleye göre sıralanmış bir eş anlamlı.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SiraliAday {
    /// Sözlükteki biçimi.
    pub kelime: String,
    /// Hedefin ekleriyle çekimlenmiş biçimi (hedef çekimliyse ve üretilebildiyse).
    pub bicim: Option<String>,
    /// Büyük olan daha uygun; puanlanamadıysa yok.
    pub puan: Option<f32>,
}

/// Bir sıralamada en çok bu kadar aday puanlanır; kalanlar sözlük sırasıyla ardına eklenir.
const EN_COK_ADAY: usize = 60;

impl BaglamSiralama {
    /// `adaylar`ı, metinde `once` + hedef + `sonra` sırasıyla duran hedefin
    /// yerine ne kadar oturduklarına göre sıralar. `kok` verilirse ve hedef ondan
    /// farklıysa adaylar hedefin ekleriyle çekimlenerek puanlanır.
    pub fn sirala(
        &self,
        once: &str,
        sonra: &str,
        kelime: &str,
        kok: Option<&str>,
        adaylar: &[String],
    ) -> Result<Vec<SiraliAday>, String> {
        let n = adaylar.len().min(EN_COK_ADAY);
        let bicimler: Vec<Option<String>> = match kok {
            // Hedef yalın hâldeyse uyarla adayların kendisini döner; o zaman biçim yok.
            Some(kok) => dil::uyarla(kelime, kok, &adaylar[..n])
                .into_iter()
                .zip(&adaylar[..n])
                .map(|(b, a)| b.filter(|b| b != a))
                .collect(),
            None => vec![None; n],
        };
        let buyuk = kelime.chars().next().is_some_and(char::is_uppercase);
        let yuzeyler: Vec<String> = adaylar[..n]
            .iter()
            .zip(&bicimler)
            .map(|(a, b)| buyuk_harfi_koru(b.as_deref().unwrap_or(a), buyuk))
            .collect();
        let puanlar = self.kullan(|s| s.puanla(once, sonra, &yuzeyler))?;
        let mut v: Vec<SiraliAday> = adaylar[..n]
            .iter()
            .zip(bicimler)
            .zip(puanlar)
            .map(|((kelime, bicim), puan)| SiraliAday {
                kelime: kelime.clone(),
                bicim,
                puan,
            })
            .collect();
        // Kararlı sıralama: puanlanamayanlar sözlük sırasıyla sona.
        v.sort_by(|a, b| match (a.puan, b.puan) {
            (Some(x), Some(y)) => y.total_cmp(&x),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        });
        v.extend(adaylar[n..].iter().map(|k| SiraliAday {
            kelime: k.clone(),
            bicim: None,
            puan: None,
        }));
        Ok(v)
    }
}

/// Cümle başındaki hedefin yerine geçecek aday da büyük harfle başlar (BERTurk büyük/küçük harfe duyarlı).
fn buyuk_harfi_koru(s: &str, buyuk: bool) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(ilk) if buyuk => {
            let ilk: String = match ilk {
                'i' => "İ".into(),
                'ı' => "I".into(),
                _ => ilk.to_uppercase().collect(),
            };
            ilk + c.as_str()
        }
        _ => s.to_string(),
    }
}

/// Modeli indirir ve özetini doğrular; özet tutmazsa dosya silinir.
pub async fn indir(
    hedef: PathBuf,
    model: &'static ModelDosyasi,
    report: &ProgressFn,
) -> Result<(), String> {
    if let Some(dizin) = hedef.parent() {
        tokio::fs::create_dir_all(dizin)
            .await
            .map_err(|e| format!("dizin oluşturulamadı: {e}"))?;
    }
    download_resumable(
        &ResumableDownload {
            url: model.url,
            dest: &hedef,
            token: "",
            expected_total: model.boyut,
            http_error_label: "sunucu hatası",
        },
        report,
    )
    .await?;
    report(DownloadProgress::new(
        "Doğrulanıyor...",
        99,
        model.boyut,
        model.boyut,
    ));
    tokio::task::spawn_blocking(move || dogrula(&hedef, model.sha256))
        .await
        .map_err(|e| format!("iç hata: {e}"))?
}

fn dogrula(dosya: &Path, beklenen: &str) -> Result<(), String> {
    let ozet = (|| -> std::io::Result<String> {
        let mut f = std::fs::File::open(dosya)?;
        let mut ozet = Sha256::new();
        let mut tampon = vec![0u8; 1 << 20];
        loop {
            let n = f.read(&mut tampon)?;
            if n == 0 {
                return Ok(format!("{:x}", ozet.finalize()));
            }
            ozet.update(&tampon[..n]);
        }
    })()
    .map_err(|e| format!("model doğrulanamadı: {e}"))?;
    if ozet == beklenen {
        return Ok(());
    }
    let _ = std::fs::remove_file(dosya);
    Err("İndirilen model bozuk çıktı ve silindi; yeniden indirin.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kurulu_degilken() {
        let tmp = tempfile::tempdir().unwrap();
        let d = DilBilgisi::new(tmp.path().join("dilbilgisi"));
        assert!(!d.durum().kurulu);
        let hata = d.denetle(&["Metin.".into()], false).unwrap_err();
        assert!(hata.contains("Ayarlar"), "{hata}");
        d.sil().unwrap();
        // Yarım ya da yabancı dosya kurulu sayılmaz; silme onu da temizler.
        std::fs::create_dir_all(tmp.path().join("dilbilgisi")).unwrap();
        std::fs::write(d.dosya(), "x").unwrap();
        assert!(!d.durum().kurulu);
        d.sil().unwrap();
        assert!(!d.dosya().exists());
    }

    #[test]
    fn bozuk_dosya_silinir() {
        let tmp = tempfile::tempdir().unwrap();
        let dosya = tmp.path().join("m.bin");
        std::fs::write(&dosya, "abc").unwrap();
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        dogrula(&dosya, abc).unwrap();
        assert!(dosya.exists());
        assert!(dogrula(&dosya, MODEL.sha256).is_err());
        assert!(!dosya.exists());
    }

    #[test]
    fn baglam_kurulu_degilken() {
        let tmp = tempfile::tempdir().unwrap();
        let b = BaglamSiralama::new(tmp.path().join("baglam"));
        assert!(!b.durum().kurulu);
        assert_eq!(b.durum().boyut, BAGLAM_MODELI.boyut);
        let hata = b.sirala("A ", " b.", "c", None, &["d".into()]).unwrap_err();
        assert!(hata.contains("BERTurk"), "{hata}");
        b.sil().unwrap();
    }

    #[test]
    fn buyuk_harf() {
        assert_eq!(buyuk_harfi_koru("ince", true), "İnce");
        assert_eq!(buyuk_harfi_koru("ılık", true), "Ilık");
        assert_eq!(buyuk_harfi_koru("şirin", true), "Şirin");
        assert_eq!(buyuk_harfi_koru("şirin", false), "şirin");
    }

    /// Gerçek modelle: `KATIP_BERTURK_DIZIN`, `bert-base-turkish-cased.safetensors` dosyasını içeren dizin.
    #[test]
    fn gercek_baglam_modeli() {
        let Ok(dizin) = std::env::var("KATIP_BERTURK_DIZIN") else {
            eprintln!("KATIP_BERTURK_DIZIN yok, atlandı");
            return;
        };
        let b = BaglamSiralama::new(dizin.into());
        assert!(b.durum().kurulu);
        let ad: Vec<String> = ["ciddi", "kilolu", "yavaş"].map(String::from).into();
        let v = b
            .sirala(
                "Yaşlı adam ",
                " adımlarla yürüyordu.",
                "ağır",
                Some("ağır"),
                &ad,
            )
            .unwrap();
        assert_eq!(v[0].kelime, "yavaş");
        assert!(v.iter().all(|a| a.bicim.is_none() && a.puan.is_some()));
        // Çekimli hedef: adaylar hedefin ekleriyle puanlanır.
        let ad: Vec<String> = ["yoksul", "hasta"].map(String::from).into();
        let v = b
            .sirala("Kapıda ", " oturuyordu.", "fakirler", Some("fakir"), &ad)
            .unwrap();
        assert_eq!(v[0].bicim.as_deref(), Some("yoksullar"));
    }

    /// Gerçek modelle: `KATIP_GEC_DIZIN`, `gec-tr-seq-tagger.bin` dosyasını içeren dizin.
    #[test]
    fn gercek_model() {
        let Ok(dizin) = std::env::var("KATIP_GEC_DIZIN") else {
            eprintln!("KATIP_GEC_DIZIN yok, atlandı");
            return;
        };
        let d = DilBilgisi::new(dizin.into());
        assert!(d.durum().kurulu);
        dogrula(&d.dosya(), MODEL.sha256).unwrap();
        let b = d
            .denetle(
                &["Bu kitabı okudunmu?".into(), "Her şey yolunda.".into()],
                false,
            )
            .unwrap();
        assert_eq!(b[0][0].oneri, "okudun mu");
        assert!(b[1].is_empty());
        let sira = d.sira();
        d.bosta_birak(sira - 1);
        assert!(d.kilit().is_some());
        d.bosta_birak(sira);
        assert!(d.kilit().is_none());
    }
}
