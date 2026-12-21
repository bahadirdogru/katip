//! Komutlar arasında paylaşılan uygulama durumu (`tauri::State<AppState>`).

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use crate::anlam::Anlam;
use crate::config::AppConfig;
use crate::cozumleme::{Adlar, Duygu, Noktalama};
use crate::dilbilgisi::{BaglamSiralama, DilBilgisi};
use crate::llm::client::Client;
use crate::llm::downloader::DownloadProgress;
use crate::llm::manager::Manager;
use crate::ocr::Ocr;
use crate::paths;
use crate::sozluk::SozlukKasasi;

/// İlerleme olayları arasındaki en kısa süre (~10/sn).
const EMIT_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Default)]
struct EmitState {
    last_at: Option<Instant>,
    last_status: String,
}

/// Tek bir indirme türünün (llama-server ya da model) durumu.
pub struct DownloadSlot {
    /// Olay yükündeki tür: `"llama"` | `"model"` | `"dilbilgisi"` | `"baglam"` | `"anlam"`
    /// | `"varlik"` | `"noktalama"` | `"duygu"` | `"ocr"`.
    pub kind: &'static str,
    active: AtomicBool,
    progress: Mutex<DownloadProgress>,
    emit: Mutex<EmitState>,
}

impl DownloadSlot {
    pub fn new(kind: &'static str) -> Self {
        Self {
            kind,
            active: AtomicBool::new(false),
            progress: Mutex::new(DownloadProgress::default()),
            emit: Mutex::new(EmitState::default()),
        }
    }

    /// İndirmeyi başlatma hakkını alır; zaten sürüyorsa `false` döner.
    pub fn try_begin(&self) -> bool {
        self.active
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }

    pub fn finish(&self) {
        self.active.store(false, Ordering::Release);
    }

    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }

    pub fn progress(&self) -> DownloadProgress {
        self.progress
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// İlerlemeyi kaydeder. Olay yayımlanması gerekiyorsa `true` döner: durum
    /// metni değiştiyse, indirme bittiyse/hata verdiyse ya da son olaydan beri
    /// yeterli süre geçtiyse.
    pub fn update(&self, progress: &DownloadProgress) -> bool {
        self.progress
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone_from(progress);

        let mut emit = self.emit.lock().unwrap_or_else(|e| e.into_inner());
        let terminal = progress.percent >= 100 || progress.percent < 0;
        let status_changed = emit.last_status != progress.status;
        let due = emit.last_at.is_none_or(|at| at.elapsed() >= EMIT_INTERVAL);
        if terminal || status_changed || due {
            emit.last_at = Some(Instant::now());
            emit.last_status.clone_from(&progress.status);
            true
        } else {
            false
        }
    }
}

pub struct AppState {
    config: RwLock<AppConfig>,
    config_path: PathBuf,
    pub client: Arc<Client>,
    pub manager: Manager,
    pub llama_download: Arc<DownloadSlot>,
    pub model_download: Arc<DownloadSlot>,
    /// Çevrimdışı sözlük; ilk sorguda açılır.
    pub sozluk: Arc<SozlukKasasi>,
    /// Dil bilgisi denetimi; modeli ilk denetimde yüklenir.
    pub dilbilgisi: Arc<DilBilgisi>,
    pub dilbilgisi_download: Arc<DownloadSlot>,
    /// Eş anlamlıları cümleye göre sıralama (BERTurk); modeli ilk sıralamada yüklenir.
    pub baglam: Arc<BaglamSiralama>,
    pub baglam_download: Arc<DownloadSlot>,
    /// Anlamsal arama (Bilge-embedding-1B, llama-server ile); sunucu ilk aramada açılır.
    pub anlam: Arc<Anlam>,
    pub anlam_download: Arc<DownloadSlot>,
    /// Kişi ve yer adları dizini; modeli ilk taramada yüklenir.
    pub adlar: Arc<Adlar>,
    pub varlik_download: Arc<DownloadSlot>,
    /// Noktalama önerileri; modeli ilk denetimde yüklenir.
    pub noktalama: Arc<Noktalama>,
    pub noktalama_download: Arc<DownloadSlot>,
    /// Paragraf duygu tonu; modeli ilk taramada yüklenir.
    pub duygu: Arc<Duygu>,
    pub duygu_download: Arc<DownloadSlot>,
    /// Metin tanıma (OCR); Tesseract her işte modelden kurulur, iş bitince bırakılır.
    pub ocr: Arc<Ocr>,
    pub ocr_download: Arc<DownloadSlot>,
}

impl AppState {
    /// Ayarları `config_path` dosyasından yükleyerek durumu oluşturur.
    pub fn new(config_path: PathBuf) -> Self {
        let config = AppConfig::load(&config_path);
        let client = Client::new(config.endpoint());
        if !config.system_prompt.is_empty() {
            client.set_system_prompt(config.system_prompt.clone());
        }
        Self {
            config: RwLock::new(config),
            config_path,
            client: Arc::new(client),
            manager: Manager::new(),
            llama_download: Arc::new(DownloadSlot::new("llama")),
            model_download: Arc::new(DownloadSlot::new("model")),
            sozluk: Arc::new(SozlukKasasi::new()),
            dilbilgisi: Arc::new(DilBilgisi::new(paths::dilbilgisi_dir())),
            dilbilgisi_download: Arc::new(DownloadSlot::new("dilbilgisi")),
            baglam: Arc::new(BaglamSiralama::new(paths::baglam_dir())),
            baglam_download: Arc::new(DownloadSlot::new("baglam")),
            anlam: Arc::new(Anlam::new(paths::anlam_dir())),
            anlam_download: Arc::new(DownloadSlot::new("anlam")),
            adlar: Arc::new(Adlar::new(paths::varlik_dir())),
            varlik_download: Arc::new(DownloadSlot::new("varlik")),
            noktalama: Arc::new(Noktalama::new(paths::noktalama_dir())),
            noktalama_download: Arc::new(DownloadSlot::new("noktalama")),
            duygu: Arc::new(Duygu::new(paths::duygu_dir())),
            duygu_download: Arc::new(DownloadSlot::new("duygu")),
            ocr: Arc::new(Ocr::new(paths::ocr_dir())),
            ocr_download: Arc::new(DownloadSlot::new("ocr")),
        }
    }

