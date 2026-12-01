//! Kök sıklığı (`dil_kok_sayimi`): metindeki kelimeleri en olası köklerine
//! indirger; tekrar eden sözcükleri bulmak içindir.

use std::collections::HashMap;

use serde::Serialize;

use super::etiket::{tur_adi, TUR_BILINMIYOR};
use super::{cok_uzun, kesme_mi, kucuk, motor, EN_UZUN_KELIME};

const VARSAYILAN_LIMIT: usize = 200;
/// Kök başına tutulan en çok farklı yüzey biçimi.
const EN_COK_BICIM: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KokSayimi {
    pub kok: String,
    pub tur: &'static str,
    pub adet: usize,
    /// Metinde bu köke bağlanan farklı yüzey biçimleri (küçük harfle).
    pub bicimler: Vec<String>,
}

/// Metni kelimelere ayırır: harfler ve kelime içi kesme işaretleri. Rakam
/// içeren parçalar (1990'larda, 3'ü, A4) ve noktalama atlanır.
pub(crate) fn kelimeler(metin: &str) -> impl Iterator<Item = &str> {
    metin
        .split(|c: char| !(c.is_alphanumeric() || kesme_mi(c)))
        .map(|parca| parca.trim_matches(kesme_mi))
        .filter(|parca| {
            !parca.is_empty() && parca.chars().all(|c| c.is_alphabetic() || kesme_mi(c))
        })
}

/// Tek kelimenin (kök, tür) karşılığı; bilinmeyen kelime kendisidir.
fn kok_bul(kelime: &str) -> (String, &'static str) {
    if cok_uzun(kelime) {
        let mut kisa: String = kucuk(kelime).chars().take(EN_UZUN_KELIME).collect();
        kisa.push('…');
        return (kisa, TUR_BILINMIYOR);
    }
    match motor().analyze(kelime).first() {
        Some(p) => (
            p.display_lemma().to_owned(),
            tur_adi(p.primary_pos, p.secondary_pos),
        ),
        None => (kucuk(kelime), TUR_BILINMIYOR),
    }
}

/// Türk alfabesi sırasına göre karşılaştırma anahtarı (ç, c'den sonra…).
fn sira_anahtari(s: &str) -> Vec<u32> {
    const ALFABE: &str = "abcçdefgğhıijklmnoöprsştuüvyz";
    kucuk(s)
        .chars()
        .map(|c| {
            let c = match c {
                'â' => 'a',
                'î' => 'i',
                'û' => 'u',
                _ => c,
            };
            match ALFABE.chars().position(|a| a == c) {
                Some(i) => i as u32,
                None => 1000 + c as u32,
            }
        })
        .collect()
}

