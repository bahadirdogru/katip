//! Türkçeye duyarlı metin normalleştirme yardımcıları.
//!
//! Üç düzey anahtar kullanılır:
//! * [`normalle`]: NFC + Türkçe küçük harf (İ→i, I→ı) + boşluk daraltma +
//!   baştaki/sondaki noktalama temizliği. Madde başı kimliği budur.
//! * [`duzle`]: `normalle` çıktısının ASCII'ye katlanmış hâli (ç→c, ğ→g, ı→i,
//!   ö→o, ş→s, ü→u, â→a, î→i, û→u). Aksansız aramalar için.
//! * [`soz_anahtari`]: tüm noktalama atılmış `normalle`; tanım, deyim ve
//!   atasözü tekilleştirmesi için.

use std::collections::BTreeSet;
use unicode_normalization::UnicodeNormalization;

/// Türkçe kurallarıyla küçük harfe çevirir (İ→i, I→ı). ASCII küçültme değildir.
pub fn kucult(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'İ' => o.push('i'),
            'I' => o.push('ı'),
            // "i̇" (i + birleşen nokta): Türkçe bilmeyen yazılımların İ küçültmesi.
            '\u{307}' if o.ends_with('i') => {}
            _ => o.extend(c.to_lowercase()),
        }
    }
    o
}

/// İlk harfi Türkçe kurallarıyla büyütür (i→İ, ı→I).
pub fn buyut_ilk(s: &str) -> String {
    let mut it = s.chars();
    match it.next() {
        None => String::new(),
        Some(c) => {
            let mut o = String::with_capacity(s.len() + 1);
            match c {
                'i' => o.push('İ'),
                'ı' => o.push('I'),
                _ => o.extend(c.to_uppercase()),
            }
            o.push_str(it.as_str());
            o
        }
    }
}

/// NFC'ye çevirir, görünmez karakterleri atar, kesme/boşluk türlerini
/// birleştirir ve boşlukları daraltır. Harf büyüklüğüne dokunmaz.
pub fn temizle(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut bosluk = true; // baştaki boşlukları yut
    for c in s.nfc() {
        let c = match c {
            '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}' => continue,
            '’' | '‘' | '`' | '´' | 'ʼ' | '′' => '\'',
            _ => c,
        };
        if c.is_whitespace() {
            if !bosluk {
                o.push(' ');
                bosluk = true;
            }
        } else {
            o.push(c);
            bosluk = false;
        }
    }
    if o.ends_with(' ') {
        o.pop();
    }
    o
}

/// Madde başı anahtarı: temizle + Türkçe küçük harf + çevredeki noktalamayı at.
pub fn normalle(s: &str) -> String {
    let k = kucult(&temizle(s));
    k.trim_matches(|c: char| !c.is_alphanumeric()).to_string()
}

fn duz_harf(c: char) -> char {
    match c {
        'ç' => 'c',
        'ğ' => 'g',
        'ı' | 'î' => 'i',
        'ö' | 'ô' => 'o',
        'ş' => 's',
        'ü' | 'û' => 'u',
        'â' => 'a',
        'ê' => 'e',
        _ => c,
    }
}

/// Metni normalleştirip ASCII'ye katlar (aksansız arama anahtarı).
pub fn duzle(s: &str) -> String {
    normalle(s).chars().map(duz_harf).collect()
}

/// Zaten normalleştirilmiş bir anahtarı katlar (yeniden normalleştirmeden).
pub fn duzle_anahtar(anahtar: &str) -> String {
    anahtar.chars().map(duz_harf).collect()
}

/// Tekilleştirme anahtarı: harf/rakam dışındaki her şey boşluk sayılır
/// (kesme işareti tümüyle atılır), boşluklar daraltılır.
pub fn soz_anahtari(s: &str) -> String {
    let k = kucult(&temizle(s));
    let mut o = String::with_capacity(k.len());
    let mut bosluk = true;
    for c in k.chars() {
        if c == '\'' {
            continue;
        }
        if c.is_alphanumeric() {
            o.push(c);
            bosluk = false;
        } else if !bosluk {
            o.push(' ');
            bosluk = true;
        }
    }
    if o.ends_with(' ') {
        o.pop();
    }
    o
}

/// Tam metin dizini ve sorguları için katlanmış belirteçler.
pub fn belirtecler(s: &str) -> Vec<String> {
    soz_anahtari(s)
        .split(' ')
        .filter(|t| !t.is_empty())
        .map(duzle_anahtar)
        .collect()
}

/// Katlanmış bir gövdenin son ünsüzünü yumuşatır (p→b, t→d, k→g/ğ).
pub(crate) fn yumusat(govde: &str) -> Option<String> {
    let mut cs: Vec<char> = govde.chars().collect();
    let y = match cs.pop()? {
        'p' => 'b',
        't' => 'd',
        'k' => 'g',
        _ => return None,
    };
    cs.push(y);
    Some(cs.into_iter().collect())
}

