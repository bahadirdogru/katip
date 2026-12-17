//! Modelin işaretlediği kelime için düzeltme üretir. Model yalnızca hatanın
//! türünü söyler; yeni yazımı buradaki TDK yazım kuralları belirler ve sonucu
//! biçimbilim çözümleyicisine (`bilinen`) doğrulatır. Emin olunamayan durumda
//! `None` döner, öneri gösterilmez.

/// Bir kelimenin Türkçede geçerli olup olmadığını söyler.
pub(crate) type Bilinen<'a> = &'a dyn Fn(&str) -> bool;

/// Kuralın kısa açıklaması (arayüzde gösterilir).
pub(crate) fn aciklama(kural: u8) -> &'static str {
    match kural {
        1 => "Bağlaç olan “de/da” ayrı yazılır",
        2 => "“de/da” ünlü uyumuna uyar",
        3 => "Bağlaç olan “de/da”, “te/ta” olmaz",
        4 => "“ya da” ayrı yazılır",
        5 => "Bağlaç olan “de/da” kesmeyle ayrılmaz",
        6 => "Bulunma eki “-de/-da” bitişik yazılır",
        7 => "Bağlaç olan “ki” ayrı yazılır",
        8 => "Kalıplaşmış “ki” bitişik yazılır",
        9 => "Baştaki ünsüzlerin arasına ünlü girmez",
        10 => "İkilemeler ayrı yazılır",
        11 => "Soru eki “mi” ayrı yazılır",
        12 => "Söyleyişteki ünlü daralması yazılmaz",
        13 => "Ünlü düşmesi",
        14 => "Ünlüsü düşürülmeden yazılır",
        15 => "Ünsüz yumuşaması",
        16 => "Bu kelimede ünsüz yumuşamaz",
        17 => "Ses değişimi olmayan birleşik fiil ayrı yazılır",
        18 => "Ses değişimi olan birleşik fiil bitişik yazılır",
        19 | 21 | 22 => "Birleşik kelime bitişik yazılır",
        20 => "Kurallı birleşik fiil bitişik yazılır",
        23 => "Cümle büyük harfle başlar",
        24 => "Düzeltme işareti",
        25 => "Kısaltmanın yazımı",
        _ => "Yazım",
    }
}

/// Kural iki kelimeyi birleştiriyor mu?
pub(crate) fn birlestirir(kural: u8) -> bool {
    matches!(kural, 6 | 8 | 18..=22)
}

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

fn buyut_ilk(s: &str) -> String {
    let mut k = s.chars();
    match k.next() {
        Some('i') => format!("İ{}", k.as_str()),
        Some('ı') => format!("I{}", k.as_str()),
        Some(c) => c.to_uppercase().chain(k).collect(),
        None => String::new(),
    }
}

fn buyuk_mu(s: &str) -> bool {
    s.chars().next().is_some_and(char::is_uppercase)
}

fn unlu(c: char) -> bool {
    "aeıioöuüâîû".contains(c)
}

/// Son ünlü kalınsa `da`, inceyse `de`.
fn ince_mi(s: &str) -> Option<bool> {
    kucuk(s)
        .chars()
        .rev()
        .find(|&c| unlu(c))
        .map(|c| "eiöüî".contains(c))
}

fn sert_biter(s: &str) -> bool {
    kucuk(s)
        .chars()
        .last()
        .is_some_and(|c| "fstkçşhp".contains(c))
}

/// Küçük harfle kurulan adaya özgün kelimenin baş harf biçimini geri verir.
fn bicimle(ozgun: &str, aday: String) -> String {
    if buyuk_mu(ozgun) {
        buyut_ilk(&aday)
    } else {
        aday
    }
}

const DE: [&str; 4] = ["de", "da", "te", "ta"];
const KI_BITISIK: [&str; 7] = ["bel", "halbu", "madem", "meğer", "oysa", "san", "illa"];

