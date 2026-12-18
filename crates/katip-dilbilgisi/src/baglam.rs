//! Bağlama göre sıralama: eş anlamlı adayları, cümlede hedef kelimenin yerine ne
//! kadar oturduklarına göre puanlar. BERTurk maskeli dil modeli kullanılır:
//! hedefin yeri adayın parça sayısı kadar maskeyle doldurulur ve adayın her
//! parçasının o konumdaki log olasılığının ortalaması puan olur. Maskeli cümle
//! adaydan bağımsız olduğundan her parça sayısı için tek geçiş yeter.
//!
//! Parçaları tek tek maskeleyip puanlamak (sözde olabilirlik) nadir, çok parçalı
//! kelimeleri kayırıyordu; 60 cümlelik denemede sözlük sırasını geçemedi.
//! Bütün kelime maskesi ilk öneriyi 18/60'tan 46/60'a çıkardı.

use std::collections::HashMap;
use std::path::Path;

use crate::{model, parcala, ModelDosyasi, CLS, SEP};

const MASKE: u32 = 4;
/// Hedefin iki yanında modele verilecek en çok parça.
const BAGLAM_PARCA: usize = 200;
/// Bundan çok parçalı aday puanlanmaz.
const EN_COK_ADAY_PARCA: usize = 8;

/// BERTurk (dbmdz/bert-base-turkish-cased, MIT); sürümü sabitlenmiştir.
pub const BAGLAM_MODELI: ModelDosyasi = ModelDosyasi {
    ad: "bert-base-turkish-cased.safetensors",
    url: "https://huggingface.co/dbmdz/bert-base-turkish-cased/resolve/b6e1de16c983e0f2c70664591ea3f22810072608/model.safetensors",
    boyut: 444_996_256,
    sha256: "18e29c6c61a046ab18fa48aeec3dce1285b09c5648d9ba68da1474940b9a9fcd",
};

pub struct Siralayici {
    parcalayici: parcala::Parcalayici,
    model: model::Mlm,
}

impl Siralayici {
    pub fn yukle(dosya: &Path) -> Result<Self, String> {
        Ok(Self {
            parcalayici: parcala::Parcalayici::new(),
            model: model::Mlm::yukle(dosya)
                .map_err(|e| format!("BERTurk modeli açılamadı: {e}"))?,
        })
    }

    fn parcalar(&self, metin: &str) -> Vec<u32> {
        metin
            .split_whitespace()
            .flat_map(|k| self.parcalayici.kelime(k))
            .collect()
    }

    /// Hedefin önündeki ve ardındaki metinle her adayın puanı (büyük olan daha
    /// uygun). Bağlam hedefin cümlesiyle sınırlanır. Puanlanamayan aday `None`.
    pub fn puanla(
        &self,
        once: &str,
        sonra: &str,
        adaylar: &[String],
    ) -> Result<Vec<Option<f32>>, String> {
        let (once, sonra) = cumle_sinirla(once, sonra);
        let mut a = self.parcalar(once);
        if a.len() > BAGLAM_PARCA {
            a.drain(..a.len() - BAGLAM_PARCA);
        }
        let mut z = self.parcalar(sonra);
        z.truncate(BAGLAM_PARCA);
        let bas = 1 + a.len();
        let mut onbellek: HashMap<usize, Vec<Vec<f32>>> = HashMap::new();
        adaylar
            .iter()
            .map(|aday| {
                let c = self.parcalar(aday);
                if c.is_empty() || c.len() > EN_COK_ADAY_PARCA {
                    return Ok(None);
                }
                let lp = match onbellek.entry(c.len()) {
                    std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                    std::collections::hash_map::Entry::Vacant(e) => {
                        let mut dizi = vec![CLS];
                        dizi.extend(&a);
                        dizi.extend(std::iter::repeat_n(MASKE, c.len()));
                        dizi.extend(&z);
                        dizi.push(SEP);
                        let konumlar: Vec<usize> = (bas..bas + c.len()).collect();
                        e.insert(
                            self.model
                                .log_olasiliklar(&dizi, &konumlar)
                                .map_err(|e| format!("sıralama yapılamadı: {e}"))?,
                        )
                    }
                };
                let toplam: f32 = c.iter().enumerate().map(|(i, &p)| lp[i][p as usize]).sum();
                Ok(Some(toplam / c.len() as f32))
            })
            .collect()
    }
}