    pub fn load() -> Self {
        Self::new(paths::config_path())
    }

    pub fn config(&self) -> AppConfig {
        self.config
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Ayarları değiştirir ve diske kaydeder. Yazma kilidi kayıt boyunca tutulur;
    /// böylece eşzamanlı güncellemeler birbirini ezmez.
    pub fn update_config(&self, change: impl FnOnce(&mut AppConfig)) -> Result<(), String> {
        let mut config = self.config.write().unwrap_or_else(|e| e.into_inner());
        change(&mut config);
        config.save(&self.config_path)
    }

    /// Ayarların tamamını değiştirir (arayüzdeki "Kaydet").
    pub fn replace_config(&self, new_config: AppConfig) -> Result<(), String> {
        self.client.set_endpoint(new_config.endpoint());
        if !new_config.system_prompt.is_empty() {
            self.client
                .set_system_prompt(new_config.system_prompt.clone());
        }
        self.update_config(|config| *config = new_config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DEFAULT_SYSTEM_PROMPT;

    #[test]
    fn download_slot_is_exclusive() {
        let slot = DownloadSlot::new("model");
        assert!(!slot.is_active());
        assert!(slot.try_begin());
        assert!(slot.is_active());
        assert!(!slot.try_begin());
        slot.finish();
        assert!(slot.try_begin());
    }

    #[test]
    fn download_slot_throttles_events_but_always_stores() {
        let slot = DownloadSlot::new("llama");
        assert_eq!(slot.progress(), DownloadProgress::default());

        assert!(slot.update(&DownloadProgress::new("İndiriliyor...", 1, 1, 100)));
        // Aynı durum, hemen ardından: olay yok ama değer saklanır.
        assert!(!slot.update(&DownloadProgress::new("İndiriliyor...", 2, 2, 100)));
        assert!(!slot.update(&DownloadProgress::new("İndiriliyor...", 3, 3, 100)));
        assert_eq!(slot.progress().percent, 3);
        // Durum metni değişince hemen.
        assert!(slot.update(&DownloadProgress::new("Arşiv açılıyor...", 88, 0, 0)));
        // Bitiş ve hata her zaman.
        assert!(slot.update(&DownloadProgress::new("Arşiv açılıyor...", 100, 0, 0)));
        assert!(slot.update(&DownloadProgress::failed("x")));
        assert!(slot.update(&DownloadProgress::failed("x")));
        // Süre dolunca.
        assert!(slot.update(&DownloadProgress::new("İndiriliyor...", 4, 4, 100)));
        assert!(!slot.update(&DownloadProgress::new("İndiriliyor...", 5, 5, 100)));
        std::thread::sleep(EMIT_INTERVAL + Duration::from_millis(30));
        assert!(slot.update(&DownloadProgress::new("İndiriliyor...", 6, 6, 100)));
    }

    #[test]
    fn state_loads_and_persists_config() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("Katip").join("config.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"{"serverPort": 9123, "systemPrompt": "ÖZEL İSTEM", "modelPath": "m.gguf"}"#,
        )
        .unwrap();

        let state = AppState::new(path.clone());
        assert_eq!(state.config().server_port, 9123);
        assert_eq!(state.client.endpoint(), "http://127.0.0.1:9123");
        assert_eq!(state.client.system_prompt(), "ÖZEL İSTEM");

        state
            .update_config(|c| c.server_binary = "llama-server.exe".into())
            .unwrap();
        let reloaded = AppConfig::load(&path);
        assert_eq!(reloaded.server_binary, "llama-server.exe");
        assert_eq!(reloaded.model_path, "m.gguf");

        // Boş sistem istemi istemcideki mevcut istemi değiştirmez (Go davranışı).
        let new_config = AppConfig {
            server_host: "localhost".into(),
            server_port: 8000,
            system_prompt: String::new(),
            ..AppConfig::default()
        };
        state.replace_config(new_config.clone()).unwrap();
        assert_eq!(state.config(), new_config);
        assert_eq!(state.client.endpoint(), "http://localhost:8000");
        assert_eq!(state.client.system_prompt(), "ÖZEL İSTEM");
        assert_eq!(AppConfig::load(&path), new_config);
    }

    #[test]
    fn missing_config_uses_defaults() {
        let tmp = tempfile::tempdir().unwrap();
        let state = AppState::new(tmp.path().join("yok").join("config.json"));
        assert_eq!(state.config(), AppConfig::default());
        assert_eq!(state.client.endpoint(), "http://127.0.0.1:8089");
        assert_eq!(state.client.system_prompt(), DEFAULT_SYSTEM_PROMPT);
        assert!(!state.manager.is_running());
    }
}
