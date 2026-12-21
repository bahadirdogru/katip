//! Metin tanıma sonrası Türkçe düzeltme. Yalnızca Tesseract'ın Türkçe modelinde ölçülmüş
//! hatalar düzeltilir: i okunan ı (kızını → kizini), ü okunan û (sükûn → sükün) ve I okunan
//! sözcük başı İ (İsmail → Ismail). Doğru okunmuş sözcüğü bozmamak öndedir:
//! 1. Çözümleyicinin (akana) tanımadığı sözcükte bu harflerin en fazla iki (yalnızca i/ı
//!    karışmasında üç) değişiklikli biçimleri denenir; tanınan tek bir en az değişiklikli
//!    biçim varsa o alınır, birden çoksa sözcüğe dokunulmaz. Cümle içinde büyük harfle
//!    başlayan sözcüğe (özel ad), belgede yinelenen biçime (ad, ağız) ve tireli sözcüğün
//!    parçalarına bu adım uygulanmaz.
//! 2. Sözcük başındaki büyük "I": çözümleyici onu hem I hem İ sayar; yalnızca "i"li okuma
//!    tanınıyorsa "İ" yazılır (Ismail → İsmail, Işık değişmez). Yabancı adlara dokunulmaz.
//!
//! Düzeltme işareti düşen a ve i (Dîvan → Divan) geri konmaz: hangi yazımın basılı olduğu
//! bilinemez (silah/silâh).

use std::collections::HashMap;

use crate::dil::{self, kucuk};

/// Bundan uzun sözcüklerde aday üretilmez (aday sayısı karesel büyür).
const EN_UZUN: usize = 30;

/// Küçük harfli bir harfin asıl biçimi olabilecek harf.
fn karisan(c: char) -> Option<char> {
    match c {
        'i' => Some('ı'),
        'ü' => Some('û'),
        _ => None,
    }
}

/// "I" ile yazılan yabancı adlar; "İ"li okumaları da tanındığı için ayrıca korunur.
const YABANCI_ADLAR: &[&str] = &[
    "Iago",
    "Ian",
    "Ibiza",
    "Icarus",
    "Ichabod",
    "Ida",
    "Idaho",
    "Iggy",
    "Ignacio",
    "Ignatius",
    "Igor",
    "Ike",
    "Illinois",
    "Ilsa",
    "Ilse",
    "Ilya",
    "Imogen",
    "Indiana",
    "Indianapolis",
    "Ines",
    "Inez",
    "Inga",
    "Inge",
    "Ingmar",
    "Ingram",
    "Ingrid",
    "Inn",
    "Innsbruck",
    "Instagram",
    "Intel",
    "Iowa",
    "Ira",
    "Irena",
    "Irene",
    "Irina",
    "Iris",
    "Irma",
    "Irvin",
    "Irving",
    "Irwin",
    "Isaac",
    "Isabel",
    "Isabella",
    "Isabelle",
    "Isadora",
    "Isaiah",
    "Ishmael",
    "Isidore",
    "Isidro",
    "Isla",
    "Isolde",
    "Ivan",
    "Ivana",
    "Ivanov",
    "Ivanovich",
    "Ivanoviç",
    "Ivanovna",
    "Ivar",
    "Ivo",
    "Ivy",
];

fn buyuk(c: char) -> char {
    match c {
        'i' => 'İ',
        'ı' => 'I',
        _ => c.to_uppercase().next().unwrap_or(c),
    }
}

/// Çözümleyicinin tanıdığı bir sözcük mü (çözümleyici bilinmeyen sözcüğe çözüm vermez).
pub(crate) fn gecerli(sozcuk: &str) -> bool {
    !sozcuk.is_empty() && !dil::cok_uzun(sozcuk) && !dil::motor().analyze(sozcuk).is_empty()
}

/// Sözcük geçerli ya da bu katmanca tek anlamlı biçimde düzeltilebilir mi.
pub(crate) fn gecerli_ya_da_duzeltilebilir(sozcuk: &str) -> bool {
    let (govde, ek) = govde_ve_ek(sozcuk);
    gecerli(sozcuk) || aday_bul(govde, ek).is_some()
}