/// Bir örnek cümlenin verilen madde başını (çekimli de olsa) içerip
/// içermediğini kabaca sınar. Eş anlamlı kümesine ait örnekleri doğru üyeye
/// dağıtmak için kullanılır.
pub fn ornek_uygun(kelime: &str, ornek: &str) -> bool {
    let d = duzle(kelime);
    let Some(son) = d.split(' ').next_back() else {
        return false;
    };
    let mut govde = son.to_string();
    if govde.chars().count() > 4 && (govde.ends_with("mak") || govde.ends_with("mek")) {
        govde.truncate(govde.len() - 3);
    }
    if govde.is_empty() {
        return false;
    }
    let yumusak = yumusat(&govde);
    belirtecler(ornek)
        .iter()
        .any(|t| t.starts_with(&govde) || yumusak.as_deref().is_some_and(|y| t.starts_with(y)))
}

/// İki metnin belirteç kümeleri arasındaki Jaccard benzerliği (0..=1).
/// "ve/veya/bir/da/de/ya/ile" gibi dolgu sözcükleri yok sayılır.
pub fn benzerlik(a: &str, b: &str) -> f32 {
    fn kume(s: &str) -> BTreeSet<String> {
        belirtecler(s)
            .into_iter()
            .filter(|t| !matches!(t.as_str(), "ve" | "veya" | "bir" | "da" | "de" | "ya" | "ile"))
            .collect()
    }
    let (ka, kb) = (kume(a), kume(b));
    if ka.is_empty() || kb.is_empty() {
        return 0.0;
    }
    let ortak = ka.intersection(&kb).count() as f32;
    ortak / (ka.len() as f32 + kb.len() as f32 - ortak)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkce_kucultme() {
        assert_eq!(kucult("IŞIK"), "ışık");
        assert_eq!(kucult("İSTANBUL"), "istanbul");
        assert_eq!(kucult("Iğdır İli"), "ığdır ili");
        assert_eq!(kucult("ıi"), "ıi");
        // i + U+0307 (başka yazılımın ürettiği) tek i olmalı
        assert_eq!(kucult("i\u{307}stanbul"), "istanbul");
        assert_eq!(kucult("ÇĞÖŞÜ"), "çğöşü");
    }

    #[test]
    fn ilk_harf_buyutme() {
        assert_eq!(buyut_ilk("ışık"), "Işık");
        assert_eq!(buyut_ilk("iyi"), "İyi");
        assert_eq!(buyut_ilk("çok"), "Çok");
        assert_eq!(buyut_ilk(""), "");
    }

    #[test]
    fn normallestirme() {
        assert_eq!(normalle("  Göz   Atmak. "), "göz atmak");
        assert_eq!(normalle("«İyi!»"), "iyi");
        assert_eq!(normalle("KÂĞIT"), "kâğıt");
        // NFD girdisi NFC'ye toplanır: u + birleşen iki nokta
        assert_eq!(normalle("gu\u{308}zel"), "güzel");
        // a + birleşen şapka
        assert_eq!(normalle("ka\u{302}r"), "kâr");
        // yumuşak tire ve tipografik kesme
        assert_eq!(normalle("gö\u{ad}zünü"), "gözünü");
        assert_eq!(normalle("Ankara’da"), "ankara'da");
        assert_eq!(normalle("..."), "");
    }

    #[test]
    fn katlama() {
        assert_eq!(duzle("Çığlık"), "ciglik");
        assert_eq!(duzle("IŞIK"), "isik");
        assert_eq!(duzle("İĞNE"), "igne");
        assert_eq!(duzle("kâğıt"), "kagit");
        assert_eq!(duzle("millî"), "milli");
        assert_eq!(duzle("sükûn"), "sukun");
        assert_eq!(duzle("göz"), "goz");
        // şapkalı ve şapkasız aynı anahtara katlanır ama normal anahtarlar farklıdır
        assert_eq!(duzle("kâr"), duzle("kar"));
        assert_ne!(normalle("kâr"), normalle("kar"));
        // I/ı/İ/i dört harfi tek katlanmış anahtarda buluşur
        for h in ["I", "ı", "İ", "i"] {
            assert_eq!(duzle(h), "i");
        }
        assert_ne!(normalle("I"), normalle("İ"));
    }

    #[test]
    fn soz_anahtarlari() {
        assert_eq!(
            soz_anahtari("Bir elin nesi var, iki elin sesi var."),
            soz_anahtari("bir elin nesi var iki elin sesi var")
        );
        assert_eq!(soz_anahtari("Allah'a ısmarladık!"), "allaha ısmarladık");
        assert_eq!(belirtecler("Gözü açık; İŞİ sağlam"), ["gozu", "acik", "isi", "saglam"]);
    }

    #[test]
    fn ornek_eslesmesi() {
        assert!(ornek_uygun("kitap", "Kitabını masaya bıraktı."));
        assert!(ornek_uygun("göz atmak", "Gazeteye şöyle bir göz attı."));
        assert!(ornek_uygun("gitmek", "Eve gidiyorum."));
        assert!(!ornek_uygun("şvester", "Gözlüklerini bulamayan Ahmet hemşiresine seslendi."));
    }

    #[test]
    fn benzerlik_olcusu() {
        assert!(benzerlik("Uzun, yorucu, özenli çalışma", "uzun ve yorucu, özenli çalışma") > 0.99);
        assert!(benzerlik("Görme organı", "Bakış, görüş") < 0.1);
        assert_eq!(benzerlik("", "x"), 0.0);
    }
}
