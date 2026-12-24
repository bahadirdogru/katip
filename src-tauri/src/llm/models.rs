//! Model kataloğu ve katalog modellerinin indirilmesi.

use std::path::Path;

use serde::Serialize;

use super::downloader::{
    download_resumable, part_path, DownloadProgress, ProgressFn, ResumableDownload,
};
use crate::paths;

fn is_empty(s: &&'static str) -> bool {
    s.is_empty()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub size_label: &'static str,
    pub size_bytes: u64,
    pub filename: &'static str,
    pub url: &'static str,
    pub language: &'static str,
    #[serde(rename = "minRAM")]
    pub min_ram: &'static str,
    pub is_default: bool,
    #[serde(skip_serializing_if = "is_empty")]
    pub fit_status: &'static str,
    #[serde(skip_serializing_if = "is_empty")]
    pub recommended_quant: &'static str,
    #[serde(skip_serializing_if = "is_empty")]
    pub quant_tier: &'static str,
    #[serde(skip_serializing_if = "is_empty")]
    pub family_id: &'static str,
}

pub const MODEL_CATALOG: [ModelInfo; 8] = [
    ModelInfo {
        id: "turkcell-7b-q4km",
        name: "Turkcell-LLM-7b-v1",
        description:
            "Mistral 7B tabanlı, 5 milyar Türkçe token ile eğitilmiş. En iyi Türkçe kalitesi.",
        size_label: "~4.5 GB",
        size_bytes: 4_787_937_536,
        filename: "Turkcell-LLM-7b-v1.Q4_K_M.gguf",
        url: "https://huggingface.co/QuantFactory/Turkcell-LLM-7b-v1-GGUF/resolve/main/Turkcell-LLM-7b-v1.Q4_K_M.gguf",
        language: "Türkçe",
        min_ram: "8 GB",
        is_default: true,
        fit_status: "",
        recommended_quant: "",
        quant_tier: "balanced",
        family_id: "turkcell-7b",
    },
    ModelInfo {
        id: "openr1-qwen-7b-tr-q4km",
        name: "OpenR1-Qwen-7B-Turkish",
        description:
            "Qwen2.5 tabanlı, Türkçe reasoning/düşünme yeteneği. Dolphin-R1 dataset ile fine-tune.",
        size_label: "~4.5 GB",
        size_bytes: 4_683_218_944,
        filename: "OpenR1-Qwen-7B-Turkish.Q4_K_M.gguf",
        url: "https://huggingface.co/mradermacher/OpenR1-Qwen-7B-Turkish-GGUF/resolve/main/OpenR1-Qwen-7B-Turkish.Q4_K_M.gguf",
        language: "Türkçe",
        min_ram: "8 GB",
        is_default: false,
        fit_status: "",
        recommended_quant: "",
        quant_tier: "balanced",
        family_id: "openr1-qwen-7b",
    },
    ModelInfo {
        id: "qwen25-3b-q4km",
        name: "Qwen2.5-3B-Instruct",
        description: "Hafif ve hızlı çok dilli model. Sınırlı kaynaklı sistemler için ideal.",
        size_label: "~2.0 GB",
        size_bytes: 2_058_000_000,
        filename: "qwen2.5-3b-instruct-q4_k_m.gguf",
        url: "https://huggingface.co/Qwen/Qwen2.5-3B-Instruct-GGUF/resolve/main/qwen2.5-3b-instruct-q4_k_m.gguf",
        language: "Çok dilli",
        min_ram: "4 GB",
        is_default: false,
        fit_status: "",
        recommended_quant: "",
        quant_tier: "small",
        family_id: "qwen25-3b",
    },
    ModelInfo {
        id: "bitnet-2b-4t",
        name: "BitNet b1.58-2B-4T",
        description:
            "Microsoft'un 1.58-bit ultra hızlı modeli. Çok düşük kaynak kullanımı, Türkçe desteği zayıf.",
        size_label: "~1.1 GB",
        size_bytes: 1_187_801_280,
        filename: "ggml-model-i2_s.gguf",
        url: "https://huggingface.co/microsoft/bitnet-b1.58-2B-4T-gguf/resolve/main/ggml-model-i2_s.gguf",
        language: "İngilizce",
        min_ram: "2 GB",
        is_default: false,
        fit_status: "",
        recommended_quant: "",
        quant_tier: "small",
        family_id: "bitnet-2b",
    },
    ModelInfo {
        id: "trendyol-8b-t1-q4km",
        name: "Trendyol-LLM-8B-T1",
        description:
            "Trendyol'un Qwen3 8B tabanlı Türkçe ve İngilizce modeli. İşlemcide yavaştır. Apache-2.0.",
        size_label: "~5.0 GB",
        size_bytes: 5_027_783_584,
        filename: "Trendyol.Trendyol-LLM-8B-T1.Q4_K_M.gguf",
        url: "https://huggingface.co/DevQuasar/Trendyol.Trendyol-LLM-8B-T1-GGUF/resolve/main/Trendyol.Trendyol-LLM-8B-T1.Q4_K_M.gguf",
        language: "Türkçe",
        min_ram: "8 GB",
        is_default: false,
        fit_status: "",
        recommended_quant: "",
        quant_tier: "balanced",
        family_id: "trendyol-8b-t1",
    },
    ModelInfo {
        id: "gemma4-12b-qat-q4",
        name: "Gemma 4 12B",
        description:
            "Google'ın çok dilli modeli; 16 GB belleğe sığan en güçlü genel seçenek. Apache-2.0.",
        size_label: "~7.0 GB",
        size_bytes: 6_975_879_296,
        filename: "gemma-4-12b-it-qat-q4_0.gguf",
        url: "https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf/resolve/main/gemma-4-12b-it-qat-q4_0.gguf",
        language: "Çok dilli",
        min_ram: "16 GB",
        is_default: false,
        fit_status: "",
        recommended_quant: "",
        quant_tier: "balanced",
        family_id: "gemma4-12b",
    },
    ModelInfo {
        id: "gemma4-e4b-q4km",
        name: "Gemma 4 E4B",
        description:
            "Google'ın çok dilli orta boy modeli; 8 GB bellekli bilgisayarlar için. Apache-2.0.",
        size_label: "~5.0 GB",
        size_bytes: 4_977_171_584,
        filename: "gemma-4-E4B-it-Q4_K_M.gguf",
        url: "https://huggingface.co/unsloth/gemma-4-E4B-it-GGUF/resolve/main/gemma-4-E4B-it-Q4_K_M.gguf",
        language: "Çok dilli",
        min_ram: "8 GB",
        is_default: false,
        fit_status: "",
        recommended_quant: "",
        quant_tier: "balanced",
        family_id: "gemma4-e4b",
    },
    ModelInfo {
        id: "kumru-2b-q4km",
        name: "Kumru-2B",
        description:
            "VNGRS'nin sıfırdan Türkçe eğittiği küçük model. Hızlıdır; uzun ve karmaşık talimatlarda zayıf kalabilir. Apache-2.0.",
        size_label: "~1.5 GB",
        size_bytes: 1_458_558_528,
        filename: "kumru-2b-Q4_K_M.gguf",
        url: "https://huggingface.co/icecubetr/Kumru-2B-GGUF/resolve/main/kumru-2b-Q4_K_M.gguf",
        language: "Türkçe",
        min_ram: "4 GB",
        is_default: false,
        fit_status: "",
        recommended_quant: "",
        quant_tier: "small",
        family_id: "kumru-2b",
    },
];

