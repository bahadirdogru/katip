//! Metin istatistiği (`sozluk_metin_istatistigi`): kelime, harf, farklı kavram,
//! deyim ve atasözü sayıları.
//!
//! Deyimler metinde çekimlenerek geçer ("göz atmak" → "göz attılar", "gözünü
//! açmak" → "gözümü açtım"). Bu yüzden her söz bir kalıba çevrilir: son sözcük
//! köküyle, öncekiler yazılışıyla ya da aynı kök, hâl ve iyelikle eşleşir.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use katip_sozluk::{metin, Hata, Soz, SozTipi, Sozluk};
use serde::Serialize;

use super::sayim::kelimeler;
use super::tutarlilik::{yazim_tutarliligi, YazimGrubu};
use super::uslup::{uslup, Aralik, Konumlar, Uslup};
use super::{cok_uzun, kesme_mi, kucuk, motor};

/// Söz başına dönen en çok farklı yazılış.
const EN_COK_BICIM: usize = 5;
/// Bu kadar ya da daha az sözcüklü atasözleri yalnızca birebir eşleşir.
const KISA_ATASOZU: usize = 3;
/// Deyimin sözcükleri arasına girebilen sözcükler ("göz bile atmadı").
const ARAYA_GIREN: &[&str] = &[
    "de", "da", "bile", "mi", "mı", "mu", "mü", "hiç", "çok", "pek",
];

/// Bu kadar ya da daha az geçen kök (alt yazı derleminde, tüm çekimleriyle) nadirdir.
const NADIR_SINIRI: u64 = 400;
const EN_COK_NADIR: usize = 60;
/// Bulunan sözün türü. Veritabanı "yardım etmek" gibi yardımcı fiille kurulan
/// sıradan birleşik fiilleri de deyim sayar; bunlar ayrılır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SozTuru {
    Deyim,
    BirlesikFiil,
    Atasozu,
}