/// Tek kelimelik düzeltme; `k` baştaki/sondaki noktalaması atılmış kelimedir.
pub(crate) fn tek(kural: u8, k: &str, cumle_basi: bool, bilinen: Bilinen) -> Option<String> {
    let w = kucuk(k);
    // Türkçe küçültme burada kullanılan harflerde bayt uzunluğunu değiştirebilir
    // (İ→i); dilimlemeler bu yüzden hep küçük biçimde yapılır.
    let yeni = match kural {
        1 | 4 if w == "yada" => "ya da".into(),
        1 | 5 => {
            let ek = DE.into_iter().find(|e| w.ends_with(e))?;
            let govde = w[..w.len() - ek.len()].trim_end_matches('\'');
            if govde.is_empty() || (kural == 5 && !w.contains('\'')) {
                return None;
            }
            // "vardakosta" → "vardakos da" gibi bölmeleri önler; özel adlar serbesttir.
            if !buyuk_mu(k) && !bilinen(govde) {
                return None;
            }
            let ek = if ince_mi(govde)? { "de" } else { "da" };
            // Kesmeli özel adlarda gövdenin içindeki büyük harfler korunur.
            let n = govde.chars().count();
            let ozgun: String = k.chars().take(n).collect();
            return Some(format!("{ozgun} {ek}"));
        }
        2 => match w.as_str() {
            "de" => "da".into(),
            "da" => "de".into(),
            _ => return None,
        },
        3 => match w.as_str() {
            "te" => "de".into(),
            "ta" => "da".into(),
            _ => return None,
        },
        7 => {
            let govde = w.strip_suffix("ki")?;
            if KI_BITISIK.contains(&govde) || !bilinen(govde) {
                return None;
            }
            format!("{govde} ki")
        }
        9 => {
            let mut c: Vec<char> = w.chars().collect();
            if c.len() < 4 || unlu(c[0]) || !unlu(c[1]) || unlu(c[2]) || bilinen(&w) {
                return None;
            }
            c.remove(1);
            c.into_iter().collect::<String>()
        }
        10 => {
            let c: Vec<char> = w.chars().collect();
            let (a, b) = c.split_at(c.len() / 2);
            if a != b || a.len() < 2 || bilinen(&w) {
                return None;
            }
            let yari: String = a.iter().collect();
            format!("{yari} {yari}")
        }
        11 => soru_eki(&w, bilinen)?,
        12 => {
            if bilinen(&w) {
                return None;
            }
            [
                ("ıya", "aya"),
                ("iye", "eye"),
                ("uya", "aya"),
                ("üye", "eye"),
            ]
            .iter()
            .flat_map(|(y, d)| degistir_her(&w, y, d))
            .find(|a| bilinen(a))?
        }
        13 => {
            let c: Vec<char> = w.chars().collect();
            (2..c.len().saturating_sub(2))
                .filter(|&i| {
                    "ıiuü".contains(c[i])
                        && !unlu(c[i - 1])
                        && !unlu(c[i + 1])
                        && unlu(c[i + 2])
                        && bilinen(&c[..i + 2].iter().collect::<String>())
                })
                .map(|i| {
                    let mut a = c.clone();
                    a.remove(i);
                    a.into_iter().collect::<String>()
                })
                .find(|a| bilinen(a))?
        }
        14 => {
            let (kok, unlusu) = [
                ("bur", 'a'),
                ("şur", 'a'),
                ("or", 'a'),
                ("ner", 'e'),
                ("içer", 'i'),
                ("dışar", 'ı'),
                ("iler", 'i'),
                ("yukar", 'ı'),
            ]
            .into_iter()
            .find(|(k, _)| {
                w.strip_prefix(k)
                    .is_some_and(|r| r.starts_with("da") || r.starts_with("de"))
            })?;
            format!("{kok}{unlusu}{}", &w[kok.len()..])
        }
        15 => unsuz(
            &w,
            &[('p', "b"), ('ç', "c"), ('t', "d"), ('k', "ğ"), ('k', "g")],
            bilinen,
        )?,
        16 => unsuz(
            &w,
            &[('b', "p"), ('c', "ç"), ('d', "t"), ('ğ', "k")],
            bilinen,
        )?,
        17 => w
            .char_indices()
            .skip(2)
            .filter(|&(i, _)| ["et", "ed", "ol"].iter().any(|e| w[i..].starts_with(e)))
            .map(|(i, _)| (&w[..i], &w[i..]))
            .find(|(a, b)| bilinen(a) && bilinen(b))
            .map(|(a, b)| format!("{a} {b}"))?,
        23 if cumle_basi && k.chars().next().is_some_and(char::is_lowercase) => {
            return Some(buyut_ilk(k));
        }
        24 => {
            let (duz, inceltmeli) = INCELTME.iter().find(|(d, _)| w.starts_with(d))?;
            format!("{inceltmeli}{}", &w[duz.len()..])
        }
        25 if matches!(
            w.as_str(),
            "prof" | "doç" | "dr" | "av" | "alb" | "gen" | "mah" | "sok" | "cad" | "alm" | "ing"
        ) =>
        {
            return Some(format!("{k}."));
        }
        _ => return None,
    };
    (yeni != w).then(|| bicimle(k, yeni))
}

