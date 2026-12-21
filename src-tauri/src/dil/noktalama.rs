//! Kurala dayalı noktalama denetimi: model ve ağ gerekmez.
//!
//! Dayanak: TDK Yazım Kuralları, "Noktalama İşaretleri (Açıklamalar)". Kurallar
//! üç kümedir:
//!
//! 1. **İşaret biçimi:** `..`, `....`, `,,`, `;.`, işaretten önce boşluk,
//!    işaretten sonra eksik boşluk. `?..` ve `!..` doğrudur (TDK).
//! 2. **Yanlış yerde noktalı virgül** ve soru ekiyle biten cümledeki nokta.
//! 3. **Virgül konmayan yerler** (`virgul`): ve/veya/yahut yanında, da/de, şart
//!    eki ve zarf-fiilden sonra. Yazarların çoğu buna uymadığı için isteğe bağlıdır.
//!
//! TDK noktalı virgülü yalnızca virgüllü ögelerin arasında sayar; oysa yazarlar
//! virgülsüz bağımsız cümleleri de onunla bağlar ("hiddetlendi; intikam için…").
//! Bu yüzden noktalı virgülden önce yüklem olabilecek bir kelime varsa
//! dokunulmaz; yalnızca yanlışlığı biçimden belli olan yerler işaretlenir.

use crate::dilbilgisi::DilBilgisiBulgusu;

use super::uslup::Konumlar;
use super::{cok_uzun, kucuk, motor};

/// (bas, son, öneri, neden); konumlar bayttır.
type Ham = (usize, usize, String, &'static str);

const UC_NOKTA: &str =
    "Türkçede yan yana iki ya da üçten çok nokta kullanılmaz; üç nokta (ya da tek nokta) konur.";
const KISALTMA_NOKTASI: &str = "Kısaltmanın noktası cümleyi de bitirir; ikinci nokta konmaz.";
const FAZLA_NOKTA: &str = "Soru ve ünlem işaretinden sonra tek nokta konmaz.";
const YIGILMA: &str = "Bu iki işaret yan yana gelmez; biri yeterlidir.";
const ONCE_BOSLUK: &str = "Noktalama işareti kelimeye bitişik yazılır.";
const SONRA_BOSLUK: &str = "Noktalama işaretinden sonra boşluk bırakılır.";
const SORU: &str = "Soru ekiyle biten cümlenin sonuna soru işareti konur.";
const NV_ALINTI: &str = "Alıntıdan önce noktalı virgül değil iki nokta konur.";
const NV_ACIKLAMA: &str = "Ardından konuşma, örnek ya da açıklama geliyor; iki nokta konur.";
const NV_BAGLAC: &str = "Bağlaçtan sonra noktalı virgül konmaz.";
const NV_BAGLAC_ONCE: &str = "“ve, veya, yahut, ya da” bağlaçlarından önce noktalı virgül konmaz.";
const NV_KELIME: &str = "Bu sözden sonra noktalı virgül değil virgül konur.";
const NV_ZARF: &str =
    "Zarf-fiilden ve yan cümleden (-ince, -ip, -ken, -diğinde…) sonra noktalı virgül konmaz.";
const NV_SART: &str = "Şart ekinden (-se/-sa) sonra noktalı virgül konmaz.";
const NV_SIRA: &str =
    "Tek tek sıralanan ögeler virgülle ayrılır; noktalı virgül, virgüllü kümeleri ayırır.";
const NV_OZNE: &str =
    "Burada virgül yeterlidir; noktalı virgül, ardından virgüllü bir sıralama gelirse konabilir.";
const NV_TUMLEC: &str = "Tümleç, yükleminden noktalı virgülle ayrılmaz.";
const NV_SON: &str = "Paragraf noktalı virgülle bitmez.";
const V_BAGLAC: &str = "“ve, veya, yahut, ya da” bağlaçlarından önce ve sonra virgül konmaz.";
const V_DE: &str = "“da/de” bağlacından sonra virgül konmaz.";
const V_SART: &str = "Şart ekinden (-se/-sa) sonra virgül konmaz.";
const V_ZARF: &str = "Zarf-fiilden (-ince, -ip, -erek, -ken…) sonra virgül konmaz.";

/// Sonundaki nokta cümleyi bitirmeyen kısaltmalar (küçük harfle).
const KISALTMALAR: &[&str] = &[
    "vb", "vs", "vd", "dr", "prof", "doç", "yrd", "av", "sn", "bkz", "çev", "haz", "ed", "örn",
    "sf", "nr", "no", "tel", "cad", "sok", "mah", "apt", "alb", "yzb", "gen", "müh", "öğr", "gör",
    "ltd", "şti", "yay", "blm", "böl", "hz", "st", "krş", "age", "agm",
];

/// Ardından hiç işaret gelmeyen bağlaçlar.
const YALIN_BAGLAC: &[&str] = &["ve", "veya", "yahut", "ile", "ki", "çünkü", "eğer"];
/// Öbeğin başında virgülle ayrılan sözler.
const VIRGULLU_SOZ: &[&str] = &[
    "ama",
    "fakat",
    "ancak",
    "lakin",
    "lâkin",
    "oysa",
    "oysaki",
    "hâlbuki",
    "halbuki",
    "nitekim",
    "üstelik",
    "ayrıca",
    "örneğin",
    "mesela",
    "meselâ",
    "yani",
    "kısacası",
    "evet",
    "hayır",
    "peki",
    "pekâlâ",
    "tamam",
    "olur",
    "haydi",
    "elbette",
];
/// Kendinden önceki sözle tümleç kuran edatlar; öbeğin neresinde olsa sayılır.
const EDAT: &[&str] = &["rağmen", "karşın", "dolayı", "diye", "itibaren"];

/// Boşlukla ayrılmış parça; `cb..cs` harf ve rakamla sınırlanan çekirdeğidir.
#[derive(Debug, Clone, Copy)]
struct Parca<'a> {
    metin: &'a str,
    bas: usize,
    son: usize,
    cb: usize,
    cs: usize,
}

impl<'a> Parca<'a> {
    fn cekirdek(&self) -> &'a str {
        &self.metin[self.cb..self.cs]
    }
    fn on(&self) -> &'a str {
        &self.metin[self.bas..self.cb]
    }
    fn kuyruk(&self) -> &'a str {
        &self.metin[self.cs..self.son]
    }
    fn tam(&self) -> &'a str {
        &self.metin[self.bas..self.son]
    }
    /// Kuyruktaki işaret, kapanan tırnak ve ayraçlar atılmış olarak.
    fn isaret(&self) -> String {
        self.kuyruk().chars().filter(|c| !kapanis(*c)).collect()
    }
    fn kucuk(&self) -> String {
        kucuk(self.cekirdek())
    }
    fn bos(&self) -> bool {
        self.cb == self.cs
    }
    fn buyuk_baslar(&self) -> bool {
        self.cekirdek()
            .chars()
            .next()
            .is_some_and(char::is_uppercase)
    }
    /// Adres, dosya yolu, kod: noktalama kuralı aranmaz.
    fn adres(&self) -> bool {
        let t = self.tam();
        t.contains([
            '/', '\\', '@', '=', '_', '#', '&', '<', '>', '{', '}', '|', '~',
        ]) || t.starts_with("www.")
    }
}