fn file_size(path: &Path) -> u64 {
    std::fs::metadata(path)
        .ok()
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .unwrap_or(0)
}

pub fn is_model_downloaded_in(dir: &Path, filename: &str) -> bool {
    file_size(&dir.join(filename)) > 0
}

pub fn is_model_downloaded(filename: &str) -> bool {
    is_model_downloaded_in(&paths::model_dir(), filename)
}

pub fn default_model() -> Option<&'static ModelInfo> {
    MODEL_CATALOG.iter().find(|m| m.is_default)
}

pub fn find_model_by_id(model_id: &str) -> Option<&'static ModelInfo> {
    MODEL_CATALOG.iter().find(|m| m.id == model_id)
}

/// Yarım kalmış indirmenin (`.part`) boyutu; yoksa 0.
pub fn model_part_size_in(dir: &Path, filename: &str) -> u64 {
    file_size(&part_path(&dir.join(filename)))
}

pub fn model_part_size(filename: &str) -> u64 {
    model_part_size_in(&paths::model_dir(), filename)
}

pub fn installed_models_in(dir: &Path) -> Vec<String> {
    MODEL_CATALOG
        .iter()
        .filter(|m| is_model_downloaded_in(dir, m.filename))
        .map(|m| m.id.to_owned())
        .collect()
}

pub fn installed_models() -> Vec<String> {
    installed_models_in(&paths::model_dir())
}