/// Düzeltme işareti yalnızca anlamı karışmayan köklerde önerilir
/// ("alem/âlem", "aşık/âşık" gibi çiftler yazara bırakılır).
const INCELTME: [(&str, &str); 12] = [
    ("kağıt", "kâğıt"),
    ("kağıd", "kâğıd"),
    ("hikaye", "hikâye"),
    ("dükkan", "dükkân"),
    ("tezgah", "tezgâh"),
    ("rüzgar", "rüzgâr"),
    ("yadigar", "yadigâr"),
    ("karargah", "karargâh"),
    ("dergah", "dergâh"),
    ("mahkum", "mahkûm"),
    ("sükunet", "sükûnet"),
    ("mekan", "mekân"),
];

fn degistir_her<'a>(w: &'a str, y: &'a str, d: &'a str) -> impl Iterator<Item = String> + 'a {
    w.match_indices(y)
        .map(move |(i, _)| format!("{}{d}{}", &w[..i], &w[i + y.len()..]))
}

/// Ünlüden önceki ünsüzü değiştirip ilk geçerli kelimeyi (sondan başa) bulur.
fn unsuz(w: &str, ciftler: &[(char, &str)], bilinen: Bilinen) -> Option<String> {
    if bilinen(w) {
        return None;
    }
    let c: Vec<(usize, char)> = w.char_indices().collect();
    for i in (1..c.len().saturating_sub(1)).rev() {
        if !unlu(c[i + 1].1) {
            continue;
        }
        for (eski, yeni) in ciftler {
            if c[i].1 == *eski {
                let aday = format!("{}{yeni}{}", &w[..c[i].0], &w[c[i + 1].0..]);
                if bilinen(&aday) {
                    return Some(aday);
                }
            }
        }
    }
    None
}

fn soru_eki(w: &str, bilinen: Bilinen) -> Option<String> {
    let yerler: Vec<usize> = w
        .char_indices()
        .map(|(i, _)| i)
        .skip(1)
        .filter(|&i| {
            ["mi", "mı", "mu", "mü"].iter().any(|m| {
                w[i..]
                    .strip_prefix(m)
                    .is_some_and(|r| r.is_empty() || r.starts_with(['y', 's', 'd']))
            })
        })
        .collect();
    let yer = yerler
        .iter()
        .rev()
        .find(|&&i| bilinen(&w[..i]))
        .or_else(|| yerler.last())?;
    Some(format!("{} {}", &w[..*yer], &w[*yer..]))
}

