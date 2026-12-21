//! Editör gözüyle okuma: bir editörün metne aşama aşama baktığı soruların
//! kural ve ölçümle yanıtlanabilen bölümü. Dil modeli gerekmez.
//!
//! 1. Noktalama ve dil bilgisi `noktalama.rs` ile küçük modellerdedir.
//! 2. Editoryal değerlendirme: devrik cümleler, kip geçişleri, yarım kalan yerler.
//! 3. Hikâye tutarlılığı: kişilerin göz/saç rengi, yaşı gibi özellikleri ve
//!    zaman ifadeleri. Olayların mantığı buradan anlaşılmaz.
//! 4. Seviye uygunluğu: hedef okura göre uzun cümleler ve yabancı kalabilecek
//!    kelimeler.
//! 5. Üslup birliği: ölçüleri ötekilerden sapan bölümler.
//!
//! Bulgular hata değil, "burada dur ve bak" işaretidir; bu yüzden her kural
//! kuşkuda kaldığında susar. Konumlar bölüm metninde UTF-16 birimiyledir.

use std::collections::{BTreeMap, HashMap, HashSet};

use katip_sozluk::{metin, Hata, Sozluk};
use serde::{Deserialize, Serialize};

use super::istatistik::{etkisiz_mi, kavram, kok_sikligi};
use super::uslup::{baslik_gibi, incele, yuvarla, Aralik, Belge, BolumOlcumu, Cumle, Konumlar};
use super::{cok_uzun, kesme_mi, kucuk, motor};

/// Bölüm başına her türden gösterilecek en çok örnek.
const EN_COK_ORNEK: usize = 60;
const EN_COK_KELIME: usize = 80;
const EN_UZUN_ALINTI: usize = 140;
/// Baskın kip ve anlatıcı bundan az çekimli fiille belirlenmez.
const EN_AZ_YUKLEM: usize = 6;
/// Üslup karşılaştırmasına girecek en kısa bölüm.
const EN_AZ_BOLUM_KELIME: usize = 200;

#[derive(Debug, Clone, Deserialize)]
pub struct BolumGirdisi {
    pub baslik: String,
    pub metin: String,
}

/// Hedef okur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Okur {
    /// 6–8 yaş
    IlkOkuma,
    /// 9–11 yaş
    Cocuk,
    /// 12–14 yaş
    Genc,
    Yetiskin,
}

struct Olcut {
    /// Bundan uzun cümle okuru yorar.
    cumle: usize,
    /// Kökü alt yazı derleminde bundan az geçen kelime yabancı kalabilir.
    siklik: u64,
}

impl Okur {
    /// Yaşa göre kademeli, deneyle seçilmiş sınırlar; resmî bir ölçüt değildir.
    fn olcut(self) -> Olcut {
        let (cumle, siklik) = match self {
            Okur::IlkOkuma => (12, 1500),
            Okur::Cocuk => (18, 700),
            Okur::Genc => (25, 300),
            Okur::Yetiskin => (40, 60),
        };
        Olcut { cumle, siklik }
    }
}

/// Metinde gösterilecek bir yer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Yer {
    pub aralik: Aralik,
    pub metin: String,
}

/// Açıklamalı yer: `neden` arayüzde olduğu gibi gösterilir.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Isaret {
    pub aralik: Aralik,
    pub metin: String,
    pub neden: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BolumRaporu {
    pub baslik: String,
    pub olcum: BolumOlcumu,
    /// Anlatı (konuşma dışı) cümlelerinin sayısı.
    pub anlati_cumlesi: usize,
    /// Kelimelerin yüzde kaçı konuşmada.
    pub diyalog: f64,
    /// Anlatı cümlelerinin yüzde kaçı devrik; az cümlede yok.
    pub devrik_orani: Option<f64>,
    /// Devrik cümlelerin gerçek sayısı (`devrik` listesi kırpılmış olabilir).
    pub devrik_sayisi: usize,
    pub devrik: Vec<Yer>,
    /// Anlatının baskın zamanı ("geçmiş (-di)"); belirsizse yok.
    pub zaman: Option<&'static str>,
    /// Baskın zamanın çekimli yüklemler içindeki yüzdesi.
    pub zaman_orani: Option<f64>,
    /// "birinci" | "üçüncü"
    pub anlatici: Option<&'static str>,
    pub kip: Vec<Isaret>,
    pub yarim: Vec<Isaret>,
    pub zaman_ifadeleri: Vec<Yer>,
    /// Uzun cümlelerin gerçek sayısı (liste kırpılmış olabilir).
    pub uzun_cumle_sayisi: usize,
    /// Hedef okur için uzun cümleler.
    pub uzun_cumleler: Vec<Yer>,
}

/// Hedef okura yabancı kalabilecek kelime.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YabanciKelime {
    pub kelime: String,
    /// "eskimiş" | "argo" | "halk ağzı" | "alan terimi" | "az kullanılan"
    pub neden: &'static str,
    pub tanim: Option<String>,
    /// Daha sık kullanılan eş anlamlılar.
    pub yerine: Vec<String>,
    /// Bölüm sırası ve bölümdeki yeri.
    pub gecisler: Vec<(usize, Aralik)>,
}

/// Bir ölçüsü öteki bölümlerden belirgin sapan bölüm.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sapma {
    pub bolum: usize,
    pub olcu: &'static str,
    pub deger: String,
    /// Öteki bölümlerdeki olağan değer.
    pub olagan: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OzellikGecisi {
    pub bolum: usize,
    pub deger: String,
    pub aralik: Aralik,
    pub metin: String,
}

