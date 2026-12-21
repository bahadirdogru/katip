//! Veri dizini yolları. Go sürümündeki `os.UserConfigDir()/Katip` ile birebir aynıdır
//! (Windows `%AppData%\Katip`, macOS `~/Library/Application Support/Katip`,
//! Linux `~/.config/Katip`), böylece mevcut kurulumlar çalışmaya devam eder.

use std::path::{Path, PathBuf};

/// Veri dizinini başka yere çeviren ortam değişkeni. Uçtan uca testler uygulamayı boş bir
/// dizinle açar; böylece kullanıcının ayarlarına ve indirdiği modellere dokunulmaz.
pub const VERI_DIZINI_DEGISKENI: &str = "KATIP_VERI_DIZINI";

pub fn data_dir() -> PathBuf {
    match std::env::var_os(VERI_DIZINI_DEGISKENI) {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => dirs::config_dir().unwrap_or_default().join("Katip"),
    }
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

pub fn llama_server_dir() -> PathBuf {
    data_dir().join("llama-server")
}

pub fn llama_server_path() -> PathBuf {
    let name = if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    };
    llama_server_dir().join(name)
}

pub fn model_dir() -> PathBuf {
    data_dir().join("models")
}

pub fn model_path(filename: &str) -> PathBuf {
    model_dir().join(filename)
}

/// LLM'siz dil bilgisi denetiminin indirilen modeli.
pub fn dilbilgisi_dir() -> PathBuf {
    data_dir().join("dilbilgisi")
}

/// Anlamsal arama modeli (Bilge-embedding-1B) ve vektör önbelleği dizini.
pub fn anlam_dir() -> PathBuf {
    data_dir().join("anlam")
}

/// Bağlam modeli (BERTurk) dizini.
pub fn baglam_dir() -> PathBuf {
    data_dir().join("baglam")
}

/// Kişi ve yer tanıma modeli dizini.
pub fn varlik_dir() -> PathBuf {
    data_dir().join("varlik")
}

/// Noktalama modeli dizini.
pub fn noktalama_dir() -> PathBuf {
    data_dir().join("noktalama")
}

/// Duygu tonu modeli dizini.
pub fn duygu_dir() -> PathBuf {
    data_dir().join("duygu")
}

/// Metin tanıma (OCR) Türkçe modeli dizini.
pub fn ocr_dir() -> PathBuf {
    data_dir().join("ocr")
}

pub fn profiles_dir() -> PathBuf {
    data_dir().join("profiles")
}

/// Yolu, yapılandırmada saklanan / arayüze gönderilen metne çevirir.
pub fn to_string(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}
