//! Paragrafın duygu tonu: olumsuzdan (-1) olumluya (+1). Sıfır-atış doğal dil
//! çıkarımıyla hesaplanır. Model: emrecan/bert-base-turkish-cased-allnli_tr
//! (MIT, BERTurk tabanlı; Türkçeye çevrilmiş SNLI/MultiNLI ile eğitilmiş).
//! Model paragrafın "Bu metin olumlu bir duygu içerir." ve "… olumsuz …"
//! önermelerini doğrulayıp doğrulamadığını söyler; ton ikisinin farkıdır.
//!
//! Neden duygu sınıflandırıcısı değil: ürün yorumu ve tweet ile eğitilmiş Türkçe
//! duygu modelleri (ör. kaixkhazaki/turkish-sentiment) anlatı cümlelerinin
//! hemen hepsini "nötr" saydı ("Annesi öldü, çocuk günlerce ağladı" bile).
//! Açıkça duygusal 20 edebî cümlenin 20'sini bu yöntem doğru ayırdı; olaysız
//! betimleme cümlelerinde ton sıfıra yakın kaldı. Sevinç/üzüntü/korku/öfke
//! ayrımını ise yapamadı (olumsuz cümlelerin hepsine üçünü de yüksek verdi);
//! bu yüzden yalnızca olumlu–olumsuz ekseni kullanılır.

use std::path::Path;

use crate::model::DiziSiniflayici;
use crate::parcala::Parcalayici;
use crate::{ModelDosyasi, CLS, SEP};

/// emrecan/bert-base-turkish-cased-allnli_tr (MIT); sürümü sabitlenmiştir.
pub const DUYGU_MODELI: ModelDosyasi = ModelDosyasi {
    ad: "bert-base-turkish-cased-allnli_tr.bin",
    url: "https://huggingface.co/emrecan/bert-base-turkish-cased-allnli_tr/resolve/c71182e80ce1bba21d07d1f1dd18ebef5228b0b6/pytorch_model.bin",
    boyut: 442_562_733,
    sha256: "910605b7229d2e9a54de062f5a289ffd11d2e28a4b61e4568dde0c66c7c9ed3d",
};

/// Etiketler: 0 gerektirir, 1 nötr, 2 çelişir.
const SINIF: usize = 3;
/// Paragrafın modele verilen en çok parçası (uzun paragrafın başı alınır).
const PARAGRAF_PARCA: usize = 256;
const OLUMLU: &str = "Bu metin olumlu bir duygu içerir.";
const OLUMSUZ: &str = "Bu metin olumsuz bir duygu içerir.";

pub struct Duygucu {
    parcalayici: Parcalayici,
    model: DiziSiniflayici,
}

impl Duygucu {
    pub fn yukle(dosya: &Path) -> Result<Self, String> {
        Ok(Self {
            parcalayici: Parcalayici::new(),
            model: DiziSiniflayici::yukle(dosya, SINIF)
                .map_err(|e| format!("duygu modeli açılamadı: {e}"))?,
        })
    }

    fn parcalar(&self, metin: &str) -> Vec<u32> {
        metin
            .split_whitespace()
            .flat_map(|k| self.parcalayici.kelime(k))
            .collect()
    }

    /// Önermeyi doğrulama olasılığı: gerektirir / (gerektirir + çelişir).
    fn dogrular(&self, on: &[u32], onerme: &str) -> Result<f32, String> {
        let mut x = on.to_vec();
        let ikinci = x.len();
        x.extend(self.parcalar(onerme));
        x.push(SEP);
        let o = self
            .model
            .cift_olasiliklar(&x, ikinci)
            .map_err(|e| format!("duygu modeli çalışmadı: {e}"))?;
        Ok(o[0] / (o[0] + o[2]).max(1e-6))
    }

    /// Paragrafın tonu (-1 olumsuz … +1 olumlu); kelimesi olmayan paragrafta `None`.
    pub fn ton(&self, metin: &str) -> Result<Option<f32>, String> {
        if !metin.chars().any(char::is_alphanumeric) {
            return Ok(None);
        }
        let mut on = vec![CLS];
        on.extend(self.parcalar(metin));
        on.truncate(PARAGRAF_PARCA);
        on.push(SEP);
        let olumlu = self.dogrular(&on, OLUMLU)?;
        let olumsuz = self.dogrular(&on, OLUMSUZ)?;
        Ok(Some(olumlu - olumsuz))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gercek_model() {
        let Ok(yol) = std::env::var("KATIP_DUYGU_MODEL") else {
            return;
        };
        let d = Duygucu::yukle(Path::new(&yol)).unwrap();
        let iyi = d
            .ton("Bahar gelmişti; bahçede kuşlar ötüyor, çocuklar neşeyle koşuşuyordu.")
            .unwrap()
            .unwrap();
        let kotu = d
            .ton("Annesi öldüğünde çocuk günlerce ağladı, kimse onu teselli edemedi.")
            .unwrap()
            .unwrap();
        let notr = d
            .ton("Tren saat dokuzda istasyondan kalktı.")
            .unwrap()
            .unwrap();
        assert!(iyi > 0.5, "{iyi}");
        assert!(kotu < -0.5, "{kotu}");
        assert!(notr.abs() < 0.3, "{notr}");
        assert_eq!(d.ton("  —  ").unwrap(), None);
    }
}
