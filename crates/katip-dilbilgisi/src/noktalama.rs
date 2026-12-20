//! Eksik noktalama önerileri: eksik virgül, bitmemiş görünen cümle ve soru
//! işareti olması gereken nokta. Model: uygarkurt/bert-restore-punctuation-
//! turkish (MIT, BERTurk tabanlı; nokta, virgül ve soru işareti).
//!
//! Model noktalamasız metin üzerinde eğitildi. Bu yüzden paragrafın kelimeleri
//! noktalamadan arındırılarak verilir; modelin tahmini yazarın koyduğuyla
//! karşılaştırılır ve yalnızca model çok eminse öneri yapılır. Yazarın koyduğu
//! virgülü silmek önerilmez: üslup tercihidir.
//!
//! Ölçüm (8 Ömer Seyfettin hikâyesi ve Pembe İncili Kaftan, 8.175 kelime;
//! yazarın noktalaması doğru kabul edildi): model virgüllerin %62'sini %75
//! kesinlikle bulur. Seçilen 0,85 eşiğinde yazarın virgül koymadığı yere 6 kez
//! virgül önerdi (çoğu yerinde: "anam, babam, efendim, …"); virgülleri silinmiş
//! üç hikâyede (279 virgül) 86'sını geri buldu. ytu-ce-cosmos ve thealper2
//! modelleri aynı ölçümde çok daha fazla yanlış öneri verdi.

use std::path::Path;

use crate::model::Etiketleyici;
use crate::parcala::Parcalayici;
use crate::siniflama::{en_olasi, kelime_olasiliklari, Konum};
use crate::{kelimeler, Kelime, ModelDosyasi, Utf16};

/// uygarkurt/bert-restore-punctuation-turkish (MIT); sürümü sabitlenmiştir.
pub const NOKTALAMA_MODELI: ModelDosyasi = ModelDosyasi {
    ad: "bert-restore-punctuation-turkish.bin",
    url: "https://huggingface.co/uygarkurt/bert-restore-punctuation-turkish/resolve/dd8b9481ed3b3c05110d7e041ecbeb6a1c23b8b0/pytorch_model.bin",
    boyut: 440_191_469,
    sha256: "c44184c34c50a01bd8546c232bcb33152b378a4c0d8355d13ae8a66f53aa0c70",
};

/// Etiketler: 0 yok, 1 nokta, 2 virgül, 3 soru işareti.
const SINIF: usize = 4;
const PENCERE: usize = 60;

/// Öneri eşikleri (ölçümle seçildi; bkz. modül belgesi).
pub const VIRGUL_ESIGI: f32 = 0.85;
pub const CUMLE_SONU_ESIGI: f32 = 0.95;
pub const SORU_ESIGI: f32 = 0.95;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoktalamaTuru {
    /// Kelimeden sonra virgül eksik.
    Virgul,
    /// Cümle burada bitiyor gibi; nokta eksik.
    CumleSonu,
    /// Nokta yerine soru işareti.
    Soru,
}

impl NoktalamaTuru {
    pub fn ad(self) -> &'static str {
        match self {
            Self::Virgul => "virgul",
            Self::CumleSonu => "cumle_sonu",
            Self::Soru => "soru",
        }
    }

    pub fn aciklama(self) -> &'static str {
        match self {
            Self::Virgul => "Burada virgül gerekebilir.",
            Self::CumleSonu => "Cümle burada bitiyor olabilir; nokta eksik.",
            Self::Soru => "Soru cümlesi gibi görünüyor; nokta yerine soru işareti gerekebilir.",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NoktalamaOnerisi {
    /// Değiştirilecek aralık (UTF-16): kelime ve varsa ardındaki nokta.
    pub bas: usize,
    pub son: usize,
    pub asil: String,
    pub oneri: String,
    pub tur: NoktalamaTuru,
    pub guven: f32,
}

pub struct Noktalayici {
    parcalayici: Parcalayici,
    model: Etiketleyici,
}

/// Kelimenin ardındaki noktalama (tırnak ve parantez sayılmaz).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Ardindaki {
    Yok,
    Nokta,
    Baska,
}

fn ardindaki(k: &Kelime, metin: &str) -> Ardindaki {
    let kuyruk = &metin[k.son..k.bas + kelime_uzunlugu(k, metin)];
    let isaret: String = kuyruk
        .chars()
        .filter(|c| {
            !matches!(
                c,
                '"' | '\'' | '“' | '”' | '‘' | '’' | ')' | ']' | '»' | '«'
            )
        })
        .collect();
    if isaret.is_empty() {
        Ardindaki::Yok
    } else if isaret == "." {
        Ardindaki::Nokta
    } else {
        Ardindaki::Baska
    }
}

/// Kelimenin metindeki tam uzunluğu (noktalamasıyla), baştaki bayttan.
fn kelime_uzunlugu(k: &Kelime, metin: &str) -> usize {
    // `tam`, tekleştirilmiş biçimdir; metindeki asıl uzunluğu boşluğa kadar ölç.
    let geri = &metin[k.bas..];
    geri.find(char::is_whitespace).unwrap_or(geri.len())
}