/// Bir kişinin metinde söylenen özelliği.
#[derive(Debug, Clone, Serialize)]
pub struct Ozellik {
    pub kisi: String,
    /// "göz rengi" | "saç rengi" | "yaş" | "boy"
    pub ozellik: &'static str,
    /// Birbirini tutmayan değerler var.
    pub celiski: bool,
    pub gecisler: Vec<OzellikGecisi>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EditorRaporu {
    pub bolumler: Vec<BolumRaporu>,
    pub ozellikler: Vec<Ozellik>,
    pub kelimeler: Vec<YabanciKelime>,
    /// Üçten az uygun bölümde yalnızca zaman ve anlatıcı karşılaştırılır.
    pub sapmalar: Vec<Sapma>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kip {
    Gecmis,
    Mis,
    Simdi,
    Genis,
    Gelecek,
}

impl Kip {
    fn ad(self) -> &'static str {
        match self {
            Kip::Gecmis => "geçmiş (-di)",
            Kip::Mis => "öğrenilen geçmiş (-miş)",
            Kip::Simdi => "şimdiki (-iyor)",
            Kip::Genis => "geniş (-ir)",
            Kip::Gelecek => "gelecek (-ecek)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Yuklem {
    kip: Option<Kip>,
    birinci: bool,
    /// Bütün olası çözümleri çekimli (ad ya da ortaç olamaz).
    kesin: bool,
    /// Söz aktaran fiil (dedi, sordu).
    aktarma: bool,
    /// Yalın -di (geldi); -iyordu, -mişti değil.
    yalin_gecmis: bool,
}

/// Çözümlemenin etiketleri ("gel:Verb+di:Past+A3sg" → Verb, Past, A3sg).
fn etiketler(a: &str) -> impl Iterator<Item = &str> {
    a.split_once("] ")
        .map_or("", |(_, k)| k)
        .split(['+', '|'])
        .map(|p| {
            let p = p.split_once('→').map_or(p, |(e, _)| e);
            p.rsplit_once(':').map_or(p, |(_, e)| e)
        })
}

fn yuklem(kelime: &str) -> Option<Yuklem> {
    const AKTARMA: &[&str] = &[
        "demek",
        "sormak",
        "söylemek",
        "bağırmak",
        "haykırmak",
        "mırıldanmak",
        "fısıldamak",
        "seslenmek",
        "yanıtlamak",
        "cevaplamak",
        "eklemek",
        "homurdanmak",
        "söylenmek",
    ];
    if cok_uzun(kelime) {
        return None;
    }
    let duz: String = kelime
        .chars()
        .map(|c| if kesme_mi(c) { '\'' } else { c })
        .collect();
    let hepsi = motor().analyze(&duz);
    let cekimli = |a: &str| {
        let tur = match a.rsplit_once('→') {
            Some((_, son)) => son,
            None => a
                .split_once("] ")
                .and_then(|(_, k)| k.split_once(':'))
                .map_or("", |(_, k)| k),
        };
        tur.starts_with("Verb")
    };
    let mut kesin = true;
    let mut secilen = None;
    for p in hepsi.iter().filter(|p| p.score >= 0.02) {
        if cekimli(&p.analysis) {
            secilen = secilen.or(Some(p));
        } else {
            kesin = false;
        }
    }
    let p = secilen?;
    let e: Vec<&str> = etiketler(&p.analysis).collect();
    let var = |x: &str| e.contains(&x);
    let kip = if ["Cond", "Desr", "Opt", "Imp", "Neces"]
        .iter()
        .any(|x| var(x))
    {
        None
    } else if var("Past") {
        Some(Kip::Gecmis)
    } else if var("Narr") {
        Some(Kip::Mis)
    } else if var("Prog1") || var("Prog2") {
        Some(Kip::Simdi)
    } else if var("Aor") {
        Some(Kip::Genis)
    } else if var("Fut") {
        Some(Kip::Gelecek)
    } else {
        None
    };
    Some(Yuklem {
        kip,
        birinci: matches!(e.last(), Some(&("A1sg" | "A1pl"))),
        kesin,
        aktarma: AKTARMA.contains(&p.display_lemma()),
        yalin_gecmis: var("Past")
            && !["Prog1", "Prog2", "Narr", "NarrPart", "Aor", "Fut"]
                .iter()
                .any(|x| var(x)),
    })
}

fn soru_eki(w: &str) -> bool {
    let w = kucuk(w);
    ["mi", "mı", "mu", "mü"].iter().any(|e| {
        w.strip_prefix(e).is_some_and(|k| {
            k.is_empty() || k.starts_with(['y', 'd', 's']) && k.chars().count() <= 5
        })
    })
}

fn tire_mi(c: char) -> bool {
    matches!(c, '—' | '–' | '-')
}

const ACAN: &[char] = &['“', '«', '„'];
const KAPAYAN: &[char] = &['”', '»'];

/// Yazarın kendine bıraktığı notlar.
const NOTLAR: &[&str] = &[
    "TODO",
    "FIXME",
    "XXX",
    "???",
    "[...]",
    "[…]",
    "Lorem ipsum",
    "(devam edecek)",
    "(yazılacak)",
    "(eklenecek)",
    "(tamamlanacak)",
    "(düzeltilecek)",
];

/// Metindeki konuşma aralıkları (bayt) ve paragraflardaki yarım kalmış yerler.
struct Tarama {
    /// Sıralı ve ayrık.
    konusma: Vec<(usize, usize)>,
    yarim: Vec<(usize, usize, &'static str)>,
}

fn tara(metin: &str) -> Tarama {
    let mut t = Tarama {
        konusma: Vec::new(),
        yarim: Vec::new(),
    };
    let mut ofset = 0;
    let satirlar: Vec<(usize, &str)> = metin
        .split('\n')
        .map(|s| {
            let b = ofset;
            ofset += s.len() + 1;
            (b, s)
        })
        .filter(|(_, s)| !s.trim().is_empty())
        .collect();
    for (n, &(ofset, satir)) in satirlar.iter().enumerate() {
        let duz = satir.trim();
        let kelime = duz.split_whitespace().count();
        let bas = ofset + (satir.len() - satir.trim_start().len());
        let son = bas + duz.len();
        if duz.starts_with(tire_mi) && kelime > 1 {
            t.konusma.push((ofset, ofset + satir.len()));
        }
        tirnak_ve_ayrac(&mut t, ofset, satir, son, satirlar.get(n + 1).map(|x| x.1));
        for not in NOTLAR {
            for (i, _) in satir.match_indices(not) {
                let yer = ofset + i;
                t.yarim.push((yer, yer + not.len(), "Yazara not kalmış"));
            }
        }
        // Son işaret yok. Kısa satır başlık, dize ya da liste ögesidir.
        let biten = duz.trim_end_matches(['"', '”', '»', '’', '\'', ')', ']', '*']);
        let isaretli =
            biten.is_empty() || biten.ends_with(['.', '!', '?', '…', ':', ';', '\u{fffc}']);
        if !isaretli && !biten.ends_with(tire_mi) && kelime > 8 && !baslik_gibi(duz, kelime) {
            let b = son_kelimeler(metin, bas, son, 4);
            t.yarim.push((b, son, "Cümle bitmeden kesilmiş"));
        }
        // "… gitti ve." – bağlaçtan sonra gelecek söz eksik.
        let govde = biten.trim_end_matches(['.', ',']);
        let w = kucuk(govde.rsplit(char::is_whitespace).next().unwrap_or(""));
        if kelime > 2
            && !biten.ends_with("..")
            && matches!(w.as_str(), "ve" | "veya" | "yahut" | "çünkü" | "fakat")
        {
            let b = son_kelimeler(metin, bas, son, 4);
            t.yarim.push((b, son, "Bağlaçtan sonrası yok"));
        }
    }
    t.yarim.sort_unstable();
    // Aynı yerde bitenlerden ilki kalır.
    t.yarim.dedup_by(|b, a| b.1 == a.1);
    // Konuşma çizgili paragraftaki tırnak o paragrafın içindedir.
    t.konusma.sort_unstable();
    t.konusma.dedup_by(|b, a| {
        let ic = b.0 < a.1;
        if ic {
            a.1 = a.1.max(b.1);
        }
        ic
    });
    t
}

/// Paragrafın konuşma aralıklarını toplar; kapanmayan tırnak ve ayracı işaretler.
fn tirnak_ve_ayrac(t: &mut Tarama, ofset: usize, satir: &str, son: usize, sonraki: Option<&str>) {
    let mut tirnak: Option<usize> = None;
    let mut ayrac: Vec<usize> = Vec::new();
    let mut onceki = ' ';
    for (i, c) in satir.char_indices() {
        let yer = ofset + i;
        match c {
            _ if ACAN.contains(&c) => tirnak = tirnak.or(Some(yer)),
            '"' if tirnak.is_none() => tirnak = Some(yer),
            _ if KAPAYAN.contains(&c) || c == '"' => {
                if let Some(b) = tirnak.take() {
                    t.konusma.push((b, yer + c.len_utf8()));
                }
            }
            '(' => ayrac.push(yer),
            // "a) dilekçe" ve ":)" kapanış değildir.
            ')' if ayrac.pop().is_none() && i > 4 && !matches!(onceki, ':' | ';' | '-' | '=') => {
                t.yarim.push((yer, yer + 1, "Açılmamış ayraç"));
            }
            _ => {}
        }
        onceki = c;
    }
    if let Some(b) = tirnak {
        t.konusma.push((b, ofset + satir.len()));
        // Alıntı birden çok paragraf sürerse her paragraf tırnakla açılır.
        let suruyor = sonraki.is_some_and(|s| s.trim_start().starts_with(['“', '«', '„', '"']));
        if !suruyor {
            t.yarim.push((b, son, "Tırnak kapanmamış"));
        }
    }
    if let Some(&b) = ayrac.last() {
        t.yarim.push((b, son, "Ayraç kapanmamış"));
    }
}

/// [bas, son) içindeki son `n` kelimenin başlangıcı.
fn son_kelimeler(metin: &str, bas: usize, son: usize, n: usize) -> usize {
    metin[bas..son]
        .rmatch_indices(char::is_whitespace)
        .nth(n - 1)
        .map_or(bas, |(i, c)| bas + i + c.len())
}

struct Bolum<'a> {
    b: Belge<'a>,
    k: Konumlar,
    t: Tarama,
}

/// Anlatı (konuşma dışı) cümlesi ve yüklemi.
struct Anlati<'c> {
    cumle: &'c Cumle,
    yuklem: Option<Yuklem>,
}

impl Anlati<'_> {
    fn kip(&self) -> Option<Kip> {
        self.yuklem?.kip
    }
}

impl<'a> Bolum<'a> {
    fn yeni(metin: &'a str) -> Self {
        Self {
            b: incele(metin),
            k: Konumlar::yeni(metin),
            t: tara(metin),
        }
    }

