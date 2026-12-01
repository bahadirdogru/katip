//! Yerel LLM altyapısı: llama-server istemcisi, süreç yöneticisi, indiriciler ve
//! model kataloğu.

pub mod client;
pub mod downloader;
pub mod fit;
pub mod manager;
pub mod model_manage;
pub mod models;

#[cfg(test)]
pub(crate) mod test_http;

use std::sync::LazyLock;
use std::time::Duration;

/// Hata zincirini (`source()`) tek satırda birleştirir; reqwest'in üst düzey
/// mesajı tek başına ("error sending request") kullanıcıya bir şey söylemez.
pub(crate) fn error_chain(err: &dyn std::error::Error) -> String {
    let mut text = err.to_string();
    let mut source = err.source();
    while let Some(inner) = source {
        let inner_text = inner.to_string();
        if !text.contains(&inner_text) {
            text.push_str(": ");
            text.push_str(&inner_text);
        }
        source = inner.source();
    }
    text
}

/// İndirmeler ve API çağrıları için paylaşılan HTTP istemcisi. Toplam zaman aşımı
/// yoktur (dosyalar GB boyutunda); bunun yerine bağlantı ve okuma zaman aşımı vardır.
pub(crate) static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .user_agent("Katip")
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(60))
        .build()
        .unwrap_or_default()
});
