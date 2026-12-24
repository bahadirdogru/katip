//! LLM'siz dil özellikleri: biçimbilimsel çözümleme, çekim tablosu, heceleme,
//! deasciify ve kök sayımı. Motor `akana-core`'dur (Zemberek sözlüğü ve
//! biçim dizimi üzerine kural tabanlı çözümleyici); ağ ya da model gerekmez.
//!
//! Sözleşme `src/lib/api/dil.ts` dosyasıdır; komut sarmalayıcıları
//! `commands.rs` içindedir. Buradaki işlevler eşzamanlıdır ve ilk çağrıda
//! motoru kurdukları (~¼ sn) için arayüz iş parçacığında çağrılmamalıdır.

mod cekim;
mod cozumle;
mod editoryal;
mod etiket;
mod istatistik;
mod noktalama;
mod sayim;
mod tutarlilik;
mod uslup;

use std::sync::OnceLock;

use akana_core::{TurkishDeasciifier, TurkishMorphology, TurkishSyllabifier};

pub use cekim::{cekimle, CekimBolumu, CekimSatiri, CekimTablosu};
pub use cozumle::{cozumle, EkBilgisi, KelimeAnalizi, KelimeCozumu};
pub use editoryal::{
    degerlendir as editor_degerlendir, BolumGirdisi, BolumRaporu, EditorRaporu, Okur,
};
pub use istatistik::{metin_istatistigi, BulunanSoz, MetinIstatistigi, NadirKelime};
pub use noktalama::{denetle as noktalama_kurallari, virgul_konmaz};
pub use sayim::{kok_bicimleri, kok_sayimi, KokBicimleri, KokSayimi};
pub use uslup::{bolum_olcumleri, uyarla, BolumOlcumu, Uslup};

/// Bundan uzun "kelimeler" çözümleyiciye verilmez (Türkçenin en uzun
/// sözcükleri 70 harf dolayındadır; fazlası yapıştırılmış çöp metindir).
pub(crate) const EN_UZUN_KELIME: usize = 80;

static MOTOR: OnceLock<TurkishMorphology> = OnceLock::new();

/// Paylaşılan çözümleyici; ilk çağrıda kurulur (sözlük ikiliye gömülüdür).
pub(crate) fn motor() -> &'static TurkishMorphology {
    MOTOR.get_or_init(TurkishMorphology::new)
}

/// Türkçe kurallarıyla küçük harfe çevirir (İ→i, I→ı).
pub(crate) fn kucuk(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'I' => out.push('ı'),
            'İ' => out.push('i'),
            _ => out.extend(c.to_lowercase()),
        }
    }
    out
}

pub(crate) fn kesme_mi(c: char) -> bool {
    matches!(c, '\'' | '’' | 'ʼ' | '‘')
}

/// Baştaki/sondaki boşluk ve noktalamayı atar, kesme işaretini tekleştirir.
pub(crate) fn temizle(kelime: &str) -> String {
    kelime
        .trim_matches(|c: char| !c.is_alphanumeric())
        .chars()
        .map(|c| if kesme_mi(c) { '\'' } else { c })
        .collect()
}

pub(crate) fn cok_uzun(kelime: &str) -> bool {
    kelime.chars().count() > EN_UZUN_KELIME
}

/// Kelime, çözümleyicinin sözlüğünde özel ad olarak geçiyor mu ("Zeynep", "Foça")?
/// Çekimli hâli de sayılır. Yazım denetimi, büyük harfle başlayıp yazım sözlüğünde
/// bulunmayan kelimeleri buna sorar.
pub fn ozel_ad_mi(kelime: &str) -> bool {
    !cok_uzun(kelime)
        && motor()
            .analyze(kelime)
            .iter()
            .any(|p| p.secondary_pos == akana_core::SecondaryPos::ProperNoun)
}