fn cumle_sonu(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | '…' | '\n')
}

/// Bağlamı hedefin bulunduğu cümleye indirir: öndeki metinde son cümle sonundan
/// sonrası, ardındaki metinde ilk cümle sonuna kadarı (işaret dâhil).
pub fn cumle_sinirla<'a>(once: &'a str, sonra: &'a str) -> (&'a str, &'a str) {
    let once = match once.trim_end().rfind(cumle_sonu) {
        Some(i) => {
            let kalan = &once[i..];
            let atla = kalan.chars().next().map_or(0, char::len_utf8);
            // "dedi." gibi tırnak/konuşma çizgisiyle süren cümlelerde işaret de gider.
            &once[i + atla..]
        }
        None => once,
    };
    let sonra = match sonra.find(cumle_sonu) {
        Some(i) => {
            // Art arda işaretler ("...", "?!") ve kapanan tırnak cümleye dâhildir.
            let son = sonra[i..]
                .char_indices()
                .find(|&(_, c)| {
                    !(cumle_sonu(c) && c != '\n') && !matches!(c, '"' | '”' | '’' | '»')
                })
                .map_or(sonra.len(), |(j, _)| i + j);
            &sonra[..son]
        }
        None => sonra,
    };
    (once, sonra)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cumleye_indirir() {
        assert_eq!(
            cumle_sinirla(
                "Hava güzeldi. Kız ",
                " bir sesle şarkı söyledi! Sonra gitti."
            ),
            (" Kız ", " bir sesle şarkı söyledi!")
        );
        assert_eq!(cumle_sinirla("Baştan ", " sona"), ("Baştan ", " sona"));
        assert_eq!(
            cumle_sinirla("Bitti...\nYeni ", " satır… Öteki"),
            ("Yeni ", " satır…")
        );
        assert_eq!(cumle_sinirla("", " dedi.” Sonra"), ("", " dedi.”"));
    }

    /// Gerçek modelle: `KATIP_BERTURK`, BERTurk safetensors dosyasının yolu.
    #[test]
    fn gercek_model() {
        let Ok(dosya) = std::env::var("KATIP_BERTURK") else {
            eprintln!("KATIP_BERTURK yok, atlandı");
            return;
        };
        let s = Siralayici::yukle(dosya.as_ref()).unwrap();
        let sirala = |once: &str, sonra: &str, adaylar: &[&str]| -> Vec<String> {
            let adaylar: Vec<String> = adaylar.iter().map(|s| s.to_string()).collect();
            let p = s.puanla(once, sonra, &adaylar).unwrap();
            let mut v: Vec<(String, f32)> = adaylar
                .into_iter()
                .zip(p)
                .filter_map(|(a, p)| Some((a, p?)))
                .collect();
            v.sort_by(|x, y| y.1.total_cmp(&x.1));
            v.into_iter().map(|x| x.0).collect()
        };
        let ad = ["ciddi", "kilolu", "yavaş", "usul"];
        assert_eq!(
            sirala("Yaşlı adam ", " adımlarla yürüyordu.", &ad)[0],
            "yavaş"
        );
        assert_eq!(
            sirala("Hastanın durumu çok ", ", hemen ameliyata alındı.", &ad)[0],
            "ciddi"
        );
        let ad = ["süratli", "çabuk", "şiddetle", "acul"];
        assert_eq!(
            sirala("İstanbul'a ", " bir trenle gitti.", &ad)[0],
            "süratli"
        );
        // Puanlanamayan aday atlanır.
        let p = s
            .puanla("Bir ", " gün.", &["".into(), "güzel".into()])
            .unwrap();
        assert!(p[0].is_none() && p[1].is_some());
    }
}
