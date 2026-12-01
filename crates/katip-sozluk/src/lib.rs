//! Katip'in çevrimdışı Türkçe sözlük veritabanı.
//!
//! * [`metin`]: Türkçeye duyarlı normalleştirme (İ/I, şapka, ASCII katlama).
//! * [`sema`]: SQLite şeması, kaynak/tür/ilişki kodları, lisans ve atıf bilgisi.
//! * [`derle`]: kaynak kayıtlarını birleştirip veritabanını yazan [`Birlestirici`].
//! * [`oku`]: salt okunur, tipli sorgu API'si ([`Sozluk`]).
//!
//! Veritabanı bir derlemedir: her kayıt, geldiği kaynak(lar)ın bit maskesini
//! taşır ve her kaynak kendi lisansını korur ([`Sozluk::kaynaklar`]).

pub mod derle;
pub mod metin;
pub mod oku;
pub mod sema;

pub use derle::{Birlestirici, BirlesmeOzeti, KaynakOzeti, Ornek, Ozet, Sayim};
pub use oku::{
    Bulmaca, Duzeltme, Eslesme, Girdi, Iliskili, Istatistik, KaynakKaydi, OzelAd, Siklik, SiklikOlcumu, Soz,
    SozAnlami, Sozluk, Tanim, TurGrubu, Yazim,
};
pub use sema::{Cinsiyet, IliskiTipi, Kaynak, KaynakBilgisi, OzelAdTuru, SozTipi, Tur, SEMA_SURUMU};

use std::fmt;

/// Kitaplığın hata türü.
#[derive(Debug)]
pub enum Hata {
    Sqlite(rusqlite::Error),
    Io(std::io::Error),
    /// Dosya bir Katip sözlüğü değil ya da şema sürümü bu kitaplıkla uyumsuz.
    UyumsuzSema { beklenen: u32, bulunan: Option<String> },
}

impl fmt::Display for Hata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Hata::Sqlite(e) => write!(f, "sözlük veritabanı hatası: {e}"),
            Hata::Io(e) => write!(f, "sözlük dosyası hatası: {e}"),
            Hata::UyumsuzSema { beklenen, bulunan } => write!(
                f,
                "sözlük şeması uyumsuz: beklenen sürüm {beklenen}, bulunan {}",
                bulunan.as_deref().unwrap_or("yok")
            ),
        }
    }
}

impl std::error::Error for Hata {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Hata::Sqlite(e) => Some(e),
            Hata::Io(e) => Some(e),
            Hata::UyumsuzSema { .. } => None,
        }
    }
}

impl From<rusqlite::Error> for Hata {
    fn from(e: rusqlite::Error) -> Self {
        Hata::Sqlite(e)
    }
}

impl From<std::io::Error> for Hata {
    fn from(e: std::io::Error) -> Self {
        Hata::Io(e)
    }
}

/// Tauri komutlarından doğrudan döndürülebilsin diye ileti metni olarak serileşir.
impl serde::Serialize for Hata {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}
