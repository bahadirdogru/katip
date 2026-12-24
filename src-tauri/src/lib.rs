//! Katip — çevrimdışı Türkçe metin düzenleyicinin Tauri arka ucu.
//!
//! Modüller Go sürümündeki paketleri izler: `config`, `diff`, `hardware`, `kitap`,
//! `tarz`, `llm::{client, manager, downloader, models, model_manage, fit}`;
//! `dil` LLM'siz biçimbilimdir (çözümleme, çekim, hece, deasciify, kök sayımı);
//! `dilbilgisi` indirilebilir küçük modelle dil bilgisi denetimidir (`katip-dilbilgisi`);
//! `sozluk` çevrimdışı sözlük veritabanına erişimdir (`katip-sozluk` kitaplığı);
//! `commands` arayüze açılan komutları, `state` paylaşılan durumu içerir.

pub mod anlam;
pub mod commands;
pub mod config;
pub mod cozumleme;
pub mod diff;
pub mod dil;
pub mod dilbilgisi;
pub mod disa_aktar;
pub mod hardware;
pub mod ice_aktar;
pub mod icml;
pub mod icml_oku;
pub mod kitap;
pub mod llm;
pub mod ocr;
pub mod paths;
pub mod sozluk;
pub mod state;
pub mod tarz;

use tauri::Manager as _;

use state::AppState;

/// Verilirse pencere, WebView2 hata ayıklama kapısı açık olarak kurulur (yalnızca testler için).
const E2E_KAPI_DEGISKENI: &str = "KATIP_E2E_KAPI";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut baglam = tauri::generate_context!();
    // Arayüz testleri (testler/arayuz) pencereyi sürebilmek için WebView2'nin hata ayıklama
    // kapısına bağlanır. Kapı yalnızca bu ortam değişkeni verildiğinde açılır (0: boş bir kapı
    // seçilir). Tauri'nin varsayılan tarayıcı argümanları korunur.
    if let Some(kapi) = std::env::var(E2E_KAPI_DEGISKENI)
        .ok()
        .and_then(|k| k.trim().parse::<u16>().ok())
    {
        for pencere in &mut baglam.config_mut().app.windows {
            pencere.additional_browser_args = Some(format!(
                "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
                 --remote-debugging-port={kapi}"
            ));
        }
    }

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        // Açılışta GitHub sürümlerinden güncelleme denetimi (arayüz başlatır; imza doğrulanır).
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(AppState::load())
        .invoke_handler(commands::handler())
        .build(baglam)
        .expect("Katip başlatılamadı");

    app.run(|handle, event| {
        // Uygulama kapanırken (son pencere kapandığında da) llama-server'ı sonlandır.
        if let tauri::RunEvent::Exit = event {
            let durum = handle.state::<AppState>();
            durum.manager.kill_blocking();
            durum.anlam.kapat_hemen();
        }
    });
}