fn kapanis(c: char) -> bool {
    matches!(c, '"' | '\'' | '”' | '’' | '»' | ')' | ']')
}

fn acilis(c: char) -> bool {
    matches!(c, '"' | '“' | '„' | '«')
}

fn konusma_cizgisi(s: &str) -> bool {
    s.trim_start().starts_with(['—', '–', '-', '―'])
}

/// `metin[bas..son]` satırının parçaları.
fn parcala(metin: &str, bas: usize, son: usize) -> Vec<Parca<'_>> {
    let mut out = Vec::new();
    let mut yer = bas;
    for p in metin[bas..son].split(char::is_whitespace) {
        let b = yer;
        yer += p.len();
        yer += metin[yer..son].chars().next().map_or(0, char::len_utf8);
        if p.is_empty() {
            continue;
        }
        let harf = |c: char| c.is_alphanumeric();
        // Çekirdeksiz parçada (salt işaret) her şey kuyruktur.
        let (cb, cs) = match (p.find(harf), p.rfind(harf)) {
            (Some(i), Some(j)) => (i, j + p[j..].chars().next().map_or(0, char::len_utf8)),
            _ => (0, 0),
        };
        out.push(Parca {
            metin,
            bas: b,
            son: b + p.len(),
            cb: b + cb,
            cs: b + cs,
        });
    }
    out
}

/// Kelimenin çözümlemeden okunan görevi.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Gorev {
    /// Çekimli yüklem olabilir (düşük olasılıkla da olsa).
    yuklem: bool,
    /// Yalnızca zarf-fiil.
    zarf_fiil: bool,
    /// Şart ekli.
    sart: bool,
    /// Yalnızca belirtme, yönelme ya da tamlayan hâlinde: yüklem olamaz.
    tumlec: bool,
    /// Ayrılma hâlinde olabilir.
    ayrilma: bool,
    ozel_ad: bool,
    /// Özel ad, zamir ya da iyelik/çoğul ekli ad: tek başına özne olabilir.
    ozne: bool,
    /// "gittiğimde", "geleceğinde"
    ortacli_bulunma: bool,
    /// "gittiği", "görmek": ardından "için, zaman" gelince tümleç olur.
    ortac: bool,
}

fn gorev(kelime: &str) -> Gorev {
    if kelime.is_empty() || cok_uzun(kelime) {
        return Gorev::default();
    }
    let hepsi = motor().analyze(kelime);
    let olasi: Vec<&str> = hepsi
        .iter()
        .filter(|p| p.score >= 0.02)
        .map(|p| p.analysis.as_str())
        .collect();
    if olasi.is_empty() {
        // Tanınmayan kelime yüklem olabilir: dokunulmasın.
        return Gorev {
            yuklem: true,
            ..Gorev::default()
        };
    }
    let sartli = |a: &str| a.contains(":Cond") || a.contains(":Desr");
    // Çözümlemenin son türü (ve ardındaki ekler) Verb ise çekimli fiil ya da
    // ek-fiil almış addır.
    let cekimli = |a: &str| {
        let tur = match a.rsplit_once('→') {
            Some((_, son)) => son,
            None => a
                .split_once("] ")
                .and_then(|(_, k)| k.split_once(':'))
                .map_or("", |(_, k)| k),
        };
        tur.starts_with("Verb") && !sartli(a)
    };
    let zarf = |a: &str| a.contains(":Verb") && a.ends_with("→Adv");
    let ortac = |a: &str| a.contains(":PastPart") || a.contains(":FutPart");
    let yuklem = olasi.iter().any(|a| cekimli(a));
    Gorev {
        yuklem,
        zarf_fiil: !yuklem && hepsi[0].score >= 0.5 && zarf(olasi[0]),
        sart: hepsi[0].score >= 0.9 && sartli(olasi[0]),
        tumlec: olasi
            .iter()
            .all(|a| [":Acc", ":Dat", ":Gen"].iter().any(|h| a.ends_with(h))),
        ayrilma: olasi.iter().any(|a| a.ends_with(":Abl")),
        ozel_ad: olasi[0].contains(",Prop]"),
        ozne: [",Prop]", ":Pron+", ":P1", ":P2", ":P3", ":A3pl"]
            .iter()
            .any(|e| olasi[0].contains(e)),
        ortacli_bulunma: ortac(olasi[0]) && olasi[0].ends_with(":Loc"),
        ortac: ortac(olasi[0]) || olasi[0].contains(":Inf1"),
    }
}

/// Sözü aktaran fiil ya da "diye": önündeki virgül alıntınındır (TDK, virgül 6–7).
fn aktarma(kelime: &str) -> bool {
    let w = kucuk(kelime);
    const FIILLER: &[&str] = &[
        "demek",
        "sormak",
        "söylemek",
        "bağırmak",
        "haykırmak",
        "mırıldanmak",
        "fısıldamak",
        "seslenmek",
        "yanıtlamak",
        "eklemek",
        "homurdanmak",
        "kekelemek",
        "inlemek",
        "tekrarlamak",
    ];
    w == "diye"
        || !cok_uzun(&w)
            && motor().analyze(&w).first().is_some_and(|p| {
                FIILLER.iter().any(|f| {
                    p.analysis
                        .strip_prefix('[')
                        .is_some_and(|a| a.starts_with(&format!("{f}:")))
                })
            })
}

fn yalin_baglac(p: &[Parca], i: usize) -> bool {
    let Some(k) = p.get(i) else { return false };
    if !k.on().is_empty() {
        return false;
    }
    match k.kucuk().as_str() {
        "ve" | "veya" | "yahut" => true,
        "ya" => k.kuyruk().is_empty() && p.get(i + 1).is_some_and(|s| s.kucuk() == "da"),
        _ => false,
    }
}

fn kisaltma(kelime: &str) -> bool {
    kelime.chars().count() == 1
        || kelime
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, 'I' | 'V' | 'X' | '.'))
        || KISALTMALAR.contains(&kucuk(kelime).as_str())
}

