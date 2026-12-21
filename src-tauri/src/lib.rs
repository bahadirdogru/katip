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
pub mod kitap;
pub mod llm;
pub mod ocr;
pub mod paths;
pub mod sozluk;
pub mod state;
pub mod tarz;

use tauri::Manager as _;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        // Açılışta GitHub sürümlerinden güncelleme denetimi (arayüz başlatır; imza doğrulanır).
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(AppState::load())
        .invoke_handler(commands::handler())
        .build(tauri::generate_context!())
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
