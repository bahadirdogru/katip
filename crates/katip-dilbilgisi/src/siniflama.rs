//! Kelime düzeyinde sınıflandırma için ortak yardımcılar: kelimeleri parçalara
//! ayırıp modelin sınırını aşan dizileri örtüşen pencerelerle işler. Her
//! kelimenin olasılıkları, kelimenin penceresinin ortasına en yakın olduğu
//! geçişten alınır (kenardaki kelimenin bağlamı eksiktir).

use crate::model::{Etiketleyici, EN_COK_PARCA};
use crate::parcala::Parcalayici;
use crate::{CLS, SEP};

/// Kelimenin etiketi hangi parçasında?
#[derive(Clone, Copy)]
pub(crate) enum Konum {
    /// İlk parça (varlık tanıma, GECTurk).
    Ilk,
    /// Son parça (noktalama: işaret kelimenin ardına gelir).
    Son,
}

/// `kelimeler` için parça olasılıkları; parçası olmayan kelimede `None`.
/// `pencere` bir geçişteki en çok kelime sayısıdır.
pub(crate) fn kelime_olasiliklari(
    p: &Parcalayici,
    m: &Etiketleyici,
    kelimeler: &[&str],
    konum: Konum,
    pencere: usize,
) -> Result<Vec<Option<Vec<f32>>>, String> {
    let parcali: Vec<Vec<u32>> = kelimeler
        .iter()
        .map(|k| {
            let mut v = p.kelime(k);
            v.truncate(32);
            v
        })
        .collect();
    let n = kelimeler.len();
    let mut en_iyi: Vec<Option<(usize, Vec<f32>)>> = vec![None; n];
    let adim = (pencere * 2 / 3).max(1);
    let mut bas = 0;
    while bas < n {
        let mut son = (bas + pencere).min(n);
        // Parça sınırını aşmayacak kadar kelime al.
        let mut toplam = 2;
        for (i, ps) in parcali.iter().enumerate().take(son).skip(bas) {
            if toplam + ps.len() > EN_COK_PARCA {
                son = i.max(bas + 1);
                break;
            }
            toplam += ps.len();
        }
        let mut parcalar = vec![CLS];
        let mut yerler = Vec::with_capacity(son - bas);
        for ps in &parcali[bas..son] {
            yerler.push((!ps.is_empty()).then(|| match konum {
                Konum::Ilk => parcalar.len(),
                Konum::Son => parcalar.len() + ps.len() - 1,
            }));
            parcalar.extend(ps);
        }
        // Tek kelime bile sınırı aşıyorsa (32 parçayla sınırlı olduğundan olmaz) kırp.
        parcalar.truncate(EN_COK_PARCA - 1);
        parcalar.push(SEP);
        let olasilik = m
            .olasiliklar(&parcalar)
            .map_err(|e| format!("model çalışmadı: {e}"))?;
        let orta = (son - bas) as f32 / 2.0;
        for (j, yer) in yerler.into_iter().enumerate() {
            let Some(yer) = yer.filter(|y| *y < olasilik.len() - 1) else {
                continue;
            };
            let uzaklik = ((j as f32 + 0.5) - orta).abs() as usize;
            let w = bas + j;
            if en_iyi[w].as_ref().is_none_or(|(u, _)| uzaklik < *u) {
                en_iyi[w] = Some((uzaklik, olasilik[yer].clone()));
            }
        }
        if son >= n {
            break;
        }
        bas = (bas + adim).min(son);
    }
    Ok(en_iyi.into_iter().map(|e| e.map(|(_, v)| v)).collect())
}

/// En olası sınıf ve olasılığı.
pub(crate) fn en_olasi(v: &[f32]) -> (usize, f32) {
    v.iter()
        .copied()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((0, 0.0))
}

/// Türkçe küçük harf (I → ı, İ → i).
pub(crate) fn tr_kucuk(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            'I' => vec!['ı'],
            'İ' => vec!['i'],
            c => c.to_lowercase().collect(),
        })
        .collect()
}