    fn kelime(&self, i: usize) -> &str {
        self.b.sozcukler[i].metin
    }

    fn kelime_araligi(&self, i: usize) -> (usize, usize) {
        let s = &self.b.sozcukler[i];
        (s.bas, s.bas + s.metin.len())
    }

    fn konusmada(&self, bas: usize, son: usize) -> bool {
        let i = self.t.konusma.partition_point(|&(_, s)| s <= bas);
        self.t.konusma.get(i).is_some_and(|&(b, _)| b < son)
    }

    fn alinti(&self, bas: usize, son: usize) -> String {
        let tam = &self.b.metin[bas..son];
        let mut m: String = tam.chars().take(EN_UZUN_ALINTI).collect();
        if m.len() < tam.len() {
            m.push('…');
        }
        m
    }

    fn yer(&self, bas: usize, son: usize) -> Yer {
        Yer {
            aralik: self.k.aralik(bas, son),
            metin: self.alinti(bas, son),
        }
    }

    fn isaretler(&self, v: &[(usize, usize, &'static str)]) -> Vec<Isaret> {
        v.iter()
            .take(EN_COK_ORNEK)
            .map(|&(bas, son, neden)| Isaret {
                aralik: self.k.aralik(bas, son),
                metin: self.alinti(bas, son),
                neden,
            })
            .collect()
    }

    /// Kelimelerin arasında cümleyi bölen işaret var mı?
    fn bolunmus(&self, i: usize, j: usize) -> bool {
        let (_, bas) = self.kelime_araligi(i);
        let (son, _) = self.kelime_araligi(j);
        self.b.metin[bas..son].contains(|c: char| !c.is_whitespace())
    }

    /// Yüklemin beklendiği yer: son kelime, soru eki varsa ondan önceki.
    fn son_kelime(&self, c: &Cumle) -> usize {
        let i = c.bit - 1;
        if i > c.ilk && soru_eki(self.kelime(i)) {
            i - 1
        } else {
            i
        }
    }

    fn anlati(&self) -> Vec<Anlati<'_>> {
        self.b
            .cumleler
            .iter()
            .filter(|c| !self.konusmada(c.bas, c.son))
            .map(|cumle| {
                let son = self.son_kelime(cumle);
                let mut yuklem = yuklem(self.kelime(son));
                // "yaşıyor muydu": geçmiş zaman eki soru ekindedir.
                if let Some(y) = &mut yuklem {
                    if kucuk(self.kelime(cumle.bit - 1)).contains("yd") && son + 1 < cumle.bit {
                        y.kip = Some(Kip::Gecmis);
                    }
                }
                Anlati { cumle, yuklem }
            })
            .collect()
    }

    /// Yüklemi sonda olmayan cümle mi? Ad yüklemli ya da bağlaçla uzayan
    /// cümlelerde emin olunamaz; onlar sayılmaz.
    fn devrik(&self, a: &Anlati) -> bool {
        let c = a.cumle;
        let son = self.son_kelime(c);
        let sure = [
            "yıllardır",
            "aylardır",
            "haftalardır",
            "günlerdir",
            "saatlerdir",
        ]
        .contains(&kucuk(self.kelime(son)).as_str());
        if a.yuklem.is_some() && !sure
            || matches!(
                kucuk(self.kelime(son)).as_str(),
                "var" | "yok" | "değil" | "gerek" | "lazım" | "belli" | "mümkün" | "demek"
                    // "O kadar utangaçtı ki…"
                    | "ki" | "de" | "da" | "bile" | "ya" | "işte" | "diye" | "ve" | "ama" | "çünkü" | "fakat"
            )
        {
            return false;
        }
        for i in (c.ilk..son).rev() {
            if self.bolunmus(i, i + 1) {
                return false;
            }
            let w = kucuk(self.kelime(i));
            if matches!(
                w.as_str(),
                "ki" | "ve"
                    | "veya"
                    | "ya"
                    | "ama"
                    | "fakat"
                    | "ancak"
                    | "çünkü"
                    | "diye"
                    | "gibi"
                    | "kadar"
                    | "için"
                    | "hem"
                    | "ne"
                    | "ise"
                    | "yalnız"
                    | "üzere"
                    | "sanki"
            ) {
                return false;
            }
            // "yıllar" gibi adlar ek-fiilli de çözümlenebilir; aranan çekimli fiildir.
            if let Some(y) = yuklem(self.kelime(i)).filter(|y| y.kesin || y.kip.is_some()) {
                // "dedi Ali" söz aktarmanın olağan biçimidir.
                return y.kesin && y.kip.is_some() && !y.aktarma;
            }
        }
        false
    }

    /// Baskın kip ve payı.
    fn baskin(anlati: &[Anlati]) -> Option<(Kip, f64)> {
        let mut say: BTreeMap<Kip, usize> = BTreeMap::new();
        for k in anlati.iter().filter_map(Anlati::kip) {
            *say.entry(k).or_default() += 1;
        }
        let toplam: usize = say.values().sum();
        let (&kip, &n) = say.iter().max_by_key(|(_, n)| **n)?;
        let pay = n as f64 / toplam as f64;
        (toplam >= EN_AZ_YUKLEM && pay >= 0.6).then_some((kip, pay))
    }

    /// "Kapıyı açtı ve içeri giriyor." Tersi sayılmaz: "bakıyor, gülüyordu"
    /// ortak ek-fiildir, "geliyor gibi yaptı" yan cümledir.
    fn karisik_kip(&self, a: &Anlati) -> bool {
        let Some(son) = a.yuklem.filter(|y| y.kip == Some(Kip::Simdi) && y.kesin) else {
            return false;
        };
        let c = a.cumle;
        let bit = self.son_kelime(c);
        // "geldi mi bilmiyor", "ne dedi anlamıyor": araya giren yan cümle olabilir.
        (c.ilk..bit).rev().any(|i| {
            let ayri = matches!(kucuk(self.kelime(i + 1)).as_str(), "ve" | "sonra")
                || i + 1 < bit && self.bolunmus(i, i + 1);
            ayri && yuklem(self.kelime(i)).is_some_and(|y| {
                y.kesin && y.yalin_gecmis && !y.aktarma && y.birinci == son.birinci
            })
        })
    }

    fn kip_gecisleri(&self, anlati: &[Anlati], baskin: Option<Kip>) -> Vec<Isaret> {
        let mut v: Vec<(usize, usize, &'static str)> = anlati
            .iter()
            .filter(|a| self.karisik_kip(a))
            .map(|a| {
                let c = a.cumle;
                (c.bas, c.son, "Bir cümlede hem geçmiş hem şimdiki zaman")
            })
            .collect();
        // Kipi olmayan (ad yüklemli) cümleler sıralamada atlanır.
        let kipli: Vec<(&Anlati, Kip)> =
            anlati.iter().filter_map(|a| Some((a, a.kip()?))).collect();
        if let Some(baskin) = baskin {
            for (i, &(a, kip)) in kipli.iter().enumerate() {
                let komsu = |j: Option<usize>| {
                    j.and_then(|j| kipli.get(j))
                        .is_none_or(|&(_, k)| k == baskin)
                };
                let tek = komsu(i.checked_sub(1)) && komsu(Some(i + 1));
                let neden = match (baskin, kip) {
                    (Kip::Gecmis, Kip::Simdi) => "Geçmiş zamanlı anlatıda şimdiki zaman",
                    (Kip::Mis, Kip::Simdi) => "-miş'li anlatıda şimdiki zaman",
                    // Geriye dönüş art arda gelir; tek cümlelik sıçrama kuşkuludur.
                    (Kip::Simdi, Kip::Gecmis) if tek => "Şimdiki zamanlı anlatıda geçmiş zaman",
                    (Kip::Mis, Kip::Gecmis) if tek => "-miş'li anlatıda -di'li geçmiş",
                    (Kip::Genis, Kip::Gecmis) if tek => "Geniş zamanlı anlatıda geçmiş zaman",
                    _ => continue,
                };
                v.push((a.cumle.bas, a.cumle.son, neden));
            }
        }
        // Üçüncü kişi anlatıda tek tük, tırnaksız "gittim".
        let birinci: Vec<&Cumle> = kipli
            .iter()
            .filter(|(a, _)| a.yuklem.is_some_and(|y| y.birinci))
            .map(|(a, _)| a.cumle)
            .collect();
        if kipli.len() >= 20 && birinci.len() * 20 <= kipli.len() {
            v.extend(birinci.iter().map(|c| {
                (
                    c.bas,
                    c.son,
                    "Üçüncü kişi anlatıda “ben/biz”; tırnağı eksik söz olabilir",
                )
            }));
        }
        v.sort_unstable();
        v.dedup_by_key(|x| (x.0, x.1));
        self.isaretler(&v)
    }

    fn rapor(&self, baslik: &str, uzun: usize) -> BolumRaporu {
        let anlati = self.anlati();
        let baskin = Self::baskin(&anlati);
        let yerler = |v: &[&Cumle]| -> Vec<Yer> {
            v.iter()
                .take(EN_COK_ORNEK)
                .map(|c| self.yer(c.bas, c.son))
                .collect()
        };
        let devrik: Vec<&Cumle> = anlati
            .iter()
            .filter(|a| self.devrik(a))
            .map(|a| a.cumle)
            .collect();
        let uzunlar: Vec<&Cumle> = self
            .b
            .cumleler
            .iter()
            .filter(|c| c.bit - c.ilk > uzun)
            .collect();
        let kisili: Vec<Yuklem> = anlati
            .iter()
            .filter_map(|a| a.yuklem)
            .filter(|y| y.kip.is_some())
            .collect();
        let birinci = kisili.iter().filter(|y| y.birinci).count();
        let n = self.b.sozcukler.len();
        let konusulan = (0..n)
            .filter(|&i| {
                let (b, s) = self.kelime_araligi(i);
                self.konusmada(b, s)
            })
            .count();
        BolumRaporu {
            baslik: baslik.to_owned(),
            olcum: self.b.olcum(),
            anlati_cumlesi: anlati.len(),
            diyalog: yuvarla(konusulan as f64 * 100.0 / n.max(1) as f64),
            devrik_orani: (anlati.len() >= 10)
                .then(|| yuvarla(devrik.len() as f64 * 100.0 / anlati.len() as f64)),
            devrik_sayisi: devrik.len(),
            devrik: yerler(&devrik),
            zaman: baskin.map(|(k, _)| k.ad()),
            zaman_orani: baskin.map(|(_, p)| yuvarla(p * 100.0)),
            anlatici: (kisili.len() >= EN_AZ_YUKLEM).then_some(if birinci * 5 >= kisili.len() {
                "birinci"
            } else {
                "üçüncü"
            }),
            kip: self.kip_gecisleri(&anlati, baskin.map(|(k, _)| k)),
            yarim: self.isaretler(&self.t.yarim),
            zaman_ifadeleri: self
                .zaman_ifadeleri()
                .into_iter()
                .take(EN_COK_ORNEK)
                .map(|(b, s)| self.yer(b, s))
                .collect(),
            uzun_cumle_sayisi: uzunlar.len(),
            uzun_cumleler: yerler(&uzunlar),
        }
    }

    /// Hikâyenin zaman çizgisini kuran sözler: "ertesi sabah", "üç yıl sonra",
    /// "1915'te", "pazartesi günü".
    fn zaman_ifadeleri(&self) -> Vec<(usize, usize)> {
        let w: Vec<String> = self.b.sozcukler.iter().map(|s| kucuk(s.metin)).collect();
        let mut v = Vec::new();
        let mut i = 0;
        while i < w.len() {
            let boy = zaman_sozu(&w, i);
            if boy == 0 || (i..i + boy - 1).any(|j| self.bolunmus(j, j + 1)) {
                i += 1;
                continue;
            }
            v.push((self.kelime_araligi(i).0, self.kelime_araligi(i + boy - 1).1));
            i += boy;
        }
        v
    }
}

/// `i`. kelimeden başlayan zaman sözünün kelime sayısı; yoksa 0.
fn zaman_sozu(w: &[String], i: usize) -> usize {
    const BIRIM: &[&str] = &[
        "dakika", "saat", "gün", "gece", "hafta", "ay", "yıl", "sene", "asır", "yüzyıl",
    ];
    const YON: &[&str] = &["sonra", "önce", "evvel", "boyunca", "geçti", "geçmişti"];
    const VAKIT: &[&str] = &[
        "gün", "sabah", "akşam", "gece", "hafta", "yıl", "ay", "öğle", "sene",
    ];
    const TEK: &[&str] = &[
        "sabahleyin",
        "akşamleyin",
        "akşamüstü",
        "geceleyin",
        "kışın",
        "yazın",
        "ilkbaharda",
        "sonbaharda",
        "baharda",
        "pazartesi",
        "salı",
        "çarşamba",
        "perşembe",
        "cuma",
        "cumartesi",
        "günlerce",
        "haftalarca",
        "aylarca",
        "yıllarca",
    ];
    const AYLAR: &[&str] = &[
        "ocak", "şubat", "mart", "nisan", "mayıs", "haziran", "temmuz", "ağustos", "eylül", "ekim",
        "kasım", "aralık",
    ];
    let al = |i: usize| w.get(i).map_or("", String::as_str);
    let rakam = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    let sayi = |s: &str| rakam(s) || matches!(s, "yarım" | "birkaç") || sayi_degeri(s).is_some();

    // "üç yıl sonra", "yirmi beş gün önce"
    let n = (0..3).take_while(|&k| sayi(al(i + k))).count();
    if n > 0 && BIRIM.contains(&al(i + n)) && YON.contains(&al(i + n + 1)) {
        return n + 2;
    }
    match al(i) {
        "ertesi" if VAKIT.contains(&al(i + 1)) => 2,
        "o" | "aynı"
            if matches!(
                al(i + 1),
                "sabah" | "akşam" | "gece" | "yaz" | "kış" | "yıl"
            ) =>
        {
            2
        }
        "gece" if al(i + 1) == "yarısı" => 2,
        "öğleden" if matches!(al(i + 1), "sonra" | "önce") => 2,
        // "ocak" ve "ekim" gibi adlar yalnızca yanında gün ya da "ayı" varken aydır.
        s if AYLAR.contains(&s) && al(i + 1).starts_with("ayı") => 2,
        s if AYLAR.contains(&s) && i > 0 && rakam(al(i - 1)) => 1,
        s if TEK.contains(&s) => {
            1 + usize::from(matches!(al(i + 1), "günü" | "sabahı" | "akşamı" | "gecesi"))
        }
        s if yil_mi(s) => 1 + usize::from(al(i + 1).starts_with("yılı")),
        _ => 0,
    }
}

/// "1915", "1915'te"
fn yil_mi(w: &str) -> bool {
    let (sayi, ek) = match w.find(kesme_mi) {
        Some(i) => w.split_at(i),
        None => (w, ""),
    };
    sayi.len() == 4
        && sayi.parse::<u32>().is_ok_and(|n| (1000..2100).contains(&n))
        && ek.chars().count() <= 5
}

fn sayi_degeri(w: &str) -> Option<u32> {
    if let Ok(n) = w.parse() {
        return (n < 200).then_some(n);
    }
    const SAYILAR: &[(&str, u32)] = &[
        ("bir", 1),
        ("iki", 2),
        ("üç", 3),
        ("dört", 4),
        ("beş", 5),
        ("altı", 6),
        ("yedi", 7),
        ("sekiz", 8),
        ("dokuz", 9),
        ("on", 10),
        ("yirmi", 20),
        ("otuz", 30),
        ("kırk", 40),
        ("elli", 50),
        ("altmış", 60),
        ("yetmiş", 70),
        ("seksen", 80),
        ("doksan", 90),
        ("yüz", 100),
    ];
    SAYILAR.iter().find(|(s, _)| *s == w).map(|(_, n)| *n)
}

// ---------------------------------------------------------------------------
// 3. aşama: kişi özellikleri
// ---------------------------------------------------------------------------

/// Renk adı → karşılaştırma öbeği (kara = siyah, ak = kır = beyaz).
fn renk(w: &str) -> Option<&'static str> {
    const RENKLER: &[(&str, &str)] = &[
        ("mavi", "mavi"),
        ("lacivert", "mavi"),
        ("yeşil", "yeşil"),
        ("siyah", "siyah"),
        ("kara", "siyah"),
        ("ela", "ela"),
        ("kahverengi", "kahverengi"),
        ("kestane", "kahverengi"),
        ("gri", "gri"),
        ("sarı", "sarı"),
        ("kızıl", "kızıl"),
        ("kumral", "kumral"),
        ("beyaz", "beyaz"),
        ("ak", "beyaz"),
        ("kır", "beyaz"),
    ];
    // Ek-fiil: maviydi, siyahtı, yeşildir, sarıymış
    let ek_fiil = |ek: &str| {
        let ek = ek.strip_prefix('y').unwrap_or(ek);
        matches!(
            ek,
            "" | "di"
                | "dı"
                | "du"
                | "dü"
                | "ti"
                | "tı"
                | "tu"
                | "tü"
                | "dir"
                | "dır"
                | "tir"
                | "tır"
                | "miş"
                | "mış"
        )
    };
    RENKLER
        .iter()
        .find(|(ad, _)| w.strip_prefix(ad).is_some_and(ek_fiil))
        .map(|(_, obek)| *obek)
}

struct HamOzellik {
    ozellik: &'static str,
    deger: String,
    bas: usize,
    son: usize,
}

impl Bolum<'_> {
    /// Cümledeki göz/saç rengi, yaş ve boy. `kisi`: kişi adının kelime sırası.
    fn ozellikler(&self, c: &Cumle, kisi: Option<usize>) -> Vec<HamOzellik> {
        let w: Vec<String> = (c.ilk..c.bit).map(|i| kucuk(self.kelime(i))).collect();
        let mut v = Vec::new();
        let mut ekle = |ozellik, deger: &str, i: usize, j: usize| {
            v.push(HamOzellik {
                ozellik,
                deger: deger.to_owned(),
                bas: self.kelime_araligi(c.ilk + i).0,
                son: self.kelime_araligi(c.ilk + j).1,
            });
        };
        // "mavi gözlü Ali", "Ali mavi gözlüydü": sıfat başkasını nitelememeli.
        let kisinin = |i: usize| {
            i + 1 == w.len() || kisi.is_some_and(|k| k > c.ilk + i && k <= c.ilk + i + 2)
        };
        for (i, k) in w.iter().enumerate() {
            let once = |j: usize| i.checked_sub(j).map(|x| w[x].as_str());
            let uzuv = [("göz", "göz rengi"), ("saç", "saç rengi")]
                .iter()
                .find_map(|(u, ad)| Some((*ad, k.strip_prefix(u)?)));
            if let Some((ad, ek)) = uzuv {
                let sifat = ek.starts_with("lü") || ek.starts_with("lı");
                let iyelik = ek.starts_with("leri") || ek.starts_with("ları");
                if let Some(r) = once(1).and_then(renk) {
                    if iyelik || sifat && kisinin(i) {
                        ekle(ad, r, i - 1, i);
                    }
                } else if matches!(ek, "leri" | "ları" | "lerinin" | "larının") {
                    // "gözleri maviydi", "saçlarının rengi siyahtı"
                    let j = i + 1 + usize::from(w.get(i + 1).is_some_and(|s| s == "rengi"));
                    if let Some(r) = w.get(j).and_then(|s| renk(s)) {
                        if j + 1 == w.len() || self.bolunmus(c.ilk + j, c.ilk + j + 1) {
                            ekle(ad, r, i, j);
                        }
                    }
                }
            } else if k.starts_with("yaşında") && (k != "yaşındaki" || kisinin(i)) {
                let n = (1..=i)
                    .take_while(|&j| once(j).and_then(sayi_degeri).is_some())
                    .count();
                let degerler: Vec<u32> =
                    w[i - n..i].iter().filter_map(|s| sayi_degeri(s)).collect();
                // "on iki", "kırk beş" toplanır; "iki üç", "kırk kırk beş" gibi yaklaşık
                // anlatımlar (basamağı küçülmeyen diziler) yaş sayılmaz.
                let basamak = |d: u32| match d {
                    100 => 3,
                    1..=9 => 1,
                    10 | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 => 2,
                    _ => 0,
                };
                let gecerli = degerler.len() == 1
                    || degerler
                        .windows(2)
                        .all(|p| basamak(p[1]) > 0 && basamak(p[0]) > basamak(p[1]));
                if n > 0 && gecerli {
                    ekle("yaş", &degerler.iter().sum::<u32>().to_string(), i - n, i);
                }
            } else if k.starts_with("boylu") && kisinin(i) {
                let deger = match once(1) {
                    Some("uzun") => "uzun",
                    Some("kısa" | "ufak") => "kısa",
                    Some("orta") => "orta",
                    _ => continue,
                };
                ekle("boy", deger, i - 1, i);
            }
        }
        v
    }
}

fn kisi_ozellikleri(bolumler: &[Bolum], kisiler: &[String]) -> Vec<Ozellik> {
    // Ad, ilk kelimesiyle aranır ("Muhsin Çelebi" → muhsin). İki kişinin
    // paylaştığı ilk ad kullanılmaz.
    let mut adlar: HashMap<String, Option<&String>> = HashMap::new();
    for ad in kisiler {
        if let Some(ilk) = ad.split_whitespace().next() {
            adlar
                .entry(kucuk(ilk))
                .and_modify(|e| *e = None)
                .or_insert(Some(ad));
        }
    }
    let mut toplanan: BTreeMap<(&String, &'static str), Vec<OzellikGecisi>> = BTreeMap::new();
    for (n, b) in bolumler.iter().enumerate() {
        let kisi = |i: usize| -> Option<&String> {
            let w = b.kelime(i);
            if !w.starts_with(char::is_uppercase) {
                return None;
            }
            let duz = kucuk(w);
            *adlar.get(duz.split(kesme_mi).next()?)?
        };
        let mut paragraf = usize::MAX;
        // Paragrafta adı geçenler; adsız cümle, tek kişi varsa ona bağlanır.
        let mut gecen: Vec<&String> = Vec::new();
        for c in &b.b.cumleler {
            if c.paragraf != paragraf {
                paragraf = c.paragraf;
                gecen.clear();
            }
            let burada: Vec<(usize, &String)> =
                (c.ilk..c.bit).filter_map(|i| Some((i, kisi(i)?))).collect();
            for (_, ad) in &burada {
                if !gecen.contains(ad) {
                    gecen.push(ad);
                }
            }
            let tek = burada.iter().all(|(_, ad)| *ad == burada[0].1);
            let (ad, yer) = match (burada.first(), gecen.as_slice()) {
                (Some(&(i, ad)), _) if tek => (ad, Some(i)),
                (None, [ad]) => (*ad, None),
                _ => continue,
            };
            for o in b.ozellikler(c, yer) {
                toplanan
                    .entry((ad, o.ozellik))
                    .or_default()
                    .push(OzellikGecisi {
                        bolum: n,
                        deger: o.deger,
                        aralik: b.k.aralik(o.bas, o.son),
                        metin: b.alinti(c.bas, c.son),
                    });
            }
        }
    }
    let mut v: Vec<Ozellik> = toplanan
        .into_iter()
        .map(|((kisi, ozellik), gecisler)| {
            let celiski = if ozellik == "yaş" {
                // Yaş ilerler; geri giderse çelişki ya da geriye dönüştür.
                let yaslar: Vec<u32> = gecisler
                    .iter()
                    .filter_map(|g| g.deger.parse().ok())
                    .collect();
                yaslar.windows(2).any(|y| y[1] < y[0])
            } else {
                gecisler.iter().any(|g| g.deger != gecisler[0].deger)
            };
            Ozellik {
                kisi: kisi.clone(),
                ozellik,
                celiski,
                gecisler,
            }
        })
        .collect();
    v.sort_by_key(|o| !o.celiski);
    v
}

// ---------------------------------------------------------------------------
// 4. aşama: hedef okura yabancı kelimeler
// ---------------------------------------------------------------------------

/// Sözlük etiketinin arayüzdeki adı; okuru ilgilendirmeyen etiket için `None`.
fn etiket_nedeni(etiketler: &[String], okur: Okur) -> Option<&'static str> {
    const ALAN: &[&str] = &[
        "tıp",
        "kimya",
        "fizik",
        "felsefe",
        "hukuk",
        "ekonomi",
        "biyoloji",
        "anatomi",
        "jeoloji",
        "ruh bilimi",
        "psikoloji",
        "sosyoloji",
        "toplum bilimi",
        "mantık",
        "ticaret",
        "mineraloji",
    ];
    let var = |x: &str| etiketler.iter().any(|e| e == x);
    if var("eskimiş") {
        Some("eskimiş")
    } else if var("argo") || var("argo söz") {
        Some("argo")
    } else if var("halk ağzında") || var("halk ağzı") {
        Some("halk ağzı")
    } else if okur != Okur::Yetiskin && ALAN.iter().any(|a| var(a)) {
        Some("alan terimi")
    } else {
        None
    }
}

/// Metindeki bir kavram: kökü, hep özel ad gibi yazılıp yazılmadığı, yerleri.
struct Kayit {
    kok: String,
    ozel: bool,
    /// (bölüm, kelime sırası)
    yerler: Vec<(usize, usize)>,
}

fn kavramlari_topla(sozluk: &Sozluk, bolumler: &[Bolum]) -> Result<BTreeMap<String, Kayit>, Hata> {
    let etkisiz: HashSet<String> = sozluk.etkisiz_kelimeler()?.into_iter().collect();
    let mut yerler: HashMap<String, Vec<(usize, usize)>> = HashMap::new();
    for (n, b) in bolumler.iter().enumerate() {
        for i in 0..b.b.sozcukler.len() {
            let duz: String = b
                .kelime(i)
                .chars()
                .map(|c| if kesme_mi(c) { '\'' } else { c })
                .collect();
            yerler.entry(duz).or_default().push((n, i));
        }
    }
    let mut bulunan: BTreeMap<String, Kayit> = BTreeMap::new();
    for (kelime, yer) in yerler {
        if etkisiz.contains(&metin::normalle(&kelime)) {
            continue;
        }
        let Some(k) = kavram(sozluk, &kelime)? else {
            continue;
        };
        if etkisiz_mi(&etkisiz, &k.ad) {
            continue;
        }
        let e = bulunan.entry(k.ad).or_insert_with(|| Kayit {
            kok: k.kok,
            ozel: true,
            yerler: Vec::new(),
        });
        e.ozel &= k.ozel || kelime.starts_with(char::is_uppercase);
        e.yerler.extend(yer);
    }
    Ok(bulunan)
}

fn yabanci_kelimeler(
    sozluk: &Sozluk,
    bolumler: &[Bolum],
    okur: Okur,
) -> Result<Vec<YabanciKelime>, Hata> {
    let sinir = okur.olcut().siklik;
    let siklik = kok_sikligi();
    let adet = |k: &str| siklik.get(k).copied().unwrap_or(0);
    let mut v: Vec<(u64, YabanciKelime)> = Vec::new();
    for (ad, mut k) in kavramlari_topla(sozluk, bolumler)? {
        // Kökü bilinen türemiş kelime ("kitapçık") yabancı sayılmaz.
        let n = adet(&ad).max(adet(&k.kok));
        // Etiketli (eskimiş, argo…) kelime sık geçiyorsa bugün yaşıyordur.
        if k.ozel || n > sinir * 8 {
            continue;
        }
        let Some(girdi) = sozluk.ara(&ad)? else {
            continue;
        };
        let Some(ilk) = girdi.turler.first().and_then(|t| t.tanimlar.first()) else {
            continue;
        };
        // Alt yazılarda seyrek geçse de çocukların bildiği hayvan ve meyveler.
        let bilinen = n >= 200
            && ilk
                .etiketler
                .iter()
                .any(|e| ["hayvan bilimi", "zooloji", "kuşlar", "meyveler"].contains(&e.as_str()));
        let neden = match etiket_nedeni(&ilk.etiketler, okur) {
            Some("alan terimi") if n > sinir * 2 => continue,
            Some(e) => e,
            None if n <= sinir && !bilinen => "az kullanılan",
            None => continue,
        };
        let mut yerine: Vec<(u64, String)> = ilk
            .es_anlamlilar
            .iter()
            .cloned()
            // "hudut: Sınır", "gaile: Sıkıntı, dert, keder"
            .chain(
                ilk.metin
                    .split(", ")
                    .map(|p| kucuk(p.trim_end_matches('.'))),
            )
            .filter(|e| *e != ad && !e.contains(' '))
            .map(|e| (adet(&metin::normalle(&e)), e))
            .filter(|(s, _)| *s > sinir * 4 && *s > n * 4)
            .collect();
        yerine.sort_by(|a, b| b.cmp(a));
        yerine.dedup();
        yerine.truncate(3);
        k.yerler.sort_unstable();
        v.push((
            n,
            YabanciKelime {
                kelime: ad,
                neden,
                tanim: Some(ilk.metin.clone()),
                yerine: yerine.into_iter().map(|(_, e)| e).collect(),
                gecisler: k
                    .yerler
                    .iter()
                    .map(|&(b, i)| {
                        let (bas, son) = bolumler[b].kelime_araligi(i);
                        (b, bolumler[b].k.aralik(bas, son))
                    })
                    .collect(),
            },
        ));
    }
    v.sort_by(|a, b| (a.0, &a.1.kelime).cmp(&(b.0, &b.1.kelime)));
    v.truncate(EN_COK_KELIME);
    Ok(v.into_iter().map(|(_, k)| k).collect())
}

// ---------------------------------------------------------------------------
// 5. aşama: bölümler arası üslup birliği
// ---------------------------------------------------------------------------

fn ortanca(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

/// Adı, "belirgin" sayılacak en küçük fark ve değeri.
type Olcu = (&'static str, f64, fn(&BolumRaporu) -> Option<f64>);
type AdOlcusu = (&'static str, fn(&BolumRaporu) -> Option<&'static str>);

const OLCULER: &[Olcu] = &[
    ("cümle uzunluğu (kelime)", 4.0, |b| {
        Some(b.olcum.ortalama_cumle)
    }),
    ("konuşma oranı (%)", 35.0, |b| Some(b.diyalog)),
    ("devrik cümle (%)", 10.0, |b| b.devrik_orani),
    ("kelime çeşitliliği (%)", 8.0, |b| b.olcum.cesitlilik),
    ("okunabilirlik (0–100)", 15.0, |b| {
        b.olcum.okunabilirlik.as_ref().map(|o| o.puan)
    }),
    ("edilgen cümle (%)", 12.0, |b| b.olcum.edilgen),
];
const AD_OLCULERI: &[AdOlcusu] = &[
    ("anlatıcı (kişi)", |b| b.anlatici),
    ("anlatı zamanı", |b| b.zaman),
];

fn sapmalar(bolumler: &[BolumRaporu]) -> Vec<Sapma> {
    let uygun: Vec<(usize, &BolumRaporu)> = bolumler
        .iter()
        .enumerate()
        .filter(|(_, b)| b.olcum.kelime >= EN_AZ_BOLUM_KELIME)
        .collect();
    let mut v = Vec::new();
    // Anlatıcı ve zaman: çoğunluktan ayrılan bölüm. İki bölüm farklıysa
    // hangisinin saptığı belli olmaz; ikincisi gösterilir.
    for (olcu, al) in AD_OLCULERI {
        let d: Vec<(usize, &'static str)> = uygun
            .iter()
            .filter_map(|&(i, b)| Some((i, al(b)?)))
            .collect();
        let kac = |x: &str| d.iter().filter(|(_, y)| *y == x).count();
        let olagan = d
            .iter()
            .map(|x| x.1)
            .find(|x| kac(x) * 2 > d.len() || d.len() == 2);
        if let Some(olagan) = olagan {
            v.extend(
                d.iter()
                    .filter(|(_, x)| *x != olagan)
                    .map(|&(bolum, x)| Sapma {
                        bolum,
                        olcu,
                        deger: x.to_owned(),
                        olagan: olagan.to_owned(),
                    }),
            );
        }
    }
    for &(olcu, en_az, al) in OLCULER {
        let d: Vec<(usize, f64)> = uygun
            .iter()
            .filter_map(|&(i, b)| Some((i, al(b)?)))
            .collect();
        if d.len() < 3 {
            continue;
        }
        let orta = ortanca(d.iter().map(|x| x.1).collect());
        let yayilim = ortanca(d.iter().map(|x| (x.1 - orta).abs()).collect());
        let esik = en_az.max(yayilim * 3.0);
        v.extend(
            d.iter()
                .filter(|x| (x.1 - orta).abs() >= esik)
                .map(|&(bolum, x)| Sapma {
                    bolum,
                    olcu,
                    deger: turkce(x),
                    olagan: turkce(orta),
                }),
        );
    }
    v.sort_by_key(|s| s.bolum);
    v
}

/// "12,5"; tam sayıda kesir yazılmaz.
fn turkce(x: f64) -> String {
    yuvarla(x).to_string().replace('.', ",")
}

/// Bölümleri editör gözüyle değerlendirir. `kisiler`, ad dizinindeki kişilerdir
/// (boşsa kişi özellikleri aranmaz).
pub fn degerlendir(
    sozluk: &Sozluk,
    girdiler: &[BolumGirdisi],
    kisiler: &[String],
    okur: Okur,
) -> Result<EditorRaporu, Hata> {
    let bolumler: Vec<Bolum> = girdiler.iter().map(|g| Bolum::yeni(&g.metin)).collect();
    let raporlar: Vec<BolumRaporu> = bolumler
        .iter()
        .zip(girdiler)
        .map(|(b, g)| b.rapor(&g.baslik, okur.olcut().cumle))
        .collect();
    Ok(EditorRaporu {
        ozellikler: kisi_ozellikleri(&bolumler, kisiler),
        kelimeler: yabanci_kelimeler(sozluk, &bolumler, okur)?,
        sapmalar: sapmalar(&raporlar),
        bolumler: raporlar,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rapor(metin: &str) -> BolumRaporu {
        Bolum::yeni(metin).rapor("", 25)
    }

    #[test]
    fn devrik_cumleler() {
        let r = rapor(
            "Geldi Ali eve. Bir daha dönmedi köyüne. Güzeldi bahçe. Çok seviyordu annesini. \
             Kapıyı açtı usulca. Yürüdü karanlığa doğru. Bekliyordu onu yıllardır.",
        );
        assert_eq!(r.devrik.len(), 7, "{:?}", r.devrik);
        assert_eq!(r.devrik[0].metin, "Geldi Ali eve.");
        // Kurallı cümleler, "ki"li ve "de"li yapılar, konuşma içindeki devrik cümle.
        let r = rapor(
            "Ali eve geldi. Bir daha köyüne dönmedi. Bahçe güzeldi. O kadar utangaçtı ki \
             kimseyle konuşmazdı. Annesini çok seviyordu. Kapıyı usulca açtı.\n\
             — Geldi mi baban, dedi annesi.",
        );
        assert!(r.devrik.is_empty(), "{:?}", r.devrik);
    }

    #[test]
    fn kip_tutarsizligi() {
        let r = rapor(
            "Ali kapıyı açtı ve içeri giriyor. Hava soğuktu. Kapıyı kapattı. Sobayı yaktı. \
             Ellerini ısıttı. Camdan bakıyor. Sonra yatağına uzandı. Uyudu.",
        );
        assert_eq!(r.zaman, Some("geçmiş (-di)"));
        assert_eq!(r.anlatici, Some("üçüncü"));
        let k: Vec<&str> = r.kip.iter().map(|i| i.metin.as_str()).collect();
        assert_eq!(k.len(), 2, "{:?}", r.kip);
        assert!(k[0].starts_with("Ali kapıyı açtı") && k[1].starts_with("Camdan bakıyor"));
        // Tutarlı anlatı ve ortak ekli yüklemler ("bakıyor, gülüyordu") işaretlenmez.
        let r = rapor(
            "Ali kapıyı açtı ve içeri girdi. Hava soğuktu. Kapıyı kapattı. Sobayı yaktı. \
             Camdan bakıyor, gülüyordu. Sonra yatağına uzandı. Uyudu.",
        );
        assert!(r.kip.is_empty(), "{:?}", r.kip);
    }

    #[test]
    fn yarim_kalanlar() {
        for (metin, parca) in [
            ("“Gel buraya, dedi annesi. Ayşe koştu.", "tırnak"),
            (
                "Kapıyı açtı ve içeri girdi (kimse yoktu. Sonra çıktı.",
                "ayraç",
            ),
            (
                "Akşam olunca bütün köy halkı meydanda toplandı ve hep birlikte",
                "",
            ),
            ("Çocuk eve geldi ve.", ""),
            ("Bu bölümü sonra yaz TODO buraya kavga sahnesi.", ""),
        ] {
            let r = rapor(metin);
            assert_eq!(r.yarim.len(), 1, "{metin}: {:?}", r.yarim);
            assert!(
                r.yarim[0].neden.to_lowercase().contains(parca),
                "{:?}",
                r.yarim
            );
        }
        let r = rapor("“Gel buraya,” dedi annesi. Ayşe (küçük kız) koştu. Sonra durdu.");
        assert!(r.yarim.is_empty(), "{:?}", r.yarim);
    }

    #[test]
    fn kisi_ozelligi_celiskisi() {
        let bolumler = [
            Bolum::yeni("Ayşe'nin mavi gözleri parladı. Ali on iki yaşındaydı."),
            Bolum::yeni("Ayşe'nin yeşil gözleri doldu. Ali on yaşındaydı."),
        ];
        let o = kisi_ozellikleri(&bolumler, &["Ayşe".into(), "Ali".into()]);
        assert!(o.iter().any(|x| x.kisi == "Ayşe" && x.celiski));
        assert!(o.iter().any(|x| x.kisi == "Ali" && x.celiski));
        // Tek değer çelişki değildir.
        let o = kisi_ozellikleri(&bolumler[..1], &["Ayşe".into()]);
        assert!(o.iter().all(|x| !x.celiski));
        // Yaklaşık anlatım ("iki üç yaşında") yaş sayılmaz, toplanıp çelişki üretmez.
        let yaklasik = [
            Bolum::yeni("Ali iki üç yaşındaydı."),
            Bolum::yeni("Ali dört yaşındaydı."),
        ];
        let o = kisi_ozellikleri(&yaklasik, &["Ali".into()]);
        assert!(o.iter().all(|x| !x.celiski));
        assert!(o.iter().flat_map(|x| &x.gecisler).all(|g| g.deger != "5"));
    }
}