/// Katalogdaki modeli indirir (yarım kalmışsa kaldığı yerden).
pub async fn download_model(model_id: &str, report: &ProgressFn) -> Result<(), String> {
    let model =
        find_model_by_id(model_id).ok_or_else(|| format!("model bulunamadı: {model_id}"))?;

    let dest_dir = paths::model_dir();
    tokio::fs::create_dir_all(&dest_dir)
        .await
        .map_err(|e| format!("dizin oluşturulamadı: {e}"))?;
    let dest = dest_dir.join(model.filename);

    report(DownloadProgress::new(
        format!("{} indiriliyor ({})...", model.name, model.size_label),
        0,
        0,
        model.size_bytes,
    ));

    let (downloaded, _) = download_resumable(
        &ResumableDownload {
            url: model.url,
            dest: &dest,
            token: "",
            expected_total: model.size_bytes,
            http_error_label: "sunucu hatası",
        },
        report,
    )
    .await?;

    report(DownloadProgress::new(
        "Tamamlandı!",
        100,
        downloaded,
        model.size_bytes,
    ));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_verbatim() {
        let ids: Vec<_> = MODEL_CATALOG.iter().map(|m| m.id).collect();
        assert_eq!(
            ids,
            [
                "turkcell-7b-q4km",
                "openr1-qwen-7b-tr-q4km",
                "qwen25-3b-q4km",
                "bitnet-2b-4t",
                "trendyol-8b-t1-q4km",
                "gemma4-12b-qat-q4",
                "gemma4-e4b-q4km",
                "kumru-2b-q4km"
            ]
        );
        let sizes: Vec<_> = MODEL_CATALOG.iter().map(|m| m.size_bytes).collect();
        assert_eq!(
            sizes,
            [
                4_787_937_536,
                4_683_218_944,
                2_058_000_000,
                1_187_801_280,
                5_027_783_584,
                6_975_879_296,
                4_977_171_584,
                1_458_558_528
            ]
        );
        for m in &MODEL_CATALOG {
            assert!(m.url.starts_with("https://huggingface.co/"));
            assert!(m.url.ends_with(m.filename), "{}", m.id);
            assert!(m.filename.ends_with(".gguf"));
            assert!(!m.quant_tier.is_empty() && !m.family_id.is_empty());
        }
        assert_eq!(MODEL_CATALOG.iter().filter(|m| m.is_default).count(), 1);
        assert_eq!(default_model().unwrap().id, "turkcell-7b-q4km");
        assert_eq!(MODEL_CATALOG[3].language, "İngilizce");
        assert_eq!(MODEL_CATALOG[2].min_ram, "4 GB");
    }

    #[test]
    fn lookup_helpers() {
        assert_eq!(
            find_model_by_id("qwen25-3b-q4km").unwrap().name,
            "Qwen2.5-3B-Instruct"
        );
        assert!(find_model_by_id("yok").is_none());
    }

    #[test]
    fn installed_and_partial_detection() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        assert!(installed_models_in(dir).is_empty());

        std::fs::write(dir.join("ggml-model-i2_s.gguf"), b"gguf").unwrap();
        // Boş dosya "indirilmiş" sayılmaz.
        std::fs::write(dir.join("qwen2.5-3b-instruct-q4_k_m.gguf"), b"").unwrap();
        std::fs::write(dir.join("Turkcell-LLM-7b-v1.Q4_K_M.gguf.part"), b"12345").unwrap();

        assert_eq!(installed_models_in(dir), ["bitnet-2b-4t"]);
        assert!(!is_model_downloaded_in(
            dir,
            "Turkcell-LLM-7b-v1.Q4_K_M.gguf"
        ));
        assert_eq!(model_part_size_in(dir, "Turkcell-LLM-7b-v1.Q4_K_M.gguf"), 5);
        assert_eq!(model_part_size_in(dir, "ggml-model-i2_s.gguf"), 0);
    }

    #[tokio::test]
    async fn unknown_model_download_fails_fast() {
        let err = download_model("yok", &|_| {}).await.unwrap_err();
        assert_eq!(err, "model bulunamadı: yok");
    }

    #[test]
    fn model_info_json_keys_match_contract() {
        let v = serde_json::to_value(MODEL_CATALOG[0]).unwrap();
        let mut keys: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        // fitStatus / recommendedQuant boşken atlanır (Go: omitempty).
        assert_eq!(
            keys,
            [
                "description",
                "familyId",
                "filename",
                "id",
                "isDefault",
                "language",
                "minRAM",
                "name",
                "quantTier",
                "sizeBytes",
                "sizeLabel",
                "url"
            ]
        );
    }
}
