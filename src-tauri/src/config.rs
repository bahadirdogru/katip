//! Uygulama ayarları (`config.json`).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::hardware;

pub const DEFAULT_SYSTEM_PROMPT: &str =
    "Sen bir metin düzeltme motorusun. Sohbet YAPMA. Soru SORMA. Açıklama YAPMA.

GİRDİ: <DÜZELT> etiketi arasında Türkçe metin alacaksın.
ÇIKTI: Yalnızca düzeltilmiş metni döndür. Başka hiçbir şey yazma.

KURALLAR:
- Yazım ve noktalama hatalarını düzelt.
- Anlatım bozukluklarını düzelt.
- Cümle akışını iyileştir.
- Metnin anlamını, uzunluğunu ve yapısını KORU.
- Yeni cümle, bilgi veya yorum EKLEME.
- Tırnak işareti, önek, etiket veya açıklama EKLEME.
- Metin doğruysa aynen döndür.
- Yanıtın SADECE düzeltilmiş metin olmalı, başka HİÇBİR ŞEY olmamalı.";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppConfig {
    pub model_path: String,
    pub server_binary: String,
    pub server_host: String,
    pub server_port: u16,
    pub ctx_size: u32,
    pub threads: i32,
    pub system_prompt: String,
    pub gpu_layers: i32,
    pub backend: String,
    #[serde(rename = "autoStartLLM")]
    pub auto_start_llm: bool,
    pub hugging_face_token: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            model_path: String::new(),
            server_binary: String::new(),
            server_host: "127.0.0.1".into(),
            server_port: 8089,
            ctx_size: 4096,
            threads: hardware::optimal_threads_for(hardware::cpu_cores()),
            system_prompt: DEFAULT_SYSTEM_PROMPT.into(),
            gpu_layers: -1,
            backend: "auto".into(),
            auto_start_llm: true,
            hugging_face_token: String::new(),
        }
    }
}

impl AppConfig {
    pub fn endpoint(&self) -> String {
        format!("http://{}:{}", self.server_host, self.server_port)
    }

    /// JSON metnini varsayılanların üzerine uygular. Eksik ya da `null` alanlar
    /// varsayılan değerini korur (Go'daki `json.Unmarshal` davranışı); dosya hiç
    /// ayrıştırılamıyorsa varsayılanlar döner.
    pub fn from_json(data: &str) -> Self {
        let defaults = Self::default();
        let Ok(serde_json::Value::Object(file)) = serde_json::from_str::<serde_json::Value>(data)
        else {
            return defaults;
        };
        let Ok(serde_json::Value::Object(mut merged)) = serde_json::to_value(&defaults) else {
            return defaults;
        };
        for (key, value) in file {
            if !value.is_null() {
                merged.insert(key, value);
            }
        }
        serde_json::from_value(serde_json::Value::Object(merged)).unwrap_or(defaults)
    }

    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(data) => Self::from_json(&data),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("ayarlar kaydedilemedi: {e}"))?;
        }
        let data = serde_json::to_string_pretty(self)
            .map_err(|e| format!("ayarlar kaydedilemedi: {e}"))?;
        std::fs::write(path, data).map_err(|e| format!("ayarlar kaydedilemedi: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_go() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.server_host, "127.0.0.1");
        assert_eq!(cfg.server_port, 8089);
        assert_eq!(cfg.ctx_size, 4096);
        assert!((1..=8).contains(&cfg.threads));
        assert_eq!(cfg.gpu_layers, -1);
        assert_eq!(cfg.backend, "auto");
        assert!(cfg.auto_start_llm);
        assert_eq!(cfg.system_prompt, DEFAULT_SYSTEM_PROMPT);
        assert!(cfg.model_path.is_empty());
        assert_eq!(cfg.endpoint(), "http://127.0.0.1:8089");
    }

    #[test]
    fn system_prompt_is_verbatim() {
        assert!(
            DEFAULT_SYSTEM_PROMPT.starts_with("Sen bir metin düzeltme motorusun. Sohbet YAPMA.")
        );
        assert!(DEFAULT_SYSTEM_PROMPT.contains("\n\nGİRDİ: <DÜZELT> etiketi arasında"));
        assert!(DEFAULT_SYSTEM_PROMPT.ends_with("başka HİÇBİR ŞEY olmamalı."));
        assert_eq!(DEFAULT_SYSTEM_PROMPT.lines().count(), 14);
        assert!(!DEFAULT_SYSTEM_PROMPT.contains('\r'));
    }

    #[test]
    fn partial_config_keeps_defaults() {
        let cfg = AppConfig::from_json(
            r#"{"modelPath":"C:\\m.gguf","serverPort":9000,"autoStartLLM":false}"#,
        );
        assert_eq!(cfg.model_path, "C:\\m.gguf");
        assert_eq!(cfg.server_port, 9000);
        assert!(!cfg.auto_start_llm);
        assert_eq!(cfg.server_host, "127.0.0.1");
        assert_eq!(cfg.ctx_size, 4096);
        assert_eq!(cfg.backend, "auto");
        assert_eq!(cfg.system_prompt, DEFAULT_SYSTEM_PROMPT);
    }

    #[test]
    fn serde_default_handles_partial_objects() {
        // update_config yolu: doğrudan serde ile eksik alanlar.
        let cfg: AppConfig = serde_json::from_str(r#"{"threads":3}"#).unwrap();
        assert_eq!(cfg.threads, 3);
        assert_eq!(cfg.gpu_layers, -1);
    }

    #[test]
    fn null_unknown_and_garbage_are_tolerated() {
        let cfg = AppConfig::from_json(r#"{"backend":null,"eskiAlan":1,"gpuLayers":20}"#);
        assert_eq!(cfg.backend, "auto");
        assert_eq!(cfg.gpu_layers, 20);
        assert_eq!(AppConfig::from_json("bozuk {"), AppConfig::default());
        assert_eq!(
            AppConfig::from_json(r#"{"serverPort":"x"}"#),
            AppConfig::default()
        );
    }

    #[test]
    fn json_keys_match_contract() {
        let v = serde_json::to_value(AppConfig::default()).unwrap();
        let mut keys: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "autoStartLLM",
                "backend",
                "ctxSize",
                "gpuLayers",
                "huggingFaceToken",
                "modelPath",
                "serverBinary",
                "serverHost",
                "serverPort",
                "systemPrompt",
                "threads"
            ]
        );
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Katip").join("config.json");
        let cfg = AppConfig {
            model_path: "x.gguf".into(),
            hugging_face_token: "hf_test".into(),
            ..AppConfig::default()
        };
        cfg.save(&path).unwrap();
        assert_eq!(AppConfig::load(&path), cfg);
        assert_eq!(
            AppConfig::load(&dir.path().join("yok.json")),
            AppConfig::default()
        );
    }
}