/// Gövde ve kesmeyle ayrılan ek ("Ismail" + "'in").
fn govde_ve_ek(parca: &str) -> (&str, &str) {
    parca.split_at(parca.find(dil::kesme_mi).unwrap_or(parca.len()))
}

/// Çözümleyici düzeltme işaretini yok sayar: eklenen "û", bütün çözümlerin sözlük biçiminde
/// de o yerde olmalı (mükâbele → mûkâbele, güzü → gûzü olmaz).
fn sapka_yerinde(aday: &str) -> bool {
    let sapkali = |s: &str| -> Vec<usize> {
        let harfler = s.chars().enumerate();
        let yerler = harfler.filter(|(_, c)| matches!(c, 'û' | 'Û'));
        yerler.map(|(i, _)| i).collect()
    };
    let yerler = sapkali(aday);
    yerler.is_empty()
        || dil::motor().analyze(aday).iter().all(|c| {
            let sozluk = sapkali(c.display_lemma());
            yerler.iter().all(|y| sozluk.contains(y))
        })
}

/// Birinci adım: tanınmayan sözcüğün tek en az değişiklikli tanınan biçimi (en çok iki harf;
/// yalnızca i/ı ise üç harf).
fn aday_bul(govde: &str, ek: &str) -> Option<String> {
    let ozgun: Vec<char> = govde.chars().collect();
    let harfler: Vec<char> = kucuk(govde).chars().collect();
    if harfler.len() != ozgun.len() || harfler.len() > EN_UZUN {
        return None; // küçültme harf sayısını değiştirdi (birleşik işaretler) ya da uzun
    }
    let yerler: Vec<(usize, char)> = harfler
        .iter()
        .enumerate()
        .filter_map(|(i, &c)| Some((i, karisan(c)?)))
        .collect();
    let mut bulunan: Vec<String> = Vec::new();
    let mut dene = |degisen: &[(usize, char)]| {
        let mut aday = ozgun.clone();
        for &(i, y) in degisen {
            aday[i] = if ozgun[i].is_uppercase() { buyuk(y) } else { y };
        }
        let s = aday.into_iter().collect::<String>() + ek;
        if gecerli(&s) && sapka_yerinde(&s) {
            bulunan.push(s);
        }
        bulunan.len()
    };
    // Önce tek değişiklikliler; yoksa iki değişiklikliler.
    let mut adet = 0;
    for &a in &yerler {
        adet = dene(&[a]);
    }
    if adet == 0 {
        for (k, &a) in yerler.iter().enumerate() {
            for &b in &yerler[k + 1..] {
                adet = dene(&[a, b]);
            }
        }
    }
    // Noktalı/noktasız i karışması çoğu kez sözcüğün bütün i'lerine yayılır (kizini →
    // kızını): yalnızca i/ı için üç değişiklik de denenir.
    if adet == 0 {
        let iler: Vec<_> = yerler.iter().copied().filter(|&(_, y)| y == 'ı').collect();
        for (k, &a) in iler.iter().enumerate() {
            for (m, &b) in iler.iter().enumerate().skip(k + 1) {
                for &c in &iler[m + 1..] {
                    dene(&[a, b, c]);
                }
            }
        }
    }
    // Birden çok eşit aday: hangisi olduğu bilinemez, dokunulmaz.
    (bulunan.len() == 1).then(|| bulunan.remove(0))
}

