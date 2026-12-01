//! Model kataloğunu donanım uyumluluğu bilgisiyle zenginleştirir.

use super::models::{ModelInfo, MODEL_CATALOG};
use crate::hardware::{self, Profile};

pub fn enrich_catalog_with_fit(profile: &Profile) -> Vec<ModelInfo> {
    MODEL_CATALOG
        .iter()
        .map(|m| ModelInfo {
            fit_status: hardware::compute_fit_status(m.size_bytes as i64, profile),
            recommended_quant: if m.is_default { "Q4_K_M" } else { "" },
            ..*m
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    fn status_of<'a>(catalog: &'a [ModelInfo], id: &str) -> &'a str {
        catalog.iter().find(|m| m.id == id).unwrap().fit_status
    }

    #[test]
    fn fit_status_per_model_on_cpu_only_machines() {
        let low = enrich_catalog_with_fit(&Profile {
            total_ram_bytes: 4 * GIB,
            ..Profile::default()
        });
        assert_eq!(status_of(&low, "turkcell-7b-q4km"), "wont_fit");
        assert_eq!(status_of(&low, "qwen25-3b-q4km"), "fits");
        assert_eq!(status_of(&low, "bitnet-2b-4t"), "fits");

        let mid = enrich_catalog_with_fit(&Profile {
            total_ram_bytes: 8 * GIB,
            ..Profile::default()
        });
        assert_eq!(status_of(&mid, "turkcell-7b-q4km"), "may_be_slow");
        assert_eq!(status_of(&mid, "openr1-qwen-7b-tr-q4km"), "may_be_slow");

        let high = enrich_catalog_with_fit(&Profile {
            total_ram_bytes: 32 * GIB,
            ..Profile::default()
        });
        assert!(high.iter().all(|m| m.fit_status == "fits"));
    }

    #[test]
    fn only_default_model_gets_recommended_quant() {
        let catalog = enrich_catalog_with_fit(&Profile {
            total_ram_bytes: 16 * GIB,
            ..Profile::default()
        });
        assert_eq!(catalog.len(), MODEL_CATALOG.len());
        for m in &catalog {
            assert_eq!(
                m.recommended_quant,
                if m.is_default { "Q4_K_M" } else { "" }
            );
        }
        let v = serde_json::to_value(&catalog).unwrap();
        assert_eq!(v[0]["fitStatus"], "fits");
        assert_eq!(v[0]["recommendedQuant"], "Q4_K_M");
        assert!(v[1].get("recommendedQuant").is_none());
        assert!(v[1].get("fitStatus").is_some());
    }
}