/// Metindeki kelimeleri köklerine indirger ve kök sıklığını çoktan aza döner.
/// `limit` verilmezse (ya da 0 ise) en sık 200 kök döner.
pub fn kok_sayimi(metin: &str, limit: Option<usize>) -> Vec<KokSayimi> {
    let limit = limit.filter(|&n| n > 0).unwrap_or(VARSAYILAN_LIMIT);
    let mut sayimlar: Vec<KokSayimi> = Vec::new();
    let mut kok_dizini: HashMap<(String, &'static str), usize> = HashMap::new();
    // Her farklı yazılış yalnızca bir kez çözümlenir.
    let mut onbellek: HashMap<String, usize> = HashMap::new();

    for ham in kelimeler(metin) {
        if let Some(&i) = onbellek.get(ham) {
            sayimlar[i].adet += 1;
            continue;
        }
        let kelime: String = ham
            .chars()
            .map(|c| if kesme_mi(c) { '\'' } else { c })
            .collect();
        let (kok, tur) = kok_bul(&kelime);
        let i = *kok_dizini
            .entry((kok, tur))
            .or_insert_with_key(|(kok, tur)| {
                sayimlar.push(KokSayimi {
                    kok: kok.clone(),
                    tur,
                    adet: 0,
                    bicimler: Vec::new(),
                });
                sayimlar.len() - 1
            });
        let sayim = &mut sayimlar[i];
        sayim.adet += 1;
        let bicim = if cok_uzun(&kelime) {
            sayim.kok.clone()
        } else {
            kucuk(&kelime)
        };
        if sayim.bicimler.len() < EN_COK_BICIM && !sayim.bicimler.contains(&bicim) {
            sayim.bicimler.push(bicim);
        }
        onbellek.insert(ham.to_owned(), i);
    }

    sayimlar.sort_by_cached_key(|s| (std::cmp::Reverse(s.adet), sira_anahtari(&s.kok), s.tur));
    sayimlar.truncate(limit);
    sayimlar
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bul<'a>(sonuc: &'a [KokSayimi], kok: &str) -> &'a KokSayimi {
        sonuc
            .iter()
            .find(|s| s.kok == kok)
            .unwrap_or_else(|| panic!("{kok} yok: {sonuc:?}"))
    }

    #[test]
    fn kelimelere_ayirir() {
        let k: Vec<&str> =
            kelimeler("Ali'nin 3 kitabı, 1990'larda (e-posta) “Ankara’ya” gitti… A4 'tek'")
                .collect();
        assert_eq!(
            k,
            [
                "Ali'nin",
                "kitabı",
                "e",
                "posta",
                "Ankara’ya",
                "gitti",
                "tek"
            ]
        );
    }

    #[test]
    fn kisa_paragrafta_kok_sayimi() {
        let metin = "Kitap okumayı çok severim. Dün iki kitap aldım; kitapları masaya koydum. \
                     Kitabın kapağı güzeldi, kitaplarımızdan biri kayboldu. Ali İstanbul'dan \
                     geldi, İstanbul'a gidecek. Zorbanta diye bir şey yok, zorbanta!";
        let sonuc = kok_sayimi(metin, None);

        let kitap = bul(&sonuc, "kitap");
        assert_eq!((kitap.tur, kitap.adet), ("Ad", 5));
        assert_eq!(
            kitap.bicimler,
            ["kitap", "kitapları", "kitabın", "kitaplarımızdan"]
        );
        // En sık kök başta.
        assert_eq!(sonuc[0].kok, "kitap");

        let istanbul = bul(&sonuc, "İstanbul");
        assert_eq!((istanbul.tur, istanbul.adet), ("Özel ad", 2));
        assert_eq!(istanbul.bicimler, ["istanbul'dan", "istanbul'a"]);

        let okumak = bul(&sonuc, "okumak");
        assert_eq!((okumak.tur, okumak.adet), ("Fiil", 1));
        assert_eq!(bul(&sonuc, "gelmek").adet, 1);
        assert_eq!(bul(&sonuc, "gitmek").bicimler, ["gidecek"]);
        assert_eq!(bul(&sonuc, "sevmek").adet, 1);

        let bilinmeyen = bul(&sonuc, "zorbanta");
        assert_eq!((bilinmeyen.tur, bilinmeyen.adet), ("Bilinmiyor", 2));

        // Çoktan aza, eşitlikte alfabetik.
        assert!(sonuc.windows(2).all(|w| w[0].adet >= w[1].adet));
        let toplam: usize = sonuc.iter().map(|s| s.adet).sum();
        assert_eq!(toplam, kelimeler(metin).count());
    }

    #[test]
    fn siralama_ve_limit() {
        let sonuc = kok_sayimi("çay cam ağaç çay zeytin ırmak iğne", None);
        let kokler: Vec<&str> = sonuc.iter().map(|s| s.kok.as_str()).collect();
        assert_eq!(kokler, ["çay", "ağaç", "cam", "ırmak", "iğne", "zeytin"]);
        assert_eq!(kok_sayimi("çay cam ağaç çay", Some(2)).len(), 2);
        assert_eq!(kok_sayimi("çay cam ağaç çay", Some(0)).len(), 3);
    }

    #[test]
    fn buyuk_harf_turkce_kurallariyla_kuculur() {
        let sonuc = kok_sayimi("IŞIK ışık Işık", None);
        assert_eq!(sonuc.len(), 1, "{sonuc:?}");
        assert_eq!(sonuc[0].adet, 3);
        assert_eq!(sonuc[0].bicimler, ["ışık"]);
        let sonuc = kok_sayimi("QWXIİ", None);
        assert_eq!(
            (sonuc[0].kok.as_str(), sonuc[0].tur),
            ("qwxıi", "Bilinmiyor")
        );
    }

    #[test]
    fn bicimler_sinirlidir() {
        let ekler = [
            "", "ı", "a", "ta", "tan", "ın", "la", "lar", "ları", "lara", "larda", "lardan",
            "ların", "larla", "ım", "ımız",
        ];
        let metin: String = ekler
            .iter()
            .map(|ek| {
                let govde = if ek.starts_with(['ı', 'a']) {
                    "kitab"
                } else {
                    "kitap"
                };
                format!("{govde}{ek} ")
            })
            .collect();
        let sonuc = kok_sayimi(&metin, None);
        let kitap = bul(&sonuc, "kitap");
        assert_eq!(kitap.adet, ekler.len());
        assert_eq!(kitap.bicimler.len(), EN_COK_BICIM);
    }

    #[test]
    fn yuz_bin_kelimelik_metin() {
        let cumle = "Kitaplarımızdan birini okurken çocuklar bahçede koşuyordu ve \
                     annem bize güzel bir yemek hazırlıyordu ";
        let n = cumle.split_whitespace().count();
        let tekrar = 100_000 / n + 1;
        let metin = cumle.repeat(tekrar);
        let basla = std::time::Instant::now();
        let sonuc = kok_sayimi(&metin, None);
        let sure = basla.elapsed();
        assert_eq!(sonuc.iter().map(|s| s.adet).sum::<usize>(), n * tekrar);
        assert_eq!(bul(&sonuc, "kitap").adet, tekrar);
        assert!(sure.as_secs() < 10, "çok yavaş: {sure:?}");
    }

    #[test]
    fn cok_uzun_parca_kisaltilir() {
        let metin = format!("{} kitap", "a".repeat(50_000));
        let sonuc = kok_sayimi(&metin, None);
        assert_eq!(sonuc.len(), 2);
        let uzun = sonuc.iter().find(|s| s.kok != "kitap").unwrap();
        assert_eq!(uzun.tur, "Bilinmiyor");
        assert_eq!(uzun.kok.chars().count(), EN_UZUN_KELIME + 1);
        assert_eq!(uzun.bicimler, std::slice::from_ref(&uzun.kok));
    }

    #[test]
    fn json_sekli_sozlesmeyle_ayni() {
        let v = serde_json::to_value(kok_sayimi("kitap", None)).unwrap();
        let mut k: Vec<String> = v[0].as_object().unwrap().keys().cloned().collect();
        k.sort();
        assert_eq!(k, ["adet", "bicimler", "kok", "tur"]);
    }
}