/// İkinci adım: sözcük başındaki "I", yalnızca "i"li okuma tanınıyorsa "İ" olur.
fn bas_i(sozcuk: &str) -> Option<String> {
    let kalan = sozcuk.strip_prefix('I')?;
    // Kesmeden sonraki ek denemeye katılmaz ("istanbul'da" küçük harfle tanınmaz).
    let (govde, _) = govde_ve_ek(sozcuk);
    if YABANCI_ADLAR.contains(&govde) {
        return None;
    }
    let kucuk_kalan = kucuk(&govde['I'.len_utf8()..]);
    let i_li = gecerli(&format!("i{kucuk_kalan}"));
    // "Ilgin" hem "İlgin" hem i'si yanlış okunmuş "Ilgın" olabilir.
    let i_siz = gecerli(&format!("ı{kucuk_kalan}"))
        || gecerli(&format!("ı{}", kucuk_kalan.replace('i', "ı")));
    (i_li && !i_siz).then(|| format!("İ{kalan}"))
}

/// Sözcüğün sonunda cümle biter mi (kapanan tırnak ve ayraçlar atlanır).
fn cumle_biter(sozcuk: &str) -> bool {
    sozcuk
        .trim_end_matches(['"', '”', '’', '\'', '»', ')', ']'])
        .ends_with(['.', '!', '?', '…', ':'])
}

/// Belgenin düzelticisi: yinelenen biçimleri tanımak için sözcüklerin geçiş sayılarını tutar.
pub struct Duzeltici {
    gecis: HashMap<String, usize>,
}

impl Duzeltici {
    /// `metinler`: belgenin bütün paragrafları.
    pub fn new<'a>(metinler: impl IntoIterator<Item = &'a str>) -> Self {
        let mut gecis = HashMap::new();
        for metin in metinler {
            for s in metin.split(|c: char| !c.is_alphabetic()) {
                if !s.is_empty() {
                    *gecis.entry(kucuk(s)).or_default() += 1;
                }
            }
        }
        Self { gecis }
    }

    fn gecis(&self, sozcuk: &str) -> usize {
        self.gecis.get(&kucuk(sozcuk)).copied().unwrap_or(0)
    }

    /// Kesmesiz/kesmeli tek parça sözcüğü (ör. "Ismail'in") düzeltir; değişiklik yoksa `None`.
    /// `aday`: birinci adım da uygulanır.
    fn parca_duzelt(&self, parca: &str, aday: bool) -> Option<String> {
        let (govde, ek) = govde_ve_ek(parca);
        if govde.chars().nth(1).is_none()
            || !govde.chars().all(char::is_alphabetic)
            || !ek.chars().all(|c| c.is_alphabetic() || dil::kesme_mi(c))
            // Tamamı büyük harfli sözcükler (kısaltma, başlık) kendi hâlinde bırakılır.
            || govde.chars().all(char::is_uppercase)
        {
            return None;
        }
        // Gövdesi tanınan sözcükte yanlış okunan ek olabilir (Halil'ın): gövde bozulmaz.
        if !aday || gecerli(parca) || (!ek.is_empty() && gecerli(govde)) {
            return bas_i(parca);
        }
        let sozcuk = aday_bul(govde, ek)?;
        // Yinelenen biçim, düzeltilmişi belgede en az onun kadar geçmiyorsa ad ya da ağızdır.
        let n = self.gecis(govde);
        if n > 1 && self.gecis(govde_ve_ek(&sozcuk).0) < n {
            return None;
        }
        Some(bas_i(&sozcuk).unwrap_or(sozcuk))
    }

    /// Sözcüğü (baştaki/sondaki noktalama ve tire ile bölünmüş parçalar ayrı ayrı) düzeltir.
    fn sozcuk_duzelt(&self, sozcuk: &str, cumle_basi: bool) -> Option<(String, usize)> {
        let bas = sozcuk.find(|c: char| c.is_alphanumeric())?;
        let son = sozcuk
            .char_indices()
            .rev()
            .find(|(_, c)| c.is_alphanumeric())
            .map(|(i, c)| i + c.len_utf8())?;
        let govde = &sozcuk[bas..son];
        if govde.chars().any(|c| c.is_numeric()) {
            return None; // sayı ya da sayı karışık
        }
        // Tireli sözcüğün parçası satır sonunda bölünmüş bir hece olabilir (ge-lecek).
        let tireli = govde.contains('-') || sozcuk[son..].starts_with('-');
        let ozel_ad = govde.starts_with(char::is_uppercase) && !cumle_basi && bas == 0;
        let mut sayac = 0;
        let mut yeni = Vec::new();
        for parca in govde.split('-') {
            match self.parca_duzelt(parca, !tireli && !ozel_ad) {
                Some(d) => {
                    yeni.push(d);
                    sayac += 1;
                }
                None => yeni.push(parca.to_owned()),
            }
        }
        let yeni = format!("{}{}{}", &sozcuk[..bas], yeni.join("-"), &sozcuk[son..]);
        (sayac > 0).then_some((yeni, sayac))
    }

    /// Paragraftaki sözcüklerden `duzeltilsin(baş, son)` (bayt aralığı) diyenleri düzeltir;
    /// boşluklar olduğu gibi kalır. Düzeltilmiş metni ve düzeltme sayısını döner.
    pub fn duzelt(
        &self,
        metin: &str,
        duzeltilsin: impl Fn(usize, usize) -> bool,
    ) -> (String, usize) {
        let mut sayac = 0;
        let mut cikti = String::with_capacity(metin.len() + 16);
        let mut yer = 0;
        let mut cumle_basi = true;
        for parca in metin.split_inclusive(char::is_whitespace) {
            let s = parca.trim_end();
            let bas = yer;
            yer += parca.len();
            if s.is_empty() {
                cikti.push_str(parca);
                continue;
            }
            match self.sozcuk_duzelt(s, cumle_basi) {
                Some((d, n)) if duzeltilsin(bas, bas + s.len()) => {
                    cikti.push_str(&d);
                    cikti.push_str(&parca[s.len()..]);
                    sayac += n;
                }
                _ => cikti.push_str(parca),
            }
            // Tek başına tire (konuşma başı) da cümle açar.
            cumle_basi = cumle_biter(s) || matches!(s, "—" | "–" | "-");
        }
        (cikti, sayac)
    }
}