/// İki kelimeyi birleştiren düzeltme.
pub(crate) fn iki(
    kural: u8,
    k1: &str,
    k2: &str,
    cumle_basi: bool,
    bilinen: Bilinen,
) -> Option<String> {
    let (a, b) = (kucuk(k1), kucuk(k2));
    let yeni = match kural {
        6 => {
            if !DE.contains(&b.as_str()) {
                return None;
            }
            let ek = match (ince_mi(&a), sert_biter(&a)) {
                (Some(true), true) => "te",
                (Some(true), false) => "de",
                (Some(false), true) => "ta",
                (Some(false), false) => "da",
                (None, _) => b.as_str(),
            };
            let rakam = k1.ends_with(|c: char| c.is_ascii_digit());
            // "Kanunun da" → "Kanununda", ama "Ankara da" → "Ankara'da".
            let ozel = buyuk_mu(k1) && !cumle_basi && !bilinen(&format!("{a}{ek}"));
            let kesme = if rakam || ozel { "'" } else { "" };
            return Some(format!("{k1}{kesme}{ek}"));
        }
        8 if b == "ki" && KI_BITISIK.contains(&a.as_str()) => format!("{a}{b}"),
        18 => {
            if !["et", "ed", "ol"].iter().any(|e| b.starts_with(e)) {
                return None;
            }
            let son = a.chars().last()?;
            let c: Vec<char> = a.chars().collect();
            let mut adaylar = vec![format!("{a}{son}{b}"), format!("{a}{b}")];
            if c.len() > 3 && "ıiuü".contains(c[c.len() - 2]) {
                let bas: String = c[..c.len() - 2].iter().collect();
                adaylar.insert(0, format!("{bas}{son}{b}"));
                if son == 'p' {
                    adaylar.insert(0, format!("{bas}b{b}"));
                }
            }
            adaylar.into_iter().find(|x| bilinen(x))?
        }
        19 => Some(format!("{a}{b}")).filter(|x| bilinen(x))?,
        20 => {
            let yardimci = ["bil", "ver", "kal", "dur", "gel", "gör", "yaz"];
            if !a.ends_with(unlu) || !yardimci.iter().any(|y| b.starts_with(y)) {
                return None;
            }
            format!("{a}{b}")
        }
        21 if ["hane", "name", "zade"].iter().any(|y| b.starts_with(y)) => format!("{a}{b}"),
        22 if matches!(
            (a.as_str(), b.as_str()),
            (
                "bir",
                "az" | "çok"
                    | "çoğu"
                    | "çoğumuz"
                    | "çoğunuz"
                    | "kaç"
                    | "kaçı"
                    | "kaçımız"
                    | "takım"
            ) | ("her", "hangi")
                | ("hiç", "bir" | "biri" | "birimiz" | "biriniz" | "birisi")
        ) =>
        {
            format!("{a}{b}")
        }
        _ => return None,
    };
    Some(bicimle(k1, yeni))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn motorlu(f: impl Fn(Bilinen)) {
        let m = akana_core::TurkishMorphology::new();
        f(&|k| crate::gecerli(&m, k));
    }

    #[test]
    fn tek_kelimelik_duzeltmeler() {
        motorlu(|b| {
            let t = |kural, k: &str| tek(kural, k, false, b);
            for (kural, yanlis, dogru) in [
                (1, "babasıda", "babası da"),
                (1, "Oda", "O da"),
                (1, "yada", "ya da"),
                (2, "de", "da"),
                (3, "ta", "da"),
                (4, "yada", "ya da"),
                (5, "Ayşe'de", "Ayşe de"),
                (7, "sandımki", "sandım ki"),
                (10, "Yavaşyavaş", "Yavaş yavaş"),
                (11, "geliyormusun", "geliyor musun"),
                (11, "olacakmı", "olacak mı"),
                (11, "gelecekmiymiş", "gelecek miymiş"),
                (12, "başlıyacak", "başlayacak"),
                (12, "söyliyecek", "söyleyecek"),
                (13, "burunu", "burnu"),
                (14, "Burda", "Burada"),
                (15, "Kitapı", "Kitabı"),
                (16, "hukuğu", "hukuku"),
                (17, "yardımetmek", "yardım etmek"),
                (24, "Kağıt", "Kâğıt"),
                (25, "Prof", "Prof."),
            ] {
                assert_eq!(t(kural, yanlis).as_deref(), Some(dogru), "{kural} {yanlis}");
            }
        });
    }

    #[test]
    fn gecerli_kelimeye_dokunmaz() {
        motorlu(|b| {
            for (kural, k) in [
                (1, "vardakosta"),
                (7, "Mademki"),
                (7, "Halbuki"),
                (10, "öteberi"),
                (12, "benliye"),
                (12, "şakıyan"),
                (15, "kitabı"),
                (16, "kitabı"),
                (1, "kitap"),
                (5, "Ankara"),
                (99, "kitap"),
            ] {
                assert_eq!(tek(kural, k, false, b), None, "{kural} {k}");
            }
        });
    }

    #[test]
    fn birlestirmeler() {
        motorlu(|b| {
            for (kural, k1, k2, dogru) in [
                (6, "sen", "de", "sende"),
                (6, "sokak", "da", "sokakta"),
                (6, "Ankara", "da", "Ankara'da"),
                (6, "Kanunun", "da", "Kanununda"),
                (6, "1990", "da", "1990'da"),
                (8, "San", "ki", "Sanki"),
                (18, "red", "etti", "reddetti"),
                (18, "kayıp", "oldu", "kayboldu"),
                (20, "yapa", "bilir", "yapabilir"),
                (20, "uyuya", "kalmış", "uyuyakalmış"),
                (22, "Hiç", "bir", "Hiçbir"),
            ] {
                assert_eq!(
                    iki(kural, k1, k2, false, b).as_deref(),
                    Some(dogru),
                    "{k1} {k2}"
                );
            }
            assert_eq!(iki(18, "kabul", "etti", false, b), None);
            assert_eq!(iki(22, "bir", "gün", false, b), None);
        });
    }

    #[test]
    fn cumle_basi_buyutme() {
        let b: Bilinen = &|_| true;
        assert_eq!(tek(23, "iyi", true, b).as_deref(), Some("İyi"));
        assert_eq!(tek(23, "iyi", false, b), None);
        assert_eq!(tek(23, "İyi", true, b), None);
    }
}