/// `i`. parçadan sonra yeni cümle başlıyor mu?
fn cumle_biter(p: &[Parca], i: usize) -> bool {
    let Some(sonraki) = p.get(i + 1) else {
        return true;
    };
    let isaret = p[i].isaret();
    if !isaret.ends_with(['.', '!', '?', '…']) || isaret == "." && kisaltma(p[i].cekirdek()) {
        return false;
    }
    sonraki.buyuk_baslar() || sonraki.bos() || sonraki.tam().starts_with(acilis)
}

// ---------------------------------------------------------------------------
// 1. İşaret biçimi
// ---------------------------------------------------------------------------

/// Nokta dizisinin doğrusu; dizi doğruysa `None`.
fn nokta_dizisi(
    p: &Parca,
    dizi: &str,
    once: Option<char>,
    sonra: Option<char>,
    harf_boyu: usize,
    uc_nokta: &str,
) -> Option<(String, &'static str)> {
    let n = dizi.chars().count();
    let sayi = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let bitti = sonra.is_none_or(kapanis);
    if n > 6 {
        // İçindekiler listesindeki nokta sırası.
        return None;
    }
    if matches!(once, Some('?' | '!')) {
        return match dizi {
            "." => bitti.then(|| (String::new(), FAZLA_NOKTA)),
            ".." | "..." | "…" => None,
            _ => Some(("..".into(), UC_NOKTA)),
        };
    }
    match dizi {
        "..." | "…" if bitti && matches!(kucuk(p.cekirdek()).as_str(), "vb" | "vs" | "vd") => {
            Some((".".into(), KISALTMA_NOKTASI))
        }
        "." | "..." | "…" => None,
        ".." if sayi(once) && sayi(sonra) => None,
        ".." if bitti && KISALTMALAR.contains(&kucuk(p.cekirdek()).as_str()) => {
            Some((".".into(), KISALTMA_NOKTASI))
        }
        _ => {
            // "b..tan" gibi gizlenen kelimede boşluk konmaz.
            let bosluk = sonra.is_some_and(char::is_alphabetic) && harf_boyu > 2;
            let ek = if bosluk { " " } else { "" };
            Some((format!("{uc_nokta}{ek}"), UC_NOKTA))
        }
    }
}

/// Parçadaki işaret biçimi yanlışlarını düzeltir; ilk yanlışın nedeniyle döner.
fn bicim_duzelt(p: &Parca, uc_nokta: &str) -> Option<(String, &'static str)> {
    let h: Vec<char> = p.tam().chars().collect();
    let mut out = String::with_capacity(p.tam().len() + 4);
    let mut neden = None;
    let harf_boyu = |i: usize| {
        h[..i]
            .iter()
            .rev()
            .take_while(|c| c.is_alphabetic())
            .count()
    };
    let sonda = |c: Option<&char>| c.is_none_or(|c| kapanis(*c));
    let mut i = 0;
    while i < h.len() {
        let c = h[i];
        let once = i.checked_sub(1).map(|j| h[j]);
        if matches!(c, '.' | '…') {
            let mut j = i;
            while j < h.len() && matches!(h[j], '.' | '…') {
                j += 1;
            }
            let dizi: String = h[i..j].iter().collect();
            let sonra = h.get(j).copied();
            let ters = matches!(sonra, Some('!' | '?')) && sonda(h.get(j + 1));
            if ters && dizi == ".." {
                // "Hayır..!" → "Hayır!.."
                out.extend(sonra);
                out.push_str("..");
                neden.get_or_insert(UC_NOKTA);
                i = j + 1;
                continue;
            }
            let alinti_bitti = matches!(once, Some('"' | '”' | '»'))
                && i >= 2
                && matches!(h[i - 2], '.' | '!' | '?' | '…')
                && j == h.len();
            if dizi == "." && (ters && !kisaltma(p.cekirdek()) || alinti_bitti) {
                // "Olmaz.!" → "Olmaz!", "“Gel.”." → "“Gel.”"
                neden.get_or_insert(YIGILMA);
                i = j;
                continue;
            }
            if let Some((yeni, n)) = nokta_dizisi(p, &dizi, once, sonra, harf_boyu(i), uc_nokta) {
                // "geldi,.." → "geldi…"
                if n == UC_NOKTA && out.ends_with([',', ';']) {
                    out.pop();
                }
                out.push_str(&yeni);
                neden.get_or_insert(n);
            } else {
                out.push_str(&dizi);
                // "geldi.Sonra" → "geldi. Sonra"; "T.C." ve "3.5" değil.
                let ilk_buyuk = sonra.is_some_and(char::is_uppercase);
                let ayri = if dizi == "." {
                    harf_boyu(i) >= 3
                        && h[i - 2..i].iter().all(|c| c.is_lowercase())
                        && ilk_buyuk
                        && match h.get(j + 1) {
                            Some(c) => c.is_lowercase(),
                            // "geldi.O gitti."
                            None => sonra == Some('O'),
                        }
                } else {
                    harf_boyu(i) >= 2 && ilk_buyuk
                };
                if ayri {
                    out.push(' ');
                    neden.get_or_insert(SONRA_BOSLUK);
                }
            }
            i = j;
            continue;
        }
        if matches!(c, ',' | ';' | ':') {
            let mut j = i;
            while j < h.len() && matches!(h[j], ',' | ';' | ':') {
                j += 1;
            }
            let dizi = &h[i..j];
            let sonra = h.get(j).copied();
            // "geldi,…" ve "geldi,..." ("dedi ki:…" olabilir)
            let uclu = !dizi.contains(&':')
                && matches!(sonra, Some('.' | '…'))
                && sonda(h[j..].iter().find(|c| !matches!(c, '.' | '…')))
                && h[j..].iter().filter(|c| matches!(c, '.' | '…')).count() != 2;
            let tekli = matches!(sonra, Some('.' | '!' | '?')) && sonda(h.get(j + 1));
            if once.is_some() && (tekli || uclu) {
                // "geldi,." → "geldi."
                neden.get_or_insert(YIGILMA);
                i = j;
                continue;
            }
            let tek = if dizi.contains(&':') {
                ':'
            } else if dizi.contains(&',') {
                ','
            } else {
                ';'
            };
            // "std::vec" gibi kod parçası
            let kod = dizi.len() > 1 && sonra.is_some_and(char::is_alphanumeric);
            if dizi.len() > 1 && once.is_some() && !kod {
                out.push(tek);
                neden.get_or_insert(YIGILMA);
            } else {
                out.extend(dizi);
            }
            // İki nokta küçük harften önce bitişik olabilir ("a:ile", "12:30").
            let ayri = match tek {
                ':' => sonra.is_some_and(|c| c.is_uppercase() || acilis(c)),
                _ => sonra.is_some_and(|c| c.is_alphabetic() || matches!(c, '“' | '„' | '«')),
            };
            if !kod && ayri && harf_boyu(i) >= 2 {
                out.push(' ');
                neden.get_or_insert(SONRA_BOSLUK);
            }
            i = j;
            continue;
        }
        out.push(c);
        i += 1;
        // "“Gel”dedi" → "“Gel” dedi"; "“Bakkal”ı" gibi ekler bitişiktir.
        if matches!(c, '”' | '»' | '"') && out.chars().count() > 1 {
            let soz: String = h[i..].iter().take_while(|c| c.is_alphabetic()).collect();
            if soz.chars().count() > 2 && aktarma(&soz) {
                out.push(' ');
                neden.get_or_insert(SONRA_BOSLUK);
            }
        }
        if matches!(c, '!' | '?') {
            match h.get(i) {
                // "geldi mi?," → "geldi mi?"
                Some(',' | ';') if sonda(h.get(i + 1)) => {
                    neden.get_or_insert(YIGILMA);
                    i += 1;
                }
                Some(s)
                    if (s.is_alphabetic() || matches!(s, '“' | '„' | '«'))
                        && harf_boyu(i - 1) >= 2 =>
                {
                    out.push(' ');
                    neden.get_or_insert(SONRA_BOSLUK);
                }
                _ => {}
            }
        }
    }
    neden.map(|n| (out, n))
}