/// Tek parça metni düzeltir (sınamalar ve ölçüm).
#[cfg(test)]
pub(crate) fn duzelt(metin: &str) -> (String, usize) {
    Duzeltici::new([metin]).duzelt(metin, |_, _| true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> String {
        duzelt(s).0
    }

    #[test]
    fn noktasiz_i_ve_buyuk_i() {
        assert_eq!(d("Ismail"), "İsmail");
        assert_eq!(d("Ismail'in"), "İsmail'in");
        assert_eq!(d("kizini"), "kızını");
        assert_eq!(d("zavallilari"), "zavallıları");
        assert_eq!(d("zavalliları"), "zavallıları");
    }

    #[test]
    fn gecerli_sozcuge_dokunulmaz() {
        assert_eq!(d("Divan"), "Divan");
        assert_eq!(d("ABD"), "ABD");
        assert_eq!(d("KIZ"), "KIZ");
        let dogru = "Sadrazam, sakalından çektiği elini dizine dayadı. Doğruldu.";
        assert_eq!(duzelt(dogru), (dogru.to_owned(), 0));
    }

    #[test]
    fn duzeltme_isareti() {
        assert_eq!(d("sükün"), "sükûn");
        assert_eq!(d("sükünunu"), "sükûnunu");
        // Tanınan sözcüğe işaret eklenmez; var olan işaret silinmez.
        for s in ["sükun", "hala", "şanına", "Dîvan", "şânına", "mükâbele"] {
            assert_eq!(d(s), s);
        }
    }

    /// Günümüz yazımlı metinde "hâlâ" geçiyor diye başka sözcüklere işaret eklenmez.
    #[test]
    fn gunumuz_yazimina_sapka_eklenmez() {
        let s = "Hâlâ ilaç bekliyor, hâlâ klasik pilav yiyordu. Silah, ilan, reklam ve evlat \
                 felsefi sözlerdi; siyasi değildi.";
        assert_eq!(duzelt(s), (s.to_owned(), 0));
    }

    #[test]
    fn dogru_govde_bozulmaz() {
        for s in [
            "Halil'ın",
            "Kadir'ın",
            "Ali'nın",
            "Salih'ın",
            "Cemil'ın",
            "Sami'nın",
            "Selim'ın",
        ] {
            assert_eq!(d(s), s);
        }
    }

    /// Özel ad, ağız ve yabancı adlar başka sözcüğe çevrilmez.
    #[test]
    fn taninmayan_dogru_sozcukler() {
        for s in [
            "Jon",
            "Gore",
            "Aramis",
            "Hasine",
            "Salis",
            "Eslem",
            "Sart",
            "gız",
            "gızım",
            "guzu",
            "goyun",
            "gork",
            "ulen",
            "nası",
            "gırıl",
            "sahileştirme",
        ] {
            assert_eq!(d(s), s);
        }
        // Cümle içinde büyük harfli ya da belgede yinelenen.
        let s = "Sonra Berati ile Şazi, Paki'yi görüp İrfani dedi.";
        assert_eq!(d(s), s);
        let s = "Berati geldi. Berati gitti. Şu gari ne der, bu gari ne der?";
        assert_eq!(d(s), s);
        // Düzeltilmişi de geçen yinelenen okuma hatası düzeltilir.
        let (s, n) = duzelt("kizini kızını kizini kızını");
        assert_eq!((s.as_str(), n), ("kızını kızını kızını kızını", 2));
    }

    #[test]
    fn yabanci_adin_i_si() {
        for s in [
            "Ian",
            "Isaac'ın",
            "Irene",
            "Ivan",
            "Illinois",
            "Instagram'da",
            "Ilgin",
        ] {
            assert_eq!(d(s), s);
        }
    }

    /// Sayfa ya da satır sonunda bölünmüş sözcüğün parçaları düzeltilmez.
    #[test]
    fn hece_parcalari_duzeltilmez() {
        for s in [
            "ge-lecek", "an-cak", "olma-sa", "sa-kin", "kur-du", "yakin-",
        ] {
            assert_eq!(d(s), s);
        }
    }

    #[test]
    fn yalniz_istenen_araliklar_duzeltilir() {
        let metin = "kizini ve kizini";
        let duzeltici = Duzeltici {
            gecis: HashMap::new(),
        };
        let (s, n) = duzeltici.duzelt(metin, |bas, _| bas > 0);
        assert_eq!((s.as_str(), n), ("kizini ve kızını", 1));
    }

    #[test]
    fn isaret_eklenmez() {
        // Tesseract işaret düşürür, eklemez: ş/ğ/ç/ö/ü işaretsizleştirilmez.
        assert_eq!(d("mükâbele"), "mükâbele");
        assert_eq!(d("Zülkadriye"), "Zülkadriye");
    }

    #[test]
    fn bas_harf_i() {
        assert_eq!(d("Iki"), "İki");
        assert_eq!(d("Istanbul'da"), "İstanbul'da");
        assert_eq!(d("Işık"), "Işık");
        assert_eq!(d("Ilık"), "Ilık");
        assert_eq!(d("Kizini"), "Kızını");
    }

    #[test]
    fn noktalama_ve_bosluk_korunur() {
        let (s, n) = duzelt("— Ismail'in kizini,\n  gördün mü? (zavallilari)");
        assert_eq!(s, "— İsmail'in kızını,\n  gördün mü? (zavallıları)");
        assert_eq!(n, 3);
    }

    #[test]
    fn sayi_ve_karisik_sozcuge_dokunulmaz() {
        assert_eq!(d("1990'larda"), "1990'larda");
        assert_eq!(d("A4"), "A4");
        assert_eq!(d("x2y"), "x2y");
        assert_eq!(d(""), "");
        assert_eq!(d("  "), "  ");
        assert_eq!(d("..."), "...");
    }

    #[test]
    fn tireli_parcalar_ayri_duzeltilir() {
        assert_eq!(d("Ismail-i"), "İsmail-i");
    }
}