impl Noktalayici {
    pub fn yukle(dosya: &Path) -> Result<Self, String> {
        Ok(Self {
            parcalayici: Parcalayici::new(),
            model: Etiketleyici::yukle(dosya, SINIF)
                .map_err(|e| format!("noktalama modeli açılamadı: {e}"))?,
        })
    }

    /// Metindeki noktalama önerileri, metindeki sırayla. Her satır ayrı
    /// paragraf olarak değerlendirilir.
    pub fn denetle(&self, metin: &str) -> Result<Vec<NoktalamaOnerisi>, String> {
        let hepsi: Vec<Kelime> = kelimeler(metin)
            .into_iter()
            .filter(|k| !k.cekirdek.is_empty())
            .collect();
        let mut out = Vec::new();
        let mut utf16 = Utf16::new(metin);
        let mut bas = 0;
        for i in 0..hepsi.len() {
            if !(hepsi[i].satir_sonu || i + 1 == hepsi.len()) {
                continue;
            }
            let paragraf = &hepsi[bas..=i];
            bas = i + 1;
            let girdi: Vec<&str> = paragraf.iter().map(|k| k.cekirdek.as_str()).collect();
            let olasilik =
                kelime_olasiliklari(&self.parcalayici, &self.model, &girdi, Konum::Son, PENCERE)?;
            // Paragrafın son kelimesinde öneri yapılmaz (paragraf sonu ayrıca bellidir).
            for j in 0..paragraf.len().saturating_sub(1) {
                let Some(o) = &olasilik[j] else { continue };
                let k = &paragraf[j];
                let sonraki = &paragraf[j + 1];
                let (sinif, guven) = en_olasi(o);
                let ard = ardindaki(k, metin);
                let tur = match (sinif, ard) {
                    (2, Ardindaki::Yok) if guven >= VIRGUL_ESIGI => NoktalamaTuru::Virgul,
                    // Ardından küçük harfle süren kelimeden sonra cümle bitmez.
                    (1, Ardindaki::Yok)
                        if guven >= CUMLE_SONU_ESIGI
                            && sonraki
                                .cekirdek
                                .chars()
                                .next()
                                .is_some_and(char::is_uppercase) =>
                    {
                        NoktalamaTuru::CumleSonu
                    }
                    (3, Ardindaki::Nokta) if guven >= SORU_ESIGI => NoktalamaTuru::Soru,
                    _ => continue,
                };
                let (b, s, oneri) = match tur {
                    NoktalamaTuru::Virgul => (k.bas, k.son, format!("{},", &metin[k.bas..k.son])),
                    NoktalamaTuru::CumleSonu => {
                        (k.bas, k.son, format!("{}.", &metin[k.bas..k.son]))
                    }
                    NoktalamaTuru::Soru => {
                        // Kelimeden sonraki ilk nokta soru işaretine döner.
                        let n = metin[k.son..].find('.').map(|n| k.son + n);
                        let Some(n) = n else { continue };
                        (k.bas, n + 1, format!("{}?", &metin[k.bas..n]))
                    }
                };
                out.push(NoktalamaOnerisi {
                    bas: utf16.cevir(b),
                    son: utf16.cevir(s),
                    asil: metin[b..s].to_owned(),
                    oneri,
                    tur,
                    guven,
                });
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ardindaki_isaret() {
        let metin = "Ali geldi. \"Gel\", dedi; sonra (gitti) Ahmet";
        let k = kelimeler(metin);
        let a: Vec<Ardindaki> = k.iter().map(|k| ardindaki(k, metin)).collect();
        assert_eq!(
            a,
            [
                Ardindaki::Yok,
                Ardindaki::Nokta,
                Ardindaki::Baska,
                Ardindaki::Baska,
                Ardindaki::Yok,
                Ardindaki::Yok,
                Ardindaki::Yok
            ]
        );
    }

    #[test]
    fn gercek_model() {
        let Ok(yol) = std::env::var("KATIP_NOKTALAMA_MODEL") else {
            return;
        };
        let n = Noktalayici::yukle(Path::new(&yol)).unwrap();
        let metin =
            "Eve geldiğimde annem babam kardeşlerim hepsi oradaydı. Bu kitabı sen mi aldın. Evet.";
        let o = n.denetle(metin).unwrap();
        let ozet: Vec<(&str, &str)> = o
            .iter()
            .map(|x| (x.asil.as_str(), x.oneri.as_str()))
            .collect();
        assert!(ozet.contains(&("babam", "babam,")), "{ozet:?}");
        assert!(ozet.contains(&("aldın.", "aldın?")), "{ozet:?}");
        // Önerilen aralık metindeki asıl yazıyla örtüşür (UTF-16).
        let u: Vec<u16> = metin.encode_utf16().collect();
        for x in &o {
            assert_eq!(String::from_utf16(&u[x.bas..x.son]).unwrap(), x.asil);
        }
    }
}