/// Kelimeyi hecelerine ayırır ("kitaplarımızdan" → ki-tap-la-rı-mız-dan).
pub fn hecele(kelime: &str) -> Vec<String> {
    let kelime = temizle(kelime);
    if kelime.is_empty() {
        return Vec::new();
    }
    if cok_uzun(&kelime) {
        return vec![kelime];
    }
    TurkishSyllabifier::syllabify(&kelime)
        .into_iter()
        .filter(|h| !h.is_empty())
        .collect()
}

/// ASCII yazılmış Türkçe metni Türkçe karakterlere çevirir (öneridir).
pub fn deasciify(metin: &str) -> String {
    TurkishDeasciifier::deasciify(metin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ozel_ad_mi_bilinen_adlari_tanir() {
        for ad in ["Zeynep", "Mehmet", "Ayşe", "Foça", "Bozcaada", "Ankara"] {
            assert!(ozel_ad_mi(ad), "{ad} özel ad sayılmalı");
        }
        // Yanlış yazılmış kelime büyük harfle başlasa da özel ad sayılmaz.
        for yanlis in [
            "Herkez", "Yalnış", "Geliyorm", "Kitab", "Guzel", "Yesil", "Igdir",
        ] {
            assert!(!ozel_ad_mi(yanlis), "{yanlis} özel ad sayılmamalı");
        }
    }

    #[test]
    fn hecele_ayirir() {
        assert_eq!(
            hecele("kitaplarımızdan"),
            ["ki", "tap", "la", "rı", "mız", "dan"]
        );
        assert_eq!(hecele("  saat, "), ["sa", "at"]);
        assert_eq!(hecele("Türkçe"), ["Türk", "çe"]);
        assert_eq!(hecele("İstanbul'dan").concat(), "İstanbul'dan");
    }

    #[test]
    fn deasciify_cevirir() {
        assert_eq!(
            deasciify("Turkce ogrenmek cok guzel"),
            "Türkçe öğrenmek çok güzel"
        );
        let turkce = "Zaten Türkçe yazılmış bir cümle değişmemeli";
        assert_eq!(deasciify(turkce), turkce);
    }

    #[test]
    fn kucuk_harf_turkce_kurallariyla() {
        assert_eq!(kucuk("ISIK İstanbul ÇĞÖŞÜ"), "ısık istanbul çğöşü");
    }

    #[test]
    fn temizle_noktalamayi_atar() {
        assert_eq!(temizle("  “Ankara’nın”, "), "Ankara'nın");
        assert_eq!(temizle("(kitap)..."), "kitap");
        assert_eq!(temizle("..."), "");
    }

    #[test]
    fn saglamlik_panik_yok() {
        let uzun = "a".repeat(100_000);
        let uzun_ekli = "kitap".to_owned() + &"lar".repeat(20_000);
        let girdiler = [
            "",
            "   ",
            "😀",
            "kitap😀lar",
            "👨‍👩‍👧",
            "12345",
            "1990'larda",
            "'",
            "Ali''nin",
            "ko\u{0307}pek",
            "a\0b",
            "ISIK",
            "e-posta",
            "...",
            "日本語",
            "مرحبا",
            "kitap\nlar",
            uzun.as_str(),
            uzun_ekli.as_str(),
        ];
        for girdi in girdiler {
            let analiz = cozumle(girdi);
            assert_eq!(analiz.bilinen, !analiz.cozumler.is_empty());
            let _ = cekimle(girdi, None);
            let _ = cekimle(girdi, Some("Fiil"));
            let _ = hecele(girdi);
            let _ = deasciify(girdi);
            let _ = kok_sayimi(girdi, None);
            let _ = kok_sayimi(girdi, Some(0));
        }
        assert!(!cozumle(&uzun).bilinen);
        assert!(cekimle(&uzun, None).is_err());
        assert!(cekimle("", None).is_err());
        assert!(kok_sayimi("", None).is_empty());
        assert!(kok_sayimi("😀 ... 123", None).is_empty());
    }
}
