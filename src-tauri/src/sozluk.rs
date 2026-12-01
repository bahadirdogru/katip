//! Çevrimdışı sözlük veritabanına (`sozluk.db`) erişim: dosyayı bulur, ilk
//! kullanımda bir kez açar ve tek bağlantıyı bir `Mutex` arkasında paylaştırır.
//!
//! Okuma API'si `katip-sozluk` kitaplığındadır; komut sarmalayıcıları
//! `commands.rs` içinde, arayüz sözleşmesi `src/lib/api/sozluk.ts` dosyasındadır.
//! Buradaki işlevler eşzamanlıdır (SQLite); engelleyici havuzda çağrılmalıdır.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use katip_sozluk::{Hata, Sozluk};

/// Paketlenen kaynak dosyasının adı (`tauri.conf.json` → `bundle.resources`).
pub const DOSYA_ADI: &str = "sozluk.db";

/// Veritabanının aranacağı yerler, öncelik sırasıyla: paketle gelen kaynak
/// dizini, çalıştırılabilir dosyanın yanı ve (yalnızca hata ayıklama
/// derlemelerinde) depodaki `veri/sozluk.db`.
pub fn aday_yollar(kaynak_dizini: Option<&Path>) -> Vec<PathBuf> {
    let mut adaylar = Vec::new();
    if let Some(dizin) = kaynak_dizini {
        adaylar.push(dizin.join(DOSYA_ADI));
        adaylar.push(dizin.join("resources").join(DOSYA_ADI));
    }
    if let Some(dizin) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        adaylar.push(dizin.join(DOSYA_ADI));
        adaylar.push(dizin.join("resources").join(DOSYA_ADI));
    }
    if cfg!(debug_assertions) {
        adaylar.push(depo_yolu());
    }
    adaylar.dedup();
    adaylar
}

/// Depodaki derlenmiş veritabanı (`<depo>/veri/sozluk.db`); geliştirme ve sınamalar için.
pub fn depo_yolu() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("veri")
        .join(DOSYA_ADI)
}

/// Tembel açılan, paylaşılan sözlük bağlantısı.
#[derive(Default)]
pub struct SozlukKasasi {
    acik: Mutex<Option<Sozluk>>,
}

impl SozlukKasasi {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sözlüğü (gerekirse açarak) `is`'e verir. Dosya yoksa ya da açılamazsa
    /// kullanıcıya gösterilecek Türkçe bir hata döner; bir sonraki çağrıda
    /// yeniden denenir (dosya sonradan yerine konmuş olabilir).
    pub fn ile<T>(
        &self,
        adaylar: &[PathBuf],
        is: impl FnOnce(&Sozluk) -> Result<T, Hata>,
    ) -> Result<T, String> {
        let mut kilit = self.acik.lock().unwrap_or_else(|e| e.into_inner());
        let sozluk = match &mut *kilit {
            Some(sozluk) => sozluk,
            bos => bos.insert(ac(adaylar)?),
        };
        is(sozluk).map_err(|e| format!("Sözlük sorgusu başarısız: {e}"))
    }
}

fn ac(adaylar: &[PathBuf]) -> Result<Sozluk, String> {
    let Some(yol) = adaylar.iter().find(|yol| yol.is_file()) else {
        let aranan = adaylar
            .first()
            .map(|yol| format!(" (aranan: {})", yol.display()))
            .unwrap_or_default();
        return Err(format!(
            "Sözlük veritabanı bulunamadı{aranan}. Katip'i yeniden kurmayı deneyin."
        ));
    };
    Sozluk::ac(yol).map_err(|e| format!("Sözlük veritabanı açılamadı ({}): {e}", yol.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eksik_dosya_turkce_hata_verir_ve_yeniden_denenir() {
        let tmp = tempfile::tempdir().unwrap();
        let kasa = SozlukKasasi::new();
        let yok = vec![tmp.path().join(DOSYA_ADI)];
        let hata = kasa.ile(&yok, |_| Ok(())).unwrap_err();
        assert!(hata.starts_with("Sözlük veritabanı bulunamadı"), "{hata}");
        assert!(hata.contains("sozluk.db"), "{hata}");
        assert!(kasa
            .ile(&[], |_| Ok(()))
            .unwrap_err()
            .starts_with("Sözlük veritabanı bulunamadı"));

        // Sözlük olmayan dosya: açılamadı.
        std::fs::write(&yok[0], b"sozluk degil").unwrap();
        let hata = kasa.ile(&yok, |_| Ok(())).unwrap_err();
        assert!(hata.starts_with("Sözlük veritabanı açılamadı"), "{hata}");

        // Gerçek veritabanı varsa aynı kasa sonradan açabilir.
        if depo_yolu().is_file() {
            let n = kasa
                .ile(&[depo_yolu()], |s| Ok(s.kaynaklar().len()))
                .unwrap();
            assert!(n > 0);
            // Açıldıktan sonra adaylara bakılmaz.
            assert!(kasa.ile(&[], |s| s.etkisiz_mi("ve")).unwrap());
        }
    }

    #[test]
    fn aday_yollar_kaynak_dizinini_one_alir() {
        let adaylar = aday_yollar(Some(Path::new("kaynak")));
        assert_eq!(adaylar[0], Path::new("kaynak").join(DOSYA_ADI));
        assert!(adaylar.iter().all(|yol| yol.ends_with(DOSYA_ADI)));
        assert_eq!(adaylar.contains(&depo_yolu()), cfg!(debug_assertions));
    }
}