#[derive(Debug, Clone, Serialize)]
pub struct NadirKelime {
    pub kelime: String,
    pub tanim: Option<String>,
    /// Metindeki geçişleri.
    pub gecisler: Vec<Aralik>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KokenPayi {
    pub dil: String,
    /// Bu kökenden farklı kavram sayısı.
    pub adet: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulunanSoz {
    pub soz: Soz,
    pub tur: SozTuru,
    pub gecisler: Vec<Aralik>,
    pub adet: usize,
    /// Metindeki farklı yazılışları.
    pub bicimler: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetinIstatistigi {
    pub kelime: usize,
    pub harf: usize,
    pub kavram: usize,
    pub deyim: usize,
    pub birlesik_fiil: usize,
    pub atasozu: usize,
    pub sozler: Vec<BulunanSoz>,
    /// Az bilinen kelimeler, en nadirden başlayarak.
    pub nadir: Vec<NadirKelime>,
    /// Kavramların köken dağılımı, çoktan aza; kökeni kayıtlı olmayanlar hariç.
    pub kokenler: Vec<KokenPayi>,
    pub uslup: Uslup,
    /// Aynı kelimenin farklı yazılışları (şapka, bitişik/ayrı, kesme, büyük harf).
    pub tutarlilik: Vec<YazimGrubu>,
}

// ---------------------------------------------------------------------------
// Sözcük biçimleri
// ---------------------------------------------------------------------------

/// Sözcüğün bir çözümünün eşleştirmede kullanılan özeti.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Okuma {
    kok: String,
    fiil: bool,
    olumsuz: bool,
    edilgen: bool,
    /// Edilgen dışındaki çatı ekleri ("Caus", "Recip", "Reflex").
    cati: Vec<String>,
    /// Çatı ve olumsuzluk dışında yapım eki var mı?
    turemis: bool,
    iyelik: bool,
    hal: String,
}

#[derive(Debug, Clone)]
struct Bicim {
    /// Küçük harfli, kesmesiz ve şapkasız yazılış.
    yazilis: String,
    okumalar: Vec<Okuma>,
}

fn sade(s: &str) -> String {
    kucuk(s)
        .chars()
        .filter(|&c| !kesme_mi(c))
        .map(|c| match c {
            'â' => 'a',
            'î' => 'i',
            'û' => 'u',
            _ => c,
        })
        .collect()
}

fn bicim(kelime: &str) -> Bicim {
    let yazilis = sade(kelime);
    let mut okumalar: Vec<Okuma> = Vec::new();
    if !cok_uzun(kelime) {
        for p in motor().analyze(kelime) {
            let (_, ekler) = super::cozumle::ayristir(&p.analysis);
            let mut o = Okuma {
                kok: sade(p.display_lemma()),
                fiil: p.primary_pos == akana_core::PrimaryPos::Verb,
                olumsuz: false,
                edilgen: false,
                cati: Vec::new(),
                turemis: false,
                iyelik: false,
                hal: String::new(),
            };
            for ek in ekler {
                match ek.etiket.as_str() {
                    "Neg"
                    | "Unable"
                    | "NegAbil"
                    | "WithoutHavingDoneSo"
                    | "WithoutBeingAbleToHaveDoneSo" => o.olumsuz = true,
                    "Pass" => o.edilgen = true,
                    "Caus" | "Recip" | "Reflex" => o.cati.push(ek.etiket),
                    "P1sg" | "P2sg" | "P3sg" | "P1pl" | "P2pl" | "P3pl" => o.iyelik = true,
                    "Acc" | "Dat" | "Loc" | "Abl" | "Gen" | "Ins" | "Equ" => o.hal = ek.etiket,
                    "Agt" | "Ness" | "With" | "Without" | "Related" | "Become" | "Acquire"
                    | "Dim" | "JustLike" | "Rel" | "Ly" => o.turemis = true,
                    _ => {}
                }
            }
            if !okumalar.contains(&o) {
                okumalar.push(o);
            }
        }
    }
    Bicim { yazilis, okumalar }
}

/// Kalıbın son sözcüğü: fiilde aynı fiilin her çekimi, adda her hâli.
fn son_uyar(kalip: &Bicim, metin: &Bicim) -> bool {
    kalip.yazilis == metin.yazilis
        || kalip.okumalar.iter().any(|k| {
            metin.okumalar.iter().any(|m| {
                k.kok == m.kok
                    && k.fiil == m.fiil
                    && k.turemis == m.turemis
                    && k.cati == m.cati
                    && if k.fiil {
                        // "göz atmak" olumsuz da kullanılır; "göz kırpmamak" olumlu kullanılmaz.
                        (!k.olumsuz || m.olumsuz) && (!k.edilgen || m.edilgen)
                    } else {
                        k.iyelik == m.iyelik && (k.hal.is_empty() || k.hal == m.hal)
                    }
            })
        })
}

/// Kalıbın önceki sözcükleri: aynı yazılış ya da yalnızca iyelik kişisi farklı ad.
fn ic_uyar(kalip: &Bicim, metin: &Bicim) -> bool {
    kalip.yazilis == metin.yazilis
        || kalip.okumalar.iter().any(|k| {
            k.iyelik
                && !k.fiil
                && metin.okumalar.iter().any(|m| {
                    m.iyelik
                        && !m.fiil
                        && k.kok == m.kok
                        && k.hal == m.hal
                        && k.turemis == m.turemis
                })
        })
}

// ---------------------------------------------------------------------------
// Kalıplar
// ---------------------------------------------------------------------------

/// Söz metnindeki parantezli seçenekleri açar: "rafa koymak (veya kaldırmak)"
/// → "rafa koymak", "rafa kaldırmak"; "tepeden tırnağa (kadar)" → parantezsiz
/// ve parantezli. Boşluklu kalıplar ("işi ...-e vurmak") desteklenmez.
fn secenekler(soz: &str) -> Vec<Vec<String>> {
    const EN_COK: usize = 32;
    let soz = soz.trim_end_matches(['.', '…', ' ']);
    if soz.contains("..") || soz.contains(['…', '/', '=', '[', '{', '&']) || soz.starts_with('-')
    {
        return Vec::new();
    }
    let bol = |s: &str| -> Vec<String> {
        s.split(|c: char| !(c.is_alphanumeric() || kesme_mi(c)))
            .map(|p| p.trim_matches(kesme_mi))
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let mut sonuc: Vec<Vec<String>> = vec![Vec::new()];
    let mut kalan = soz;
    while !kalan.is_empty() {
        let (once, parantez, sonra) = match kalan.split_once('(') {
            Some((once, r)) => {
                let Some((ic, sonra)) = r.split_once(')') else {
                    return Vec::new();
                };
                (once, Some(ic), sonra)
            }
            None => (kalan, None, ""),
        };
        let duz = bol(once);
        for s in &mut sonuc {
            s.extend(duz.iter().cloned());
        }
        if let Some(ic) = parantez {
            let mut yeni = Vec::new();
            if let Some(secenek) = ic.trim().strip_prefix("veya ") {
                for parca in secenek.split(" veya ").flat_map(|p| p.split(',')) {
                    let ek = bol(parca);
                    let Some(ilk) = ek.first() else { continue };
                    for s in &sonuc {
                        let mut s = s.clone();
                        s.truncate(degisecek_yer(&s, ilk));
                        s.extend(ek.iter().cloned());
                        yeni.push(s);
                    }
                }
            } else {
                let ek = bol(ic);
                for s in &sonuc {
                    let mut s = s.clone();
                    s.extend(ek.iter().cloned());
                    yeni.push(s);
                }
            }
            sonuc.extend(yeni);
            if sonuc.len() > EN_COK {
                return Vec::new();
            }
        }
        kalan = sonra;
    }
    // Tek sözcüğe inen kalıp her yerde eşleşirdi.
    sonuc.retain(|s| s.len() >= 2);
    sonuc.sort();
    sonuc.dedup();
    sonuc
}

/// "(veya …)" seçeneğinin nereden başlayarak yerine geçeceği: aynı üç harfle
/// başlayan yakın sözcük ("pahalı olmak (veya pahalıya gelmek)"), yoksa son sözcük.
fn degisecek_yer(onceki: &[String], ilk: &str) -> usize {
    let bas = |s: &str| sade(s).chars().take(3).collect::<String>();
    let aranan = bas(ilk);
    let alt = onceki.len().saturating_sub(4);
    (alt..onceki.len())
        .rev()
        .find(|&i| bas(&onceki[i]) == aranan)
        .unwrap_or(onceki.len().saturating_sub(1))
}

struct Kalip {
    soz_id: i64,
    tip: SozTipi,
    /// `Dizin::bicimler` içindeki sıra numaraları.
    sozcukler: Vec<usize>,
}

/// Tüm sözlerin kalıpları; ilk sözcüğün yazılışına ve (iyelikliyse) köküne göre dizinli.
struct Dizin {
    bicimler: Vec<Bicim>,
    kaliplar: Vec<Kalip>,
    ilk: HashMap<String, Vec<usize>>,
}

/// İlk sözcüğün dizin anahtarları: yazılışı ve iyelikli okumalarının kökleri.
fn anahtarlar(b: &Bicim) -> HashSet<String> {
    b.okumalar
        .iter()
        .filter(|o| o.iyelik && !o.fiil)
        .map(|o| format!("+{}", o.kok))
        .chain([b.yazilis.clone()])
        .collect()
}

impl Dizin {
    fn kur(sozler: &[(i64, SozTipi, String)], etkisiz: &HashSet<String>) -> Self {
        let mut d = Dizin {
            bicimler: Vec::new(),
            kaliplar: Vec::new(),
            ilk: HashMap::new(),
        };
        let mut sira: HashMap<String, usize> = HashMap::new();
        for (soz_id, tip, metin) in sozler {
            for secenek in secenekler(metin) {
                // "ne kadar", "bir de" gibi sıradan kalıplar deyim sayısını şişirir.
                if secenek.iter().all(|s| etkisiz.contains(&kucuk(s))) {
                    continue;
                }
                let sozcukler: Vec<usize> = secenek
                    .into_iter()
                    .map(|s| {
                        *sira.entry(s).or_insert_with_key(|s| {
                            d.bicimler.push(bicim(s));
                            d.bicimler.len() - 1
                        })
                    })
                    .collect();
                for a in anahtarlar(&d.bicimler[sozcukler[0]]) {
                    d.ilk.entry(a).or_default().push(d.kaliplar.len());
                }
                d.kaliplar.push(Kalip {
                    soz_id: *soz_id,
                    tip: *tip,
                    sozcukler,
                });
            }
        }
        d
    }

    /// Kalıp `bas` konumunda başlıyorsa bittiği konumu (hariç) verir.
    fn esles(&self, k: &Kalip, metin: &[Parca], bicimler: &[Bicim], bas: usize) -> Option<usize> {
        let son = k.sozcukler.len() - 1;
        let birebir = k.tip == SozTipi::Atasozu && k.sozcukler.len() <= KISA_ATASOZU;
        let mut i = bas;
        for (n, &s) in k.sozcukler.iter().enumerate() {
            let kalip = &self.bicimler[s];
            let uyar = |i: usize| -> bool {
                metin.get(i).is_some_and(|p| {
                    let b = &bicimler[p.bicim];
                    // Deyim noktalamayı, atasözü paragraf sonunu aşamaz.
                    let kesik = i > bas
                        && match k.tip {
                            SozTipi::Deyim => p.once != Ayrac::Yok,
                            SozTipi::Atasozu => p.once == Ayrac::Satir,
                        };
                    !kesik
                        && if birebir {
                            kalip.yazilis == b.yazilis
                        } else if n == son {
                            son_uyar(kalip, b)
                        } else {
                            ic_uyar(kalip, b)
                        }
                })
            };
            if !uyar(i) {
                let araya = n > 0
                    && k.tip == SozTipi::Deyim
                    && metin.get(i).is_some_and(|p| {
                        p.once == Ayrac::Yok
                            && ARAYA_GIREN.contains(&bicimler[p.bicim].yazilis.as_str())
                    });
                if !(araya && uyar(i + 1)) {
                    return None;
                }
                i += 1;
            }
            i += 1;
        }
        Some(i)
    }
}

static DIZIN: OnceLock<Dizin> = OnceLock::new();

/// Paylaşılan dizin; veritabanı uygulamayla geldiği için bir kez kurulur.
fn dizin(sozluk: &Sozluk) -> Result<&'static Dizin, Hata> {
    if let Some(d) = DIZIN.get() {
        return Ok(d);
    }
    let sozler = sozluk.soz_metinleri()?;
    let etkisiz = sozluk.etkisiz_kelimeler()?.into_iter().collect();
    Ok(DIZIN.get_or_init(|| Dizin::kur(&sozler, &etkisiz)))
}

// ---------------------------------------------------------------------------
// Metin
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
enum Ayrac {
    Yok,
    Noktalama,
    Satir,
}

/// Metindeki bir sözcük: bayt aralığı, biçimi ve kendinden önceki ayraç.
struct Parca {
    bas: usize,
    son: usize,
    bicim: usize,
    once: Ayrac,
}

fn parcala(metin: &str) -> (Vec<Parca>, Vec<Bicim>) {
    let mut parcalar = Vec::new();
    let mut bicimler = Vec::new();
    let mut sira: HashMap<&str, usize> = HashMap::new();
    let mut onceki_son = 0;
    for ham in metin.split(|c: char| !(c.is_alphanumeric() || kesme_mi(c))) {
        let sozcuk = ham.trim_matches(kesme_mi);
        if sozcuk.is_empty() {
            continue;
        }
        let bas = sozcuk.as_ptr() as usize - metin.as_ptr() as usize;
        let ara = &metin[onceki_son..bas];
        let once = if ara.contains('\n') {
            Ayrac::Satir
        } else if ara.contains(['.', ',', ';', ':', '!', '?', '…', '(', ')']) {
            Ayrac::Noktalama
        } else {
            Ayrac::Yok
        };
        onceki_son = bas + sozcuk.len();
        let bicim = *sira.entry(sozcuk).or_insert_with(|| {
            let duz: String = sozcuk
                .chars()
                .map(|c| if kesme_mi(c) { '\'' } else { c })
                .collect();
            bicimler.push(bicim(&duz));
            bicimler.len() - 1
        });
        parcalar.push(Parca {
            bas,
            son: onceki_son,
            bicim,
            once,
        });
    }
    (parcalar, bicimler)
}

/// Metindeki sözler: (söz kimliği, tip, bayt aralığı), metindeki sırayla.
/// Çakışanlardan uzun olan seçilir; atasözünün içindeki deyim ayrıca sayılmaz.
fn sozleri_bul(dizin: &Dizin, metin: &str) -> Vec<(i64, SozTipi, usize, usize)> {
    let (parcalar, bicimler) = parcala(metin);
    let mut adaylar: Vec<(usize, usize, &Kalip)> = Vec::new();
    for (bas, p) in parcalar.iter().enumerate() {
        let denenecek: HashSet<usize> = anahtarlar(&bicimler[p.bicim])
            .iter()
            .filter_map(|a| dizin.ilk.get(a))
            .flatten()
            .copied()
            .collect();
        for k in denenecek {
            let kalip = &dizin.kaliplar[k];
            if let Some(son) = dizin.esles(kalip, &parcalar, &bicimler, bas) {
                adaylar.push((bas, son, kalip));
            }
        }
    }
    adaylar.sort_by_key(|(bas, son, k)| {
        (
            std::cmp::Reverse(son - bas),
            *bas,
            k.tip != SozTipi::Atasozu,
            k.soz_id,
        )
    });
    let mut dolu = vec![false; parcalar.len()];
    let mut secilen = Vec::new();
    for (bas, son, k) in adaylar {
        if dolu[bas..son].iter().any(|&d| d) {
            continue;
        }
        dolu[bas..son].fill(true);
        secilen.push((k.soz_id, k.tip, parcalar[bas].bas, parcalar[son - 1].son));
    }
    secilen.sort_by_key(|s| s.2);
    secilen
}

// ---------------------------------------------------------------------------
// Kavramlar
// ---------------------------------------------------------------------------

/// Sözcüğün sözlükteki karşılığı ve kökü.
pub(super) struct Kavram {
    /// Yapım ekleriyle kurulan en uzun tanımlı madde ("gözlükçüler" → gözlükçü),
    /// yoksa kök ("kitaplar" → kitap).
    pub(super) ad: String,
    pub(super) kok: String,
    pub(super) ozel: bool,
}

pub(super) fn kavram(sozluk: &Sozluk, kelime: &str) -> Result<Option<Kavram>, Hata> {
    if cok_uzun(kelime) {
        return Ok(None);
    }
    let cozumler = motor().analyze(kelime);
    let Some(p) = cozumler.first() else {
        let k = metin::normalle(kelime);
        return Ok(sozluk.tanimli_mi(&k)?.then(|| Kavram {
            ad: k.clone(),
            kok: k,
            ozel: false,
        }));
    };
    let kok = metin::normalle(p.display_lemma());
    let mut ad = sozluk.tanimli_mi(&kok)?.then(|| kok.clone());
    for aday in turemis_govdeler(&p.analysis) {
        if sozluk.tanimli_mi(&aday)? {
            ad = Some(aday);
        }
    }
    let ozel = matches!(
        p.secondary_pos,
        akana_core::SecondaryPos::ProperNoun | akana_core::SecondaryPos::Abbreviation
    );
    Ok(ad.map(|ad| Kavram { ad, kok, ozel }))
}

/// Sözlükteki kelimelerin alt yazı derlemindeki (OpenSubtitles 2018, yaklaşık
/// 200 milyon kelime) geçişi, tüm çekimleriyle: "kelime\tadet" satırları.
/// FrequencyWords'ün tam listesinden `kok_sikligi_uret` testiyle üretilir
/// (CC BY-SA 4.0). Yabancı filmlerde az geçen "padişah, cami, köy" gibi
/// kelimeler için DerlemTR'deki yazılı kullanımın onda biri alınır.
/// Listede olmayan kelime derlemlerde geçmemiştir.
const KOK_SIKLIGI: &str = include_str!("../../veri/kok_sikligi.tsv");

pub(super) fn kok_sikligi() -> &'static HashMap<&'static str, u64> {
    static HARITA: OnceLock<HashMap<&'static str, u64>> = OnceLock::new();
    HARITA.get_or_init(|| {
        KOK_SIKLIGI
            .lines()
            .filter_map(|s| {
                let (kelime, adet) = s.split_once('\t')?;
                Some((kelime, adet.parse().ok()?))
            })
            .collect()
    })
}

/// Çözümdeki yapım eklerinin kurduğu gövdeler, kısadan uzuna, sözlük
/// biçimiyle (fiiller mastar). Çekim, çatı edilgeni ve fiilimsiler katılmaz.
pub(crate) fn turemis_govdeler(analysis: &str) -> Vec<String> {
    let govdeler = analysis.split_once("] ").map_or(analysis, |(_, k)| k);
    let mut yigin = String::new();
    let mut sonuc = Vec::new();
    for (n, parca) in govdeler.split_inclusive(['+', '|']).enumerate() {
        let parca = parca.trim_end_matches(['+', '|']);
        let (ek, tur) = parca.split_once('→').unwrap_or((parca, ""));
        let (yuzey, etiket) = ek.rsplit_once(':').unwrap_or(("", ek));
        if n > 0 && !yuzey.is_empty() {
            let yapim = matches!(
                etiket,
                "Agt"
                    | "Ness"
                    | "With"
                    | "Without"
                    | "Related"
                    | "Become"
                    | "Acquire"
                    | "Dim"
                    | "Caus"
                    | "Recip"
                    | "Reflex"
                    | "Ly"
            );
            if !yapim {
                break;
            }
        }
        yigin.push_str(yuzey);
        if n == 0 || yuzey.is_empty() {
            continue;
        }
        if tur == "Verb" {
            let kalin = yigin
                .chars()
                .rev()
                .find(|c| "aıoueiöü".contains(*c))
                .is_some_and(|c| "aıou".contains(c));
            sonuc.push(format!("{yigin}{}", if kalin { "mak" } else { "mek" }));
        } else {
            sonuc.push(yigin.clone());
            // Ünlüyle başlayan ekten önce yumuşamış -lik ("güzelliğ-i").
            if let Some(g) = yigin.strip_suffix('ğ') {
                sonuc.push(format!("{g}k"));
            }
        }
    }
    sonuc
}

/// Etkisiz sözcük mü? Fiillerde listede gövde de bulunabilir ("ol" → olmak).
pub(crate) fn etkisiz_mi(etkisiz: &HashSet<String>, kavram: &str) -> bool {
    etkisiz.contains(kavram)
        || kavram
            .strip_suffix("mak")
            .or_else(|| kavram.strip_suffix("mek"))
            .is_some_and(|govde| etkisiz.contains(govde))
}

struct KavramOzeti {
    sayi: usize,
    nadir: Vec<NadirKelime>,
    kokenler: Vec<KokenPayi>,
}

fn kavramlar(
    sozluk: &Sozluk,
    metin: &str,
    etkisiz: &HashSet<String>,
    konumlar: &Konumlar,
) -> Result<KavramOzeti, Hata> {
    let mut yerler: HashMap<&str, Vec<usize>> = HashMap::new();
    for k in kelimeler(metin) {
        let bas = k.as_ptr() as usize - metin.as_ptr() as usize;
        yerler.entry(k).or_default().push(bas);
    }
    // Kavram → kökü, özel ad olup olmadığı ve geçişleri (bayt aralıkları).
    type Kayit = (String, bool, Vec<(usize, usize)>);
    let mut bulunan: HashMap<String, Kayit> = HashMap::new();
    for (ham, baslar) in yerler {
        let kelime: String = ham
            .chars()
            .map(|c| if kesme_mi(c) { '\'' } else { c })
            .collect();
        if etkisiz.contains(&metin::normalle(&kelime)) {
            continue;
        }
        let Some(k) = kavram(sozluk, &kelime)? else {
            continue;
        };
        if etkisiz_mi(etkisiz, &k.ad) {
            continue;
        }
        // Hep büyük harfle yazılan kelime özel ad olabilir; küçüğü görülürse değildir.
        let buyuk = ham.chars().next().is_some_and(char::is_uppercase);
        let e = bulunan
            .entry(k.ad)
            .or_insert_with(|| (k.kok, true, Vec::new()));
        e.1 &= k.ozel || buyuk;
        e.2.extend(baslar.into_iter().map(|b| (b, b + ham.len())));
    }

    let siklik = kok_sikligi();
    let adet = |k: &str| siklik.get(k).copied().unwrap_or(0);
    let mut nadir: Vec<(u64, &String, &Kayit)> = Vec::new();
    let mut diller: HashMap<&'static str, usize> = HashMap::new();
    for (ad, kayit) in &bulunan {
        let (kok, ozel, _) = kayit;
        // Kökü bilinen türemiş kelime ("kitapçık") nadir sayılmaz.
        let n = adet(ad).max(adet(kok));
        if !ozel && n <= NADIR_SINIRI {
            nadir.push((n, ad, kayit));
        }
        let koken = match sozluk.koken(ad)? {
            None if ad != kok => sozluk.koken(kok)?,
            k => k,
        };
        if let Some(dil) = koken.as_deref().and_then(koken_dili) {
            *diller.entry(dil).or_default() += 1;
        }
    }
    nadir.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    nadir.truncate(EN_COK_NADIR);
    let nadir = nadir
        .into_iter()
        .map(|(_, ad, (_, _, yer))| {
            let mut yer = yer.clone();
            yer.sort_unstable();
            Ok(NadirKelime {
                kelime: ad.clone(),
                tanim: sozluk.ilk_tanim(ad)?,
                gecisler: yer.iter().map(|&(b, s)| konumlar.aralik(b, s)).collect(),
            })
        })
        .collect::<Result<_, Hata>>()?;
    let mut kokenler: Vec<KokenPayi> = diller
        .into_iter()
        .map(|(dil, adet)| KokenPayi {
            dil: dil.to_owned(),
            adet,
        })
        .collect();
    kokenler.sort_by(|a, b| b.adet.cmp(&a.adet).then_with(|| a.dil.cmp(&b.dil)));
    Ok(KavramOzeti {
        sayi: bulunan.len(),
        nadir,
        kokenler,
    })
}

/// Köken kaydının dili ("Arapça kitāb" → Arapça); tanınmayan kayıt için `None`.
fn koken_dili(koken: &str) -> Option<&'static str> {
    const DILLER: &[&str] = &[
        "Arapça",
        "Farsça",
        "Fransızca",
        "İtalyanca",
        "İngilizce",
        "Rumca",
        "Türkçe",
        "Almanca",
        "Latince",
        "Rusça",
        "Yunanca",
        "İspanyolca",
        "Ermenice",
        "Bulgarca",
        "Macarca",
        "Moğolca",
        "Japonca",
        "Sırpça",
        "İbranice",
    ];
    let ilk = koken.split_whitespace().next()?;
    DILLER.iter().copied().find(|d| *d == ilk)
}

/// Yardımcı fiille kurulan sıradan birleşik fiil mi ("yardım etmek", "izin vermek")?
fn birlesik_fiil_mi(soz: &Soz) -> bool {
    let sozcukler: Vec<&str> = soz.metin.split_whitespace().collect();
    let [ad, fiil] = sozcukler[..] else {
        return false;
    };
    // "gözden düşmek", "elini vermek": ekli ad deyime işarettir.
    let b = bicim(ad);
    let yalin = b.okumalar.is_empty()
        || b.okumalar
            .iter()
            .any(|o| o.kok == b.yazilis && o.hal.is_empty() && !o.iyelik);
    if !yalin {
        return false;
    }
    // Deyim derlemelerinde de yer alan söz, gerçek deyim sayılır.
    let deyim_kaynagi = soz
        .kaynaklar
        .iter()
        .any(|k| ["katip", "vikisozluk", "deyimler-sql", "atasozu-deyim"].contains(&k.as_str()));
    match fiil {
        "etmek" | "olmak" | "eylemek" | "kılmak" | "edilmek" => true,
        "yapmak" | "vermek" | "almak" | "bulunmak" | "göstermek" | "duymak" => !deyim_kaynagi,
        _ => soz.anlamlar.is_empty() && !deyim_kaynagi,
    }
}

fn soz_turu(soz: &Soz) -> SozTuru {
    match soz.tip {
        SozTipi::Atasozu => SozTuru::Atasozu,
        SozTipi::Deyim if birlesik_fiil_mi(soz) => SozTuru::BirlesikFiil,
        SozTipi::Deyim => SozTuru::Deyim,
    }
}

/// Metnin istatistiğini sözlük veritabanına göre çıkarır. İlk çağrıda söz ve
/// sıklık dizinleri kurulur; arayüz iş parçacığında çağrılmamalıdır.
pub fn metin_istatistigi(sozluk: &Sozluk, metin: &str) -> Result<MetinIstatistigi, Hata> {
    let konumlar = Konumlar::yeni(metin);
    let etkisiz: HashSet<String> = sozluk.etkisiz_kelimeler()?.into_iter().collect();

    let mut sozler: Vec<BulunanSoz> = Vec::new();
    let mut sira: HashMap<i64, usize> = HashMap::new();
    for (id, _, bas, son) in sozleri_bul(dizin(sozluk)?, metin) {
        let i = match sira.get(&id) {
            Some(&i) => i,
            None => {
                let Some(soz) = sozluk.soz(id)? else { continue };
                sozler.push(BulunanSoz {
                    tur: soz_turu(&soz),
                    soz,
                    gecisler: Vec::new(),
                    adet: 0,
                    bicimler: Vec::new(),
                });
                sira.insert(id, sozler.len() - 1);
                sozler.len() - 1
            }
        };
        let s = &mut sozler[i];
        s.adet += 1;
        s.gecisler.push(konumlar.aralik(bas, son));
        let yazilis = metin[bas..son].to_owned();
        if s.bicimler.len() < EN_COK_BICIM && !s.bicimler.contains(&yazilis) {
            s.bicimler.push(yazilis);
        }
    }
    sozler.sort_by_key(|s| std::cmp::Reverse(s.adet));
    let say = |tur| -> usize { sozler.iter().filter(|s| s.tur == tur).map(|s| s.adet).sum() };
    let kavramlar = kavramlar(sozluk, metin, &etkisiz, &konumlar)?;

    Ok(MetinIstatistigi {
        kelime: metin
            .split_whitespace()
            .filter(|p| p.chars().any(char::is_alphanumeric))
            .count(),
        harf: metin.chars().filter(|c| c.is_alphabetic()).count(),
        kavram: kavramlar.sayi,
        deyim: say(SozTuru::Deyim),
        birlesik_fiil: say(SozTuru::BirlesikFiil),
        atasozu: say(SozTuru::Atasozu),
        sozler,
        nadir: kavramlar.nadir,
        kokenler: kavramlar.kokenler,
        uslup: uslup(metin, &etkisiz, &konumlar),
        tutarlilik: yazim_tutarliligi(metin, &konumlar),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `veri/kok_sikligi.tsv` dosyasını yeniden üretir. `KATIP_SIKLIK`,
    /// FrequencyWords 2018 `tr_full.txt` dosyasının yoludur.
    #[test]
    #[ignore = "veri dosyası üretir"]
    fn kok_sikligi_uret() {
        let tam = std::fs::read_to_string(std::env::var("KATIP_SIKLIK").unwrap()).unwrap();
        let sozluk = Sozluk::ac(crate::sozluk::depo_yolu()).unwrap();
        let derlem = sozluk.derlem_adetleri().unwrap();
        // [alt yazı, yazılı derlem]
        let mut toplam: std::collections::BTreeMap<String, [u64; 2]> = Default::default();
        let altyazi = tam
            .lines()
            .filter_map(|s| s.rsplit_once(' '))
            .map(|(k, a)| (0, k, a.parse().unwrap()));
        let derlem = derlem.iter().map(|(k, a)| (1, k.as_str(), *a));
        for (n, kelime, adet) in altyazi.chain(derlem) {
            // Bir iki kez geçenlerin çoğu yazım hatasıdır.
            if adet < 3 || cok_uzun(kelime) {
                continue;
            }
            // Kelimenin kendisi, kökü ve aradaki türemiş gövdeler.
            let mut adlar = vec![metin::normalle(kelime)];
            if let Some(p) = motor().analyze(kelime).first() {
                adlar.push(metin::normalle(p.display_lemma()));
                adlar.extend(turemis_govdeler(&p.analysis));
            }
            adlar.sort_unstable();
            adlar.dedup();
            for ad in adlar {
                toplam.entry(ad).or_default()[n] += adet;
            }
        }
        let mut cikti = String::new();
        for (ad, [altyazi, derlem]) in toplam {
            let adet = altyazi.max(derlem / 10);
            if sozluk.tanimli_mi(&ad).unwrap() {
                cikti += &format!("{ad}\t{adet}\n");
            }
        }
        let yol = concat!(env!("CARGO_MANIFEST_DIR"), "/veri/kok_sikligi.tsv");
        std::fs::write(yol, cikti).unwrap();
    }

    fn sozluk() -> Option<Sozluk> {
        let yol = crate::sozluk::depo_yolu();
        yol.is_file().then(|| Sozluk::ac(&yol).unwrap())
    }

    fn bul(s: &Sozluk, metin: &str) -> Vec<String> {
        let i = metin_istatistigi(s, metin).unwrap();
        i.sozler.into_iter().map(|b| b.soz.metin).collect()
    }

    #[test]
    fn parantezli_secenekler() {
        let ac = |s: &str| -> Vec<String> { secenekler(s).iter().map(|s| s.join(" ")).collect() };
        assert_eq!(
            ac("rafa koymak (veya kaldırmak)"),
            ["rafa kaldırmak", "rafa koymak"]
        );
        assert_eq!(
            ac("astarı yüzünden pahalı olmak (veya pahalıya gelmek)"),
            [
                "astarı yüzünden pahalı olmak",
                "astarı yüzünden pahalıya gelmek"
            ]
        );
        assert_eq!(
            ac("tepeden tırnağa (kadar)"),
            ["tepeden tırnağa", "tepeden tırnağa kadar"]
        );
        assert!(ac("işi ...-e vurmak").is_empty());
        assert!(ac("-e gelince").is_empty());
        assert!(ac("yetiş! (veya yetişin!)").is_empty());
    }

    #[test]
    fn kelime_ve_harf() {
        let Some(s) = sozluk() else { return };
        let i = metin_istatistigi(&s, "Ali'nin 3 kitabı – 1990'larda!\nÇok iyi…").unwrap();
        assert_eq!((i.kelime, i.harf), (6, 6 + 6 + 5 + 3 + 3));
        let i = metin_istatistigi(&s, " … ").unwrap();
        assert_eq!(
            (i.kelime, i.harf, i.kavram, i.deyim, i.atasozu),
            (0, 0, 0, 0, 0)
        );
    }

    #[test]
    fn kavramlar_kokte_birlesir() {
        let Some(s) = sozluk() else { return };
        let say = |m: &str| metin_istatistigi(&s, m).unwrap().kavram;
        assert_eq!(say("Kitap, kitaplar ve kitabın; bu bir KİTAP."), 1);
        assert_eq!(say("gözlük gözlükçü gözlükçüler"), 2);
        assert_eq!(say("zxqwvbn"), 0);
    }

    #[test]
    fn cekimli_deyimler() {
        let Some(s) = sozluk() else { return };
        for (metin, deyim) in [
            ("Kitaba göz attılar.", "göz atmak"),
            ("Dosyaya göz bile atmadı.", "göz atmak"),
            ("Sonunda gözümü açtım.", "gözünü (veya gözlerini) açmak"),
            ("Tasarıyı rafa kaldırdılar.", "rafa kaldırmak"),
        ] {
            let b = bul(&s, metin);
            assert!(b.iter().any(|x| x.starts_with(deyim)), "{metin}: {b:?}");
        }
        assert!(bul(&s, "Ne kadar güzel, bir de bu var.").is_empty());
        // Cümle sınırı aşılmaz, hâl farkı eşleşmez.
        for metin in ["Bu bir göz. Attı onu.", "Gözü attı."] {
            let b = bul(&s, metin);
            assert!(!b.iter().any(|x| x == "göz atmak"), "{metin}: {b:?}");
        }
    }

    #[test]
    fn atasozu_icindeki_deyim_ayri_sayilmaz() {
        let Some(s) = sozluk() else { return };
        let metin = "Dedem hep “Damlaya damlaya göl olur” derdi. Damlaya damlaya göl olur!";
        let i = metin_istatistigi(&s, metin).unwrap();
        assert_eq!((i.deyim, i.atasozu), (0, 2), "{:?}", i.sozler);
        assert_eq!((i.sozler.len(), i.sozler[0].adet), (1, 2));
        assert_eq!(i.sozler[0].bicimler, ["Damlaya damlaya göl olur"]);
    }

    #[test]
    fn birlesik_fiil_deyimden_ayrilir() {
        let Some(s) = sozluk() else { return };
        let i =
            metin_istatistigi(&s, "Ona yardım etti. Kitaba göz attı. Baltayı taşa vurdu.").unwrap();
        assert_eq!((i.deyim, i.birlesik_fiil), (2, 1), "{:?}", i.sozler);
    }

    #[test]
    fn nadir_kelime_ve_koken() {
        let Some(s) = sozluk() else { return };
        let i =
            metin_istatistigi(&s, "Kitabı okurken istihza ile güldü, pencereye baktı.").unwrap();
        let n: Vec<&str> = i.nadir.iter().map(|n| n.kelime.as_str()).collect();
        assert_eq!(n, ["istihza"]);
        assert!(i.nadir[0].tanim.is_some() && i.nadir[0].gecisler.len() == 1);
        assert!(
            i.kokenler.iter().any(|k| k.dil == "Arapça" && k.adet >= 2),
            "{:?}",
            i.kokenler
        );
    }

    #[test]
    fn buyuk_metin_makul_surede() {
        let Some(s) = sozluk() else { return };
        let metin =
            "Kitaba göz attı ve çocuklar bahçede koşarken annesi yemek yaptı. ".repeat(10_000);
        let basla = std::time::Instant::now();
        let i = metin_istatistigi(&s, &metin).unwrap();
        let sure = basla.elapsed();
        assert_eq!(i.kelime, 100_000);
        assert!(i.deyim >= 10_000);
        assert!(sure.as_secs() < 30, "çok yavaş: {sure:?}");
    }
}