/// Parça, önündeki kelimeye bitişmesi gereken bir işaretle mi başlıyor?
fn ayri_isaret(onceki: &Parca, p: &Parca) -> bool {
    let mut h = p.tam().chars();
    let (Some(ilk), ikinci) = (h.next(), h.next()) else {
        return false;
    };
    let Some(once) = onceki.tam().chars().next_back() else {
        return false;
    };
    if onceki.bos() || !(once.is_alphanumeric() || kapanis(once)) {
        return false;
    }
    match ilk {
        // ";)" gülümsemesi değilse
        ',' | ';' => !matches!(ikinci, Some(')' | '(' | '-')),
        // " ..." alıntıda atlanan bölüm olabilir.
        '.' => ikinci.is_none(),
        '!' => true,
        // TDK örneği: "1240 ?-1320"
        '?' => !once.is_ascii_digit(),
        ':' => {
            !once.is_ascii_digit()
                && (ikinci.is_none()
                    || p.cekirdek().chars().filter(|c| c.is_alphabetic()).count() > 1)
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// 2–3. Cümle içi kurallar
// ---------------------------------------------------------------------------

struct Cumle<'a, 'b> {
    p: &'b [Parca<'a>],
    /// Virgülle ve noktalı virgülle biten parçaların sırası.
    virgul: Vec<usize>,
    nokta_virgul: Vec<usize>,
    /// Noktalı virgüllerin hepsi tek kelimelik, yüklemsiz ögeleri mi ayırıyor?
    tekli: std::cell::OnceCell<bool>,
}

enum Eylem {
    /// İşareti bununla değiştir.
    Koy(char),
    /// İşareti kaldır.
    Sil,
    /// İşareti kaldır; bağlam görünsün diye sonraki kelimeyi de aralığa al.
    SilSonrakiyle,
}

type Karar = Option<(Eylem, &'static str)>;

impl<'a, 'b> Cumle<'a, 'b> {
    fn yeni(p: &'b [Parca<'a>]) -> Self {
        let bul = |isaret: &str| {
            p.iter()
                .enumerate()
                .filter(|(_, x)| x.isaret() == isaret)
                .map(|(i, _)| i)
                .collect()
        };
        Self {
            p,
            virgul: bul(","),
            nokta_virgul: bul(";"),
            tekli: std::cell::OnceCell::new(),
        }
    }

    /// `i`. parçadaki noktalı virgülün solundaki öbeğin ilk parçası.
    fn obek_basi(&self, i: usize) -> usize {
        let onceki = self.nokta_virgul.iter().rev().find(|&&n| n < i);
        onceki.map_or(0, |n| n + 1)
    }

    /// Sağındaki öbeğin son parçası.
    fn obek_sonu(&self, i: usize) -> usize {
        let sonraki = self.nokta_virgul.iter().find(|&&n| n > i);
        sonraki.copied().unwrap_or(self.p.len() - 1)
    }

    /// Öbekteki kelimeler (konuşma çizgisi gibi salt işaretler sayılmaz).
    fn kelime(&self, a: usize, b: usize) -> usize {
        self.p[a..=b].iter().filter(|x| !x.bos()).count()
    }

    fn virgul_var(&self, a: usize, b: usize) -> bool {
        self.virgul.iter().any(|v| (a..=b).contains(v))
    }

    fn ya_da(&self, i: usize) -> bool {
        self.p[i].kucuk() == "da" && i > 0 && self.p[i - 1].kucuk() == "ya"
    }

    /// `i`den sonra alıntı açılıyor ve cümlenin sonunda kapanıyor mu?
    fn alinti_gelir(&self, i: usize) -> bool {
        if !self.p[i + 1].tam().starts_with(acilis) {
            return false;
        }
        // "“Bak,” dedi adam; “dinle.”": bölünmüş alıntı sürüyor.
        if self.p[..=i]
            .iter()
            .any(|x| x.kuyruk().contains(['"', '”', '»']))
        {
            return false;
        }
        let kapanan = self.p[i + 1..]
            .iter()
            .position(|x| x.kuyruk().contains(['"', '”', '»']));
        // Kapanmıyorsa alıntı bu cümleyi aşıyor; kapanıyorsa ardında söz kalmamalı.
        kapanan.is_none_or(|k| i + 1 + k + 1 == self.p.len())
    }

    /// Yanlış yerdeki noktalı virgül.
    fn noktali_virgul(&self, i: usize) -> Karar {
        let k = self.p[i];
        if k.bos() || i + 1 >= self.p.len() {
            return None;
        }
        if self.alinti_gelir(i) {
            return Some((Eylem::Koy(':'), NV_ALINTI));
        }
        let w = k.kucuk();
        let (a, b) = (self.obek_basi(i), self.obek_sonu(i));
        let boy = self.kelime(a, i);
        if YALIN_BAGLAC.contains(&w.as_str()) || self.ya_da(i) {
            return Some((Eylem::Sil, NV_BAGLAC));
        }
        // "yemekten sonra", "o günden beri"
        let zaman = matches!(w.as_str(), "sonra" | "önce" | "beri")
            && i > a
            && gorev(self.p[i - 1].cekirdek()).ayrilma;
        let soz =
            boy <= 2 && VIRGULLU_SOZ.contains(&w.as_str()) || EDAT.contains(&w.as_str()) || zaman;
        // "Bu yüzden; gelmedi."
        let ikili = boy == 2
            && matches!(
                self.p[i - 1].kucuk().as_str(),
                "bu" | "şu" | "o" | "bunun" | "onun"
            )
            && matches!(
                w.as_str(),
                "yüzden" | "nedenle" | "sebeple" | "bakımdan" | "durumda" | "arada" | "üzerine"
            );
        let soz = soz || ikili;
        if soz && !self.virgul_var(a, i) {
            return Some((Eylem::Koy(','), NV_KELIME));
        }
        // Sıralama haber veren söz: "şunlardır; elma, armut"
        let haber = |s: &str| s.starts_with("şunlar");
        let sirali = self.virgul_var(i + 1, b) && !gorev(self.p[b].cekirdek()).yuklem;
        if haber(&w) && (sirali || w.ends_with("dır"))
            || matches!(
                w.as_str(),
                "şöyledir" | "şöyleydi" | "aşağıdadır" | "aşağıdakiler" | "aşağıdakilerdir"
            )
            || sirali && self.p[a..=i].iter().any(|x| haber(&x.kucuk()))
        {
            return Some((Eylem::Koy(':'), NV_ACIKLAMA));
        }
        // Virgüllü kümeleri ayıran noktalı virgül doğrudur; buradan sonrası
        // yalnızca öbeğinde virgül olmayanlar için.
        if self.virgul_var(a, i) {
            return None;
        }
        let g = gorev(k.cekirdek());
        // "Eve gittiğimde; …", "Uyuduğu için; …"
        let ortacli = g.ortacli_bulunma
            || matches!(w.as_str(), "için" | "zaman" | "hâlde" | "halde")
                && i > a
                && gorev(self.p[i - 1].cekirdek()).ortac;
        if g.zarf_fiil || ortacli {
            return Some((Eylem::Sil, NV_ZARF));
        }
        if g.sart {
            return Some((Eylem::Sil, NV_SART));
        }
        if !self.virgul.is_empty() {
            return None;
        }
        let tek = self.nokta_virgul.len() == 1;
        if tek && yalin_baglac(self.p, i + 1) {
            return Some((Eylem::SilSonrakiyle, NV_BAGLAC_ONCE));
        }
        if g.yuklem {
            return None;
        }
        if !tek {
            // "elma; armut; kiraz"
            let tekli = *self.tekli.get_or_init(|| {
                let mut bas = 0;
                self.nokta_virgul.iter().all(|&n| {
                    let boy = self.kelime(bas, n);
                    bas = n + 1;
                    boy == 1 && !gorev(self.p[n].cekirdek()).yuklem
                })
            });
            return tekli.then_some((Eylem::Koy(','), NV_SIRA));
        }
        if g.tumlec {
            // "Sen annene; ben babama gideceğim": düşen yüklemin yerini tutar.
            let ortak = self.p[i + 1..=b].iter().any(|x| gorev(x.cekirdek()).tumlec);
            return (boy == 1 || !ortak).then_some((Eylem::Sil, NV_TUMLEC));
        }
        // "Ahmet Bey; kapıyı kapattı"
        let ad = || {
            boy <= 3
                && self.p[a..=i].iter().all(|x| x.bos() || x.buyuk_baslar())
                && self.p[a..=i]
                    .iter()
                    .find(|x| !x.bos())
                    .is_some_and(|x| gorev(x.cekirdek()).ozel_ad)
                && gorev(self.p[b].cekirdek()).yuklem
        };
        let ozne = boy == 1 && g.ozne && gorev(self.p[b].cekirdek()).yuklem;
        (ozne || ad()).then_some((Eylem::Koy(','), NV_OZNE))
    }

    /// TDK'nin virgül koymadığı yerdeki virgül.
    fn fazla_virgul(&self, i: usize) -> Karar {
        let k = self.p[i];
        if k.bos() || i + 1 >= self.p.len() || k.kuyruk() != "," {
            return None;
        }
        let onceki: Vec<usize> = self.virgul.iter().copied().filter(|&v| v < i).collect();
        let sonra = self.virgul.iter().any(|&v| v > i);
        // Sözü aktaran virgül ve ara sözü açan virgül yerindedir.
        if sonra || aktarma(self.p[i + 1].cekirdek()) {
            return None;
        }
        let w = k.kucuk();
        if yalin_baglac(self.p, i + 1) {
            // Tek önceki virgül bir ara sözü açmış olabilir: "Ali, kardeşim, ve ben".
            let sirali = onceki.is_empty() || onceki.len() > 1 && onceki.last() == Some(&(i - 1));
            return sirali.then_some((Eylem::SilSonrakiyle, V_BAGLAC));
        }
        if matches!(w.as_str(), "ve" | "veya" | "yahut") || self.ya_da(i) {
            return Some((Eylem::Sil, V_BAGLAC));
        }
        if matches!(w.as_str(), "da" | "de") {
            let baska = self
                .p
                .iter()
                .enumerate()
                .any(|(j, x)| j != i && matches!(x.kucuk().as_str(), "da" | "de"));
            return (i > 0 && !baska).then_some((Eylem::Sil, V_DE));
        }
        if !onceki.is_empty() {
            return None;
        }
        let g = gorev(k.cekirdek());
        if !(g.zarf_fiil || g.sart) {
            return None;
        }
        // Art arda gelen zarf-fiiller ve şartlar virgülle ayrılır.
        let sirali = self.p[i + 1..].iter().any(|x| {
            let s = gorev(x.cekirdek());
            s.zarf_fiil && g.zarf_fiil || s.sart && g.sart
        });
        (!sirali).then_some((Eylem::Sil, if g.sart { V_SART } else { V_ZARF }))
    }

    fn uygula(&self, j: usize, (eylem, neden): (Eylem, &'static str)) -> Ham {
        let k = self.p[j];
        let govde = |yeni: &str| {
            let kuyruk = k.kuyruk().replacen([',', ';'], yeni, 1);
            format!("{}{kuyruk}", k.cekirdek())
        };
        match eylem {
            Eylem::Koy(c) => (k.cb, k.son, govde(&c.to_string()), neden),
            Eylem::Sil => (k.cb, k.son, govde(""), neden),
            Eylem::SilSonrakiyle => {
                let s = self.p[j + 1];
                (k.cb, s.cs, format!("{} {}", govde(""), s.cekirdek()), neden)
            }
        }
    }
}

/// mı, misin, miydi, muymuş, müdür…
fn soru_eki(kelime: &str) -> bool {
    let w = kucuk(kelime);
    w.starts_with('m')
        && motor()
            .analyze(&w)
            .first()
            .is_some_and(|p| p.analysis.contains(":Ques"))
}

/// Paragrafların sırayla noktalama bulguları. `virgul`, TDK'nin virgül koymadığı
/// yerleri de arar.
pub fn denetle(metinler: &[String], virgul: bool) -> Vec<Vec<DilBilgisiBulgusu>> {
    // Metinde hangi üç nokta kullanılıyorsa o önerilir.
    let say = |dizi: &str| -> usize {
        metinler
            .iter()
            .flat_map(|m| m.split(|c| !matches!(c, '.' | '…')))
            .filter(|s| *s == dizi)
            .count()
    };
    let uc_nokta = if say("...") > say("…") {
        "..."
    } else {
        "…"
    };
    let komsu = |j: Option<usize>| j.and_then(|j| metinler.get(j)).map_or("", String::as_str);
    metinler
        .iter()
        .enumerate()
        .map(|(i, metin)| {
            let mut ham = Vec::new();
            let mut bas = 0;
            for satir in metin.split('\n') {
                let p = parcala(metin, bas, bas + satir.len());
                bas += satir.len() + 1;
                satir_denetle(&p, uc_nokta, virgul, &mut ham);
            }
            ham.extend(paragraf_sonu(
                metin,
                komsu(i.checked_sub(1)),
                komsu(Some(i + 1)),
            ));
            bulgulara(metin, ham)
        })
        .collect()
}

/// `yer`den (UTF-16) sonra virgül konması kurallara aykırı mı? Modelin virgül
/// önerileri bununla elenir.
pub fn virgul_konmaz(metin: &str, yer: usize) -> bool {
    let mut n = 0;
    let bayt = metin
        .char_indices()
        .find(|(_, c)| {
            let burada = n >= yer;
            n += c.len_utf16();
            burada
        })
        .map_or(metin.len(), |(i, _)| i);
    let bas = metin[..bayt].rfind('\n').map_or(0, |i| i + 1);
    let son = metin[bayt..].find('\n').map_or(metin.len(), |i| bayt + i);
    let p = parcala(metin, bas, son);
    let Some(i) = p.iter().position(|x| !x.bos() && x.cs == bayt) else {
        return false;
    };
    let w = p[i].kucuk();
    if yalin_baglac(&p, i + 1)
        || matches!(w.as_str(), "ve" | "veya" | "yahut")
        || w == "da" && i > 0 && p[i - 1].kucuk() == "ya"
    {
        return true;
    }
    // Ötekilerde (da/de, şart, zarf-fiil) cümlenin geri kalanı da önemlidir.
    let ilk = (0..i)
        .rev()
        .find(|&j| cumle_biter(&p, j))
        .map_or(0, |j| j + 1);
    let bit = (i..p.len())
        .find(|&j| cumle_biter(&p, j))
        .unwrap_or(p.len() - 1);
    let cumle = format!("{},{}", &metin[p[ilk].bas..bayt], &metin[bayt..p[bit].son]);
    let q = parcala(&cumle, 0, cumle.len());
    Cumle::yeni(&q).fazla_virgul(i - ilk).is_some()
}

/// Sıralar, çakışanlardan ilkini bırakır (öteki, düzeltmeden sonraki denetimde
/// çıkar) ve konumları çevirir.
fn bulgulara(metin: &str, mut ham: Vec<Ham>) -> Vec<DilBilgisiBulgusu> {
    if ham.is_empty() {
        return Vec::new();
    }
    ham.sort_by_key(|b| (b.0, b.1));
    let konum = Konumlar::yeni(metin);
    let mut son = 0;
    ham.into_iter()
        .filter_map(|(b, s, oneri, aciklama)| {
            if b < son {
                return None;
            }
            son = s;
            let a = konum.aralik(b, s);
            Some(DilBilgisiBulgusu {
                bas: a.bas,
                son: a.son,
                asil: metin[b..s].to_owned(),
                oneri,
                aciklama,
            })
        })
        .collect()
}

/// Kelimeden sonra aralıklı yazılmış noktaların son parçası (". . .", ".. .").
fn aralikli_nokta(p: &[Parca], i: usize) -> Option<usize> {
    if p[i].bos() {
        return None;
    }
    let ek = p[i + 1..]
        .iter()
        .take_while(|x| x.tam().chars().all(|c| c == '.'))
        .count();
    let bitisik = p[i].kuyruk().ends_with('.') && !kisaltma(p[i].cekirdek());
    (ek >= 2 || ek == 1 && bitisik).then_some(i + ek)
}

fn satir_denetle(p: &[Parca], uc_nokta: &str, virgul: bool, ham: &mut Vec<Ham>) {
    // Biçimi düzeltilen (ya da adres olan) parçada cümle kuralı aranmaz.
    let mut kapali: Vec<bool> = p.iter().map(Parca::adres).collect();
    for i in 0..p.len() {
        if kapali[i] {
            continue;
        }
        if let Some(son) = aralikli_nokta(p, i) {
            // "Bekledim . . ." → "Bekledim…"
            let k = p[i];
            let oneri = format!("{}{uc_nokta}", k.metin[k.cb..k.son].trim_end_matches('.'));
            ham.push((k.cb, p[son].son, oneri, UC_NOKTA));
            kapali[i..=son].fill(true);
            continue;
        }
        let duzeltme = bicim_duzelt(&p[i], uc_nokta);
        if i > 0 && !kapali[i - 1] && ayri_isaret(&p[i - 1], &p[i]) {
            let once = p[i - 1];
            let yeni = duzeltme.map_or_else(|| p[i].tam().to_owned(), |d| d.0);
            // "geldi ,ve" → "geldi, ve"
            let yeni = match yeni
                .find(|c| !matches!(c, ',' | ';' | ':' | '.' | '!' | '?' | '…') && !kapanis(c))
            {
                Some(k) => format!("{} {}", yeni[..k].trim_end(), yeni[k..].trim_start()),
                None => yeni,
            };
            let oneri = format!("{}{yeni}", &once.metin[once.cb..once.son]);
            ham.push((once.cb, p[i].son, oneri, ONCE_BOSLUK));
            kapali[i - 1] = true;
            kapali[i] = true;
        } else if let Some((oneri, neden)) = duzeltme {
            ham.push((p[i].bas, p[i].son, oneri, neden));
            kapali[i] = true;
        }
    }
    let mut ilk = 0;
    for i in 0..p.len() {
        if !cumle_biter(p, i) {
            continue;
        }
        let c = Cumle::yeni(&p[ilk..=i]);
        let acik = |j: &&usize| !kapali[ilk + **j];
        for &j in c.nokta_virgul.iter().filter(acik) {
            ham.extend(c.noktali_virgul(j).map(|x| c.uygula(j, x)));
        }
        if virgul {
            for &j in c.virgul.iter().filter(acik) {
                ham.extend(c.fazla_virgul(j).map(|x| c.uygula(j, x)));
            }
        }
        let k = p[i];
        // "do, re, mi." nota sıralamasıdır.
        if i > ilk
            && !kapali[i]
            && k.isaret() == "."
            && p[i - 1].isaret() != ","
            && soru_eki(k.cekirdek())
        {
            let oneri = format!("{}{}", k.cekirdek(), k.kuyruk().replacen('.', "?", 1));
            ham.push((k.cb, k.son, oneri, SORU));
        }
        ilk = i + 1;
    }
}

/// Noktalı virgülle biten paragraf. Maddeli liste ve dize gibi komşusu da
/// virgül ya da noktalı virgülle bitenlere dokunulmaz.
fn paragraf_sonu(metin: &str, onceki: &str, sonraki: &str) -> Option<Ham> {
    let kirpik = metin.trim_end();
    let bas = kirpik.rfind('\n').map_or(0, |i| i + 1);
    let p = parcala(metin, bas, kirpik.len());
    let k = *p.last()?;
    if k.bos() || k.kuyruk() != ";" || k.adres() {
        return None;
    }
    let w = k.kucuk();
    let haber = ["şunlar", "şöyle", "aşağıda"]
        .iter()
        .any(|s| w.starts_with(s));
    let demek = motor().analyze(k.cekirdek()).first().is_some_and(|a| {
        ["[demek:", "[sormak:", "[bağırmak:", "[söylemek:"]
            .iter()
            .any(|f| a.analysis.starts_with(f))
    });
    let konusma = konusma_cizgisi(sonraki) && !konusma_cizgisi(metin);
    let sirali = |s: &str| s.trim_end().ends_with([',', ';']);
    let dize = sirali(onceki) || sirali(sonraki);
    let (isaret, neden) = if konusma || (haber || demek) && !dize {
        (':', NV_ACIKLAMA)
    } else {
        let madde = !p[0].buyuk_baslar();
        if dize || madde || p.len() < 3 || !gorev(&w).yuklem {
            return None;
        }
        ('.', NV_SON)
    };
    Some((k.cb, k.son, format!("{}{isaret}", k.cekirdek()), neden))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Düzeltmeleri uygulanmış metin.
    fn duzelt(metin: &str, virgul: bool) -> String {
        let mut u: Vec<u16> = metin.encode_utf16().collect();
        let bulgular = denetle(&[metin.to_owned()], virgul).remove(0);
        for b in bulgular.iter().rev() {
            assert_eq!(String::from_utf16(&u[b.bas..b.son]).unwrap(), b.asil);
            u.splice(b.bas..b.son, b.oneri.encode_utf16());
        }
        String::from_utf16(&u).unwrap()
    }

    fn hepsi(ciftler: &[(&str, &str)], virgul: bool) {
        for (yanlis, dogru) in ciftler {
            assert_eq!(duzelt(yanlis, virgul), *dogru);
            assert_eq!(duzelt(dogru, virgul), *dogru, "ikinci geçişte değişti");
        }
    }

    #[test]
    fn isaret_bicimi() {
        hepsi(
            &[
                ("Eve geldi.. Kapıyı açtı.", "Eve geldi… Kapıyı açtı."),
                ("Eve geldi..sonra çıktı.", "Eve geldi… sonra çıktı."),
                ("Bilmiyorum.... Belki.", "Bilmiyorum… Belki."),
                ("Nasıl... Peki.. Olur.", "Nasıl... Peki... Olur."),
                ("Eve geldi .. Sustu.", "Eve geldi … Sustu."),
                ("Kalem, defter vb.. Bitti.", "Kalem, defter vb. Bitti."),
                ("Nasıl oldu?. Bitti.", "Nasıl oldu? Bitti."),
                ("Yapma!.... Dur.", "Yapma!.. Dur."),
                ("“Geldi..” dedi.", "“Geldi…” dedi."),
                ("Burnu b..tan çıkmaz.", "Burnu b…tan çıkmaz."),
                ("Eve geldi , oturdu .", "Eve geldi, oturdu."),
                ("Eve geldi ,oturdu.", "Eve geldi, oturdu."),
                ("Bugün geldi mi ?", "Bugün geldi mi?"),
                ("Elma,armut,kiraz aldı.", "Elma, armut, kiraz aldı."),
                ("Eve geldi.Sonra çıktı.", "Eve geldi. Sonra çıktı."),
                ("Not:Bunu unutma.", "Not: Bunu unutma."),
                ("Geldi,, oturdu;.", "Geldi, oturdu."),
                ("Geldi mi?, bilmem.", "Geldi mi? bilmem."),
                ("Bugün gelecek misin.", "Bugün gelecek misin?"),
                ("Hayır..! Olmaz..? Bitti.", "Hayır!.. Olmaz?.. Bitti."),
                ("Bekledim . . . Gelmedi.", "Bekledim… Gelmedi."),
                ("Geldi.. . Sonra gitti.", "Geldi… Sonra gitti."),
                ("Hımm…Evet, öyle.", "Hımm… Evet, öyle."),
                ("Oraya geldi.O gitti.", "Oraya geldi. O gitti."),
                ("Eve geldi,… Bitti.", "Eve geldi… Bitti."),
                ("Olmaz.! “Gel.”. Bitti.", "Olmaz! “Gel.” Bitti."),
                ("Eve geldi ,“Gel” dedi.", "Eve geldi, “Gel” dedi."),
                ("Şöyle dedi:“Gel.”", "Şöyle dedi: “Gel.”"),
                ("“Gel buraya.”dedi annesi.", "“Gel buraya.” dedi annesi."),
                ("“Onu gördün mü.” Sustu.", "“Onu gördün mü?” Sustu."),
            ],
            false,
        );
    }

    #[test]
    fn yanlis_noktali_virgul() {
        hepsi(
            &[
                ("Elma; armut; kiraz aldı.", "Elma, armut, kiraz aldı."),
                ("Yazarımız; burada yazdı.", "Yazarımız, burada yazdı."),
                ("Ahmet Bey; kapıyı kapattı.", "Ahmet Bey, kapıyı kapattı."),
                ("Kitabını; masaya koydu.", "Kitabını masaya koydu."),
                ("Bu yüzden; gelmedi.", "Bu yüzden, gelmedi."),
                (
                    "Eve gittiğimde; annem uyuyordu.",
                    "Eve gittiğimde annem uyuyordu.",
                ),
                ("Uyuduğu için; duymadı.", "Uyuduğu için duymadı."),
                (
                    "Onu görmek için; yola çıktı.",
                    "Onu görmek için yola çıktı.",
                ),
                ("Erkenden okula; gitti.", "Erkenden okula gitti."),
                (
                    "Eve gelince; üstünü değişti.",
                    "Eve gelince üstünü değişti.",
                ),
                ("Hava güzel olursa; gideriz.", "Hava güzel olursa gideriz."),
                ("Ama; kimse gelmedi.", "Ama, kimse gelmedi."),
                ("Yemekten sonra; çıktık.", "Yemekten sonra, çıktık."),
                ("Yağmura rağmen; çıktık.", "Yağmura rağmen, çıktık."),
                ("Kapıyı açtı ve; girdi.", "Kapıyı açtı ve girdi."),
                ("Kapıyı açtı; ve girdi.", "Kapıyı açtı ve girdi."),
                ("Seslendi; “Eve gel!”", "Seslendi: “Eve gel!”"),
                (
                    "Aldıkları şunlardır; elma, armut.",
                    "Aldıkları şunlardır: elma, armut.",
                ),
                (
                    "Pazardan şunları aldı; elma, armut.",
                    "Pazardan şunları aldı: elma, armut.",
                ),
                ("Dönüp şöyle dedi;", "Dönüp şöyle dedi:"),
                ("Uzun yolu sessizce yürüdü;", "Uzun yolu sessizce yürüdü."),
            ],
            false,
        );
    }

    #[test]
    fn dogru_kullanima_dokunulmaz() {
        for metin in [
            // TDK örnekleri
            "Koca Ali... Koca Ali, be!..",
            "Nasıl da akşam oldu?.. Nasıl da yavrucaklar sustu?.. Bitti.",
            "Erkek çocuklara Doğan, Tuğrul, Aslan, Orhan; kız çocuklara ise İnci, Çiçek, Gönül adları verilir.",
            "Türkiye, İngiltere, Azerbaycan; Ankara, Londra, Bakü.",
            "Sevinçten, heyecandan içim içime sığmıyor; bağırmak, kahkahalar atmak, ağlamak istiyorum.",
            "At ölür, meydan kalır; yiğit ölür, şan kalır.",
            "Yeni usul şiirimiz; zevksiz, köksüz, acemice görünüyordu.",
            "Yunus Emre (1240 ?-1320), (Doğum yeri: ?) vb.",
            "Kılavuzu karga olanın burnu b…tan çıkmaz.",
            "Tren 09.15'te kalktı. 1.000 kişi vardı. T.C. kimliği istendi.",
            "http://tdk.gov.tr/a;b adresine bakın.",
            "— !..",
            // Yazarların bağımsız cümleleri bağlaması
            "İsmail, bu red hakaretinden hiddetlendi; intikam için toprağımızdan geçti.",
            "Bu azat etmek değil; sokağa atmaktı.",
            "Hava güzel; dışarı çıkalım.",
            "Hava soğuk; yol uzun; gece karanlık.",
            "Ali evde; Ayşe okulda.",
            "Geldim; gördüm; yendim.",
            "Param yok; gelemem.",
            "Çok yoruldum; ama bitirdim.",
            "Adım Ali; seninki ne?",
            "Bugün bayram; herkes sokakta.",
            "Sen annene; ben babama gideceğim.",
            "Kapıyı açtı; “Kör” lakaplı adam oradaydı.",
            "Kapı çaldı; “Gel!” dedi içerideki.",
            "“Bak,” dedi adam; “sana bir şey söyleyeceğim.”",
            "Yazık; çok gençti.",
            "Yok; olmayacak bu iş.",
            "Sessizlik; sonra bir çığlık.",
            "Aşağıda bekliyordu; elinde şemsiye, sırtında palto.",
            "Notalar do, re, mi.",
            "“Sinekli Bakkal”ı okudum.",
            "Akşam oldu mu sürüler döner.",
            "Dr. Ahmet Bey, Prof. Dr. Ayşe Hanım'ı aradı.",
            "Gülümsedi :) ve gitti ;)",
            "Birinci Bölüm........... 12",
            "std::vec, 1..5 ve R&D;x",
            "",
            " ; ",
        ] {
            assert_eq!(duzelt(metin, false), metin);
        }
    }

    #[test]
    fn virgul_konmayan_yerler() {
        let ciftler = [
            ("Kapıyı açtı, ve girdi.", "Kapıyı açtı ve girdi."),
            ("Elma, armut, ve kiraz aldı.", "Elma, armut, ve kiraz aldı."),
            (
                "Elma, armut, kiraz, ve üzüm.",
                "Elma, armut, kiraz ve üzüm.",
            ),
            ("Ben de, seninle gelirim.", "Ben de seninle gelirim."),
            ("Eve gelince, uyudu.", "Eve gelince uyudu."),
            ("Hava açarsa, gideriz.", "Hava açarsa gideriz."),
            ("— Ben de, dedi Selim.", "— Ben de, dedi Selim."),
            ("— Eve gelince, dedi annesi.", "— Eve gelince, dedi annesi."),
            (
                "Eve varınca, her zamanki gibi, radyoyu açtı.",
                "Eve varınca, her zamanki gibi, radyoyu açtı.",
            ),
            (
                "Köyde kim çaresiz kalırsa, kimin işi bozulursa İstanbul yolunu tutar.",
                "Köyde kim çaresiz kalırsa, kimin işi bozulursa İstanbul yolunu tutar.",
            ),
        ];
        hepsi(&ciftler, true);
        // Anahtar kapalıyken aranmaz.
        for (yanlis, _) in ciftler {
            assert_eq!(duzelt(yanlis, false), yanlis);
        }
    }

    #[test]
    fn modelin_virgulu_elenir() {
        assert!(virgul_konmaz("Kapıyı açtı ve girdi.", 11));
        assert!(virgul_konmaz("Eve gelince uyudu.", 11));
        assert!(virgul_konmaz("Elma, armut ve kiraz aldı.", 11));
        assert!(virgul_konmaz(
            "İlk satır.\nKapıyı açtı ve girdi, oturdu.",
            25
        ));
        assert!(!virgul_konmaz("Annem babam geldi.", 5));
        assert!(!virgul_konmaz("Kısa", 99));
    }

    #[test]
    fn komsu_paragraflar() {
        let bul = |p: [&str; 2]| {
            let p: Vec<String> = p.iter().map(|s| s.to_string()).collect();
            denetle(&p, false)[0].first().map(|b| b.oneri.clone())
        };
        // Ardından konuşma geliyorsa iki nokta; dizede ve listede dokunulmaz.
        assert_eq!(
            bul(["Yavaşça ona yaklaştı;", "— Kimsin?"]).as_deref(),
            Some("yaklaştı:")
        );
        assert_eq!(bul(["Bir gün eve döndü;", "Kapıyı açtı;"]), None);
        assert_eq!(bul(["Gitme dedim;", "Bir akşamüstü,"]), None);
        assert_eq!(bul(["a) dilekçe verilir;", "b) beklenir."]), None);
    }
}
