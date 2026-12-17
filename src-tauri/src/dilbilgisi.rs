//! LLM'siz dil bilgisi denetimi: indirilebilir GECTurk modelinin yaşam döngüsü.
//! Çıkarım ve kurallar `katip-dilbilgisi` kitaplığındadır. Model ilk denetimde
//! yüklenir (~½ sn), bir süre kullanılmayınca bellekten bırakılır.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use katip_dilbilgisi::{Denetleyici, MODEL};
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

pub struct DilBilgisi {
    dizin: PathBuf,
    model: Mutex<Option<Denetleyici>>,
    /// Kaçıncı denetimde olunduğu; boşta bırakma bununla anlaşılır.
    sira: AtomicU64,
}

impl DilBilgisi {
    pub fn new(dizin: PathBuf) -> Self {
        Self {
            dizin,
            model: Mutex::new(None),
            sira: AtomicU64::new(0),
        }
    }

    pub fn dosya(&self) -> PathBuf {
        self.dizin.join(MODEL.ad)
    }

    fn kilit(&self) -> MutexGuard<'_, Option<Denetleyici>> {
        self.model.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn kurulu(&self) -> bool {
        std::fs::metadata(self.dosya()).is_ok_and(|m| m.len() == MODEL.boyut)
    }

    pub fn durum(&self) -> DilBilgisiDurumu {
        DilBilgisiDurumu {
            kurulu: self.kurulu(),
            boyut: MODEL.boyut,
        }
    }

    pub fn sira(&self) -> u64 {
        self.sira.load(Ordering::Acquire)
    }

    pub fn denetle(
        &self,
        metinler: &[String],
        ayri_de: bool,
    ) -> Result<Vec<Vec<DilBilgisiBulgusu>>, String> {
        let mut model = self.kilit();
        self.sira.fetch_add(1, Ordering::AcqRel);
        if model.is_none() {
            if !self.kurulu() {
                return Err("Dil bilgisi modeli kurulu değil; Ayarlar'dan indirin.".into());
            }
            *model = Some(Denetleyici::yukle(&self.dosya())?);
        }
        let denetleyici = model.as_ref().ok_or("dil bilgisi modeli yüklenemedi")?;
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
    }

    /// `sira`dan sonra denetim yapılmadıysa modeli bellekten bırakır.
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

/// Modeli indirir ve özetini doğrular; özet tutmazsa dosya silinir.
pub async fn indir(hedef: PathBuf, report: &ProgressFn) -> Result<(), String> {
    if let Some(dizin) = hedef.parent() {
        tokio::fs::create_dir_all(dizin)
            .await
            .map_err(|e| format!("dizin oluşturulamadı: {e}"))?;
    }
    download_resumable(
        &ResumableDownload {
            url: MODEL.url,
            dest: &hedef,
            token: "",
            expected_total: MODEL.boyut,
            http_error_label: "sunucu hatası",
        },
        report,
    )
    .await?;
    report(DownloadProgress::new(
        "Doğrulanıyor...",
        99,
        MODEL.boyut,
        MODEL.boyut,
    ));
    tokio::task::spawn_blocking(move || dogrula(&hedef, MODEL.sha256))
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
