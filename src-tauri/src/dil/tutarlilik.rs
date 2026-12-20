//! Yazım tutarlılığı: aynı kelimenin metinde birden çok yazımla geçtiği
//! gruplar. Yalnızca yanlış alarmı düşük dört tür aranır:
//!
//! - şapka: "hâlâ" / "hala", "Dîvan" / "Divan";
//! - bitişik/ayrı/kısa çizgili yazım: "birşey" / "bir şey", "Kubbe-altı";
//! - özel adın kesmesiz ekli yazımı: "Ali'nin" varken "Alinin";
//! - cümle ortasında hem büyük hem küçük harfle yazılış: "Paşa" / "paşa".
//!
//! Metin tek geçişte sözcüklere ayrılır; motor yalnızca aday sözcüklerde
//! çalışır. Konumlar arayüz için UTF-16 birimiyle verilir.

use std::collections::{HashMap, HashSet};

use akana_core::SecondaryPos;
use serde::Serialize;

use super::sayim::kelimeler;
use super::uslup::{Aralik, Konumlar};
use super::{cok_uzun, kesme_mi, kucuk, motor};

/// Dönen en çok grup sayısı.
const EN_COK_GRUP: usize = 60;
/// Büyük/küçük harf grubunda her iki biçimin cümle ortasındaki en az geçişi.
const EN_AZ_HARF: usize = 2;
/// Ayrı yazılan ikinci parça bitişik biçimden bu kadar harf eksik ya da
/// fazla olabilir ("Kubbe altında" ~ "Kubbealtı").
const EN_COK_EK_FARKI: usize = 5;
/// Ayrı yazılışı bitişik biçimle karşılaştırılmayan sözcükler: bağlaç ve soru
/// ekleri ayrı yazılınca başka kelime olur ("ben de" / "bende", "o da" / "oda").
const AYRI_YAZILAN: &[&str] = &[
    "da", "de", "ta", "te", "ki", "mi", "mı", "mu", "mü", "ise", "ile", "ya",
];
/// Şapkasız yazılışı ayrı bir kelime olan yaygın kelimeler (şapkasız, küçük
/// harfle). Sözlük bunu ayırt etmeye yetmez: "rüzgar", "birşey" gibi yazım
/// çeşitleri de ayrı madde olarak kayıtlıdır.
const SAPKA_ANLAM_FARKI: &[&str] = &[
    "hala", "kar", "alem", "adet", "aşık", "hakim", "katip", "ama", "şura", "dahi", "yar", "alim",
    "hal", "ala", "kadir", "vakıf", "rahim", "ali", "ilahi", "hasıl", "vakıa", "aciz",
];
/// Ayrı yazılışı da doğru olan, anlamı farklı birleşikler (bitişik, küçük harfle).
const BITISIK_ANLAM_FARKI: &[&str] = &["bugün", "yeraltı", "yerüstü", "birden", "birlikte"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TutarlilikTuru {
    /// Şapkalı ve şapkasız yazılış.
    Sapka,
    /// Bitişik, ayrı ya da kısa çizgili yazılış.
    Bitisik,
    /// Özel adın kesmeli ve kesmesiz ekli yazılışı.
    Kesme,
    /// Cümle ortasında büyük ve küçük harfle yazılış.
    BuyukHarf,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YazimBicimi {
    /// Bu biçimin metinde en sık geçen yazılışı.
    pub yazilis: String,
    pub adet: usize,
    /// Grubun en sık biçimi mi?
    pub baskin: bool,
    pub gecisler: Vec<Aralik>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YazimGrubu {
    pub tur: TutarlilikTuru,
    /// Biçimler ayrı kelimeler de olabilecekse açıklama.
    pub not: Option<&'static str>,
    /// Çoktan aza.
    pub bicimler: Vec<YazimBicimi>,
}

/// Metindeki bir sözcük ve kendinden önceki ayraç.
struct Soz<'a> {
    metin: &'a str,
    bas: usize,
    son: usize,
    /// Önceki sözcükle arasındaki metin; satır sonlarını da içerir, böylece
    /// ayrı satırlardaki sözcükler ayrı yazılış sayılmaz.
    once: &'a str,
    /// Cümle ortasında mı? Satır, cümle ya da alıntı başı ve başlık satırı değil.
    orta: bool,
}

/// Küçük harfli, kesmesiz yazılış.
fn yalin(s: &str) -> String {
    kucuk(s).chars().filter(|&c| !kesme_mi(c)).collect()
}

fn sapkasiz(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'â' => 'a',
            'î' => 'i',
            'û' => 'u',
            _ => c,
        })
        .collect()
}

fn sapkali_mi(c: char) -> bool {
    matches!(c, 'â' | 'î' | 'û' | 'Â' | 'Î' | 'Û')
}

/// Baş harfi büyük, en az bir küçük harfi olan sözcük ("Paşa"; "PAŞA" değil).
fn bas_harfi_buyuk(s: &str) -> bool {
    let mut c = s.chars();
    c.next().is_some_and(char::is_uppercase) && c.any(char::is_lowercase)
}

fn sozcukler(metin: &str) -> Vec<Soz<'_>> {
    let mut sonuc: Vec<Soz> = Vec::new();
    let mut onceki = 0;
    for satir in metin.split('\n') {
        let parcalar: Vec<&str> = kelimeler(satir).collect();
        // Başlık satırında ("# Pembe İncili Kaftan") büyük harf cümle ortası sayılmaz.
        let baslik =
            satir.trim_start().starts_with('#') || super::uslup::baslik_gibi(satir, parcalar.len());
        for (i, p) in parcalar.into_iter().enumerate() {
            let bas = p.as_ptr() as usize - metin.as_ptr() as usize;
            let once = &metin[onceki..bas];
            let orta = !baslik
                && i > 0
                && once
                    .chars()
                    .all(|c| (c.is_whitespace() && c != '\n') || c == ',' || c == ';');
            onceki = bas + p.len();
            sonuc.push(Soz {
                metin: p,
                bas,
                son: onceki,
                once,
                orta,
            });
        }
    }
    sonuc
}

/// Bir grubun geçişleri: (biçim anahtarı, sözcüğün metni, bayt aralığı).
type Gecis<'a> = (String, &'a str, usize, usize);

/// Geçişleri biçimlere ayırıp grubu kurar; tek biçimli grup için `None`.
fn grup(
    tur: TutarlilikTuru,
    not: Option<&'static str>,
    gecisler: Vec<Gecis>,
    k: &Konumlar,
) -> Option<YazimGrubu> {
    let mut sira: HashMap<String, usize> = HashMap::new();
    // Biçim başına: yazılış sayıları ve bayt aralıkları.
    type Toplanan<'a> = (Vec<(&'a str, usize)>, Vec<(usize, usize)>);
    let mut bicimler: Vec<Toplanan> = Vec::new();
    for (anahtar, yazilis, bas, son) in gecisler {
        let i = *sira.entry(anahtar).or_insert_with(|| {
            bicimler.push((Vec::new(), Vec::new()));
            bicimler.len() - 1
        });
        let (yazilislar, yerler) = &mut bicimler[i];
        match yazilislar.iter_mut().find(|(y, _)| *y == yazilis) {
            Some((_, n)) => *n += 1,
            None => yazilislar.push((yazilis, 1)),
        }
        yerler.push((bas, son));
    }
    if bicimler.len() < 2 {
        return None;
    }
    let mut bicimler: Vec<YazimBicimi> = bicimler
        .into_iter()
        .map(|(yazilislar, mut yerler)| {
            yerler.sort_unstable();
            yerler.dedup();
            let mut en = yazilislar[0];
            for &(y, n) in &yazilislar {
                if n > en.1 {
                    en = (y, n);
                }
            }
            YazimBicimi {
                yazilis: en.0.to_owned(),
                adet: yerler.len(),
                baskin: false,
                gecisler: yerler.iter().map(|&(b, s)| k.aralik(b, s)).collect(),
            }
        })
        .collect();
    // Eşitlikte metinde önce geçen baskındır.
    bicimler.sort_by_key(|b| (std::cmp::Reverse(b.adet), b.gecisler[0].bas));
    bicimler[0].baskin = true;
    Some(YazimGrubu { tur, not, bicimler })
}

/// Kelimenin en olası çözümünün kökü (küçük harfle); bilinmeyen kelimede `None`.
fn kok(kelime: &str) -> Option<String> {
    if cok_uzun(kelime) {
        return None;
    }
    let duz: String = kelime
        .chars()
        .map(|c| if kesme_mi(c) { '\'' } else { c })
        .collect();
    motor()
        .analyze(&duz)
        .first()
        .map(|p| kucuk(p.display_lemma()))
}

/// Birleşim-bul: düğümler sözcüklerin farklı yazılışlarıdır.
struct Birlesim(Vec<usize>);

impl Birlesim {
    fn bul(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn birlestir(&mut self, a: usize, b: usize) {
        let (a, b) = (self.bul(a), self.bul(b));
        if a != b {
            self.0[a.max(b)] = a.min(b);
        }
    }
}

// ---------------------------------------------------------------------------
// Şapka
// ---------------------------------------------------------------------------

/// Şapkalı sözcüklerle şapkasız karşılıkları. Aynı şapkasız yazılış ya da aynı
/// kök bir grup kurar; biçim, şapkalı harflerin yerleridir. Çözümleyici kökü
/// şapkasıyla verir ("katibi" → kâtip, "rüzgar" → rüzgâr); kökleri ayrılan
/// sözcükler ("halam": hala, "hâlâ") yalnızca yazılışları aynıysa birleşir.
fn sapka(s: &[Soz], k: &Konumlar) -> Vec<YazimGrubu> {
    // Şapkalı yazılışların şapkasız biçimleri ve kökleri.
    let mut yazilis_anahtari: HashSet<String> = HashSet::new();
    let mut kok_anahtari: HashSet<String> = HashSet::new();
    let mut kokler: HashMap<&str, Option<String>> = HashMap::new();
    for soz in s {
        if !soz.metin.chars().any(sapkali_mi) {
            continue;
        }
        yazilis_anahtari.insert(sapkasiz(&yalin(soz.metin)));
        let kok = kokler.entry(soz.metin).or_insert_with(|| kok(soz.metin));
        if let Some(kok) = kok {
            kok_anahtari.insert(kok.clone());
        }
    }
    if yazilis_anahtari.is_empty() {
        return Vec::new();
    }
    // Köklerin ilk üç harfi: çözümleyici yalnızca bunlarla başlayan sözcüklerde
    // çalışır. Tam kök denetlenmez, gövde yumuşayabilir ("kâtip" → "katibi").
    let ilk_uc = |s: &str| -> String { s.chars().take(3).collect() };
    let kok_onekleri: HashSet<String> = kok_anahtari.iter().map(|k| ilk_uc(&sapkasiz(k))).collect();

    // Aday sözcükler (farklı yazılışlarıyla) ve anahtarları.
    let mut dugumler: Vec<String> = Vec::new();
    let mut dugum_sirasi: HashMap<String, usize> = HashMap::new();
    let mut uyeler: Vec<(usize, usize)> = Vec::new(); // (sözcük, düğüm)
    let mut anahtar_dugumu: HashMap<String, usize> = HashMap::new();
    let mut anahtarlar: Vec<(String, usize)> = Vec::new();
    for (i, soz) in s.iter().enumerate() {
        let duz = yalin(soz.metin);
        let sade = sapkasiz(&duz);
        let mut adaylar: Vec<String> = Vec::new();
        if yazilis_anahtari.contains(&sade) {
            adaylar.push(format!("={sade}"));
        }
        // Kökü şapkalı bir kelimeninkiyle aynı olabilir mi?
        if kok_onekleri.contains(&ilk_uc(&sade)) {
            let kok = kokler.entry(soz.metin).or_insert_with(|| kok(soz.metin));
            if let Some(kok) = kok {
                if kok_anahtari.contains(kok.as_str()) {
                    adaylar.push(format!("+{kok}"));
                }
            }
        }
        if adaylar.is_empty() {
            continue;
        }
        let dugum = *dugum_sirasi.entry(duz.clone()).or_insert_with(|| {
            dugumler.push(duz);
            dugumler.len() - 1
        });
        uyeler.push((i, dugum));
        for a in adaylar {
            anahtarlar.push((a.clone(), dugum));
            anahtar_dugumu.entry(a).or_insert(dugum);
        }
    }
    let mut birlesim = Birlesim((0..dugumler.len()).collect());
    for (a, dugum) in &anahtarlar {
        birlesim.birlestir(anahtar_dugumu[a], *dugum);
    }

    let mut gruplar: HashMap<usize, Vec<Gecis>> = HashMap::new();
    for (i, dugum) in uyeler {
        let soz = &s[i];
        // Biçim: şapkalı harflerin konumları ("hâlâ" → 1,3).
        let bicim: String = dugumler[dugum]
            .chars()
            .enumerate()
            .filter(|(_, c)| sapkali_mi(*c))
            .map(|(n, _)| format!("{n},"))
            .collect();
        gruplar
            .entry(birlesim.bul(dugum))
            .or_default()
            .push((bicim, soz.metin, soz.bas, soz.son));
    }
    let mut sonuc = Vec::new();
    for (kok_dugum, gecisler) in gruplar {
        // Ayrı kelimeler: bilinen çiftler ya da sonda -î / iyelik -i ("resmî" / "resmi").
        let yazilislar: HashSet<&str> = gecisler.iter().map(|g| g.1).collect();
        let sade: HashSet<String> = yazilislar
            .iter()
            .map(|y| sapkasiz(&yalin(y)))
            .chain([sapkasiz(&dugumler[kok_dugum])])
            .collect();
        let bilinen = sade.iter().any(|y| SAPKA_ANLAM_FARKI.contains(&y.as_str()));
        let son_i = yazilislar.iter().any(|y| yalin(y).ends_with('î'))
            && yazilislar.iter().any(|y| yalin(y).ends_with('i'));
        let not = (bilinen || son_i).then_some("Ayrı kelimeler olabilir (anlam farkı).");
        sonuc.extend(grup(TutarlilikTuru::Sapka, not, gecisler, k));
    }
    sonuc
}

// ---------------------------------------------------------------------------
// Bitişik / ayrı / kısa çizgili
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ayri {
    Bosluk,
    Cizgi,
}

/// İki sözcük arasındaki ayraç: yalnızca boşluk ya da tek kısa çizgi.
fn ayrac(once: &str) -> Option<Ayri> {
    if once == "-" {
        Some(Ayri::Cizgi)
    } else if !once.is_empty() && once.chars().all(|c| c == ' ' || c == '\t' || c == '\u{a0}') {
        Some(Ayri::Bosluk)
    } else {
        None
    }
}

/// Ayrı yazılmış iki sözcüğün birleşimi metinde tek sözcük olarak da geçiyorsa
/// grup kurar. Ek farkı hoş görülür: "Kubbe altında" ~ "Kubbealtı".
fn bitisik<'a>(metin: &'a str, s: &[Soz<'a>], k: &Konumlar) -> Vec<YazimGrubu> {
    let sade: Vec<String> = s.iter().map(|x| sapkasiz(&yalin(x.metin))).collect();
    let mut tekler: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, x) in sade.iter().enumerate() {
        tekler.entry(x.as_str()).or_default().push(i);
    }
    let mut sirali: Vec<&str> = tekler.keys().copied().collect();
    sirali.sort_unstable();

    // Düğümler: ayrı yazılışlar ("bir şey") ve tek sözcükler; eşleşenler birleşir.
    let mut dugum: HashMap<String, usize> = HashMap::new();
    let mut yeni = |a: String| -> usize {
        let n = dugum.len();
        *dugum.entry(a).or_insert(n)
    };
    let mut ciftler: Vec<(usize, Ayri, usize)> = Vec::new(); // (ilk sözcük, ayraç, düğüm)
    let mut tek_dugum: HashMap<&str, usize> = HashMap::new();
    let mut kenarlar: Vec<(usize, usize)> = Vec::new();
    for i in 1..s.len() {
        let Some(ayri) = ayrac(s[i].once) else {
            continue;
        };
        let (a, b) = (sade[i - 1].as_str(), sade[i].as_str());
        if a.chars().count() < 2
            || b.chars().count() < 2
            || AYRI_YAZILAN.contains(&a)
            || AYRI_YAZILAN.contains(&b)
        {
            continue;
        }
        let birlesik = format!("{a}{b}");
        let mut eslesen: Vec<&str> = Vec::new();
        if let Some((t, _)) = tekler.get_key_value(birlesik.as_str()) {
            eslesen.push(t);
        }
        // Ek farkı yalnızca ikinci parçanın en az üç harfi ortaksa.
        let harfler: Vec<usize> = b.char_indices().map(|(n, _)| n).collect();
        if harfler.len() >= 3 {
            // Bitişik biçim daha kısa: "Kubbe altında" ~ "Kubbealtı".
            for (m, &n) in harfler.iter().enumerate().skip(3) {
                if harfler.len() - m <= EN_COK_EK_FARKI {
                    if let Some((t, _)) = tekler.get_key_value(&birlesik[..a.len() + n]) {
                        eslesen.push(t);
                    }
                }
            }
            // Bitişik biçim daha uzun: "Kubbe altı" ~ "Kubbealtında".
            let bas = sirali.partition_point(|t| *t <= birlesik.as_str());
            for t in sirali[bas..]
                .iter()
                .take_while(|t| t.starts_with(birlesik.as_str()))
            {
                if t[birlesik.len()..].chars().count() <= EN_COK_EK_FARKI {
                    eslesen.push(t);
                }
            }
        }
        if eslesen.is_empty() {
            continue;
        }
        let d = yeni(format!("{a} {b}"));
        ciftler.push((i - 1, ayri, d));
        for t in eslesen {
            let n = *tek_dugum.entry(t).or_insert_with(|| yeni(format!("={t}")));
            kenarlar.push((d, n));
        }
    }
    if ciftler.is_empty() {
        return Vec::new();
    }
    let mut birlesim = Birlesim((0..dugum.len()).collect());
    for (d, n) in kenarlar {
        birlesim.birlestir(d, n);
    }

    let mut gruplar: HashMap<usize, Vec<Gecis>> = HashMap::new();
    for (t, n) in tek_dugum {
        let g = gruplar.entry(birlesim.bul(n)).or_default();
        for &i in &tekler[t] {
            g.push(("bitişik".into(), s[i].metin, s[i].bas, s[i].son));
        }
    }
    for (i, ayri, d) in ciftler {
        let (bas, son) = (s[i].bas, s[i + 1].son);
        let tur = match ayri {
            Ayri::Bosluk => "ayrı",
            Ayri::Cizgi => "çizgili",
        };
        gruplar
            .entry(birlesim.bul(d))
            .or_default()
            .push((tur.into(), &metin[bas..son], bas, son));
    }
    let mut sonuc = Vec::new();
    for gecisler in gruplar.into_values() {
        let not = gecisler.iter().any(|(tur, y, _, _)| {
            tur == "bitişik" && BITISIK_ANLAM_FARKI.contains(&sapkasiz(&yalin(y)).as_str())
        });
        sonuc.extend(grup(
            TutarlilikTuru::Bitisik,
            not.then_some("Ayrı yazılışı da doğru olabilir (anlam farkı)."),
            gecisler,
            k,
        ));
    }
    sonuc
}

// ---------------------------------------------------------------------------
// Özel adın kesmesi
// ---------------------------------------------------------------------------

/// "Ali'nin" geçen metinde "Alinin". Yalnızca metinde kesmeyle görülen ad ve
/// ek birleşimleri aranır; kendisi bilinen bir özel ad olan ("Aliye") ya da
/// cümle başında sıradan kelime okunabilen ("Denizde") sözcük atlanır.
fn kesme(s: &[Soz], k: &Konumlar) -> Vec<YazimGrubu> {
    // Ad (küçük harfle) → kesmeden sonra görülen ekler (küçük harfle).
    let mut adlar: HashMap<String, HashSet<String>> = HashMap::new();
    for soz in s {
        let Some((ad, ek)) = soz.metin.split_once(kesme_mi) else {
            continue;
        };
        if bas_harfi_buyuk(ad) || (ad.chars().count() == 1 && ad.starts_with(char::is_uppercase)) {
            adlar.entry(kucuk(ad)).or_default().insert(yalin(ek));
        }
    }
    if adlar.is_empty() {
        return Vec::new();
    }
    // (ad, ek) → geçişler; biçim "kesmeli" ya da "kesmesiz".
    let mut gruplar: HashMap<(String, String), Vec<Gecis>> = HashMap::new();
    let mut sinanan: HashMap<&str, bool> = HashMap::new();
    for soz in s {
        if let Some((ad, ek)) = soz.metin.split_once(kesme_mi) {
            let anahtar = (kucuk(ad), yalin(ek));
            if adlar.contains_key(&anahtar.0) {
                gruplar.entry(anahtar).or_default().push((
                    "kesmeli".into(),
                    soz.metin,
                    soz.bas,
                    soz.son,
                ));
            }
            continue;
        }
        if !bas_harfi_buyuk(soz.metin) {
            continue;
        }
        let duz = kucuk(soz.metin);
        if adlar.contains_key(&duz) {
            continue;
        }
        let bolum = duz.char_indices().skip(1).map(|(b, _)| b).find(|&b| {
            adlar
                .get(&duz[..b])
                .is_some_and(|ekler| ekler.contains(&duz[b..]))
        });
        let Some(b) = bolum else { continue };
        let uygun = *sinanan
            .entry(soz.metin)
            .or_insert_with(|| kesmesiz_ad_mi(soz.metin, &duz[..b]));
        // Cümle başında sıradan kelime de olabilir; cümle ortasında büyük harf addır.
        let uygun = uygun || (soz.orta && !bilinen_ozel_ad(soz.metin));
        if uygun {
            gruplar
                .entry((duz[..b].to_owned(), duz[b..].to_owned()))
                .or_default()
                .push(("kesmesiz".into(), soz.metin, soz.bas, soz.son));
        }
    }
    gruplar
        .into_values()
        .filter_map(|g| grup(TutarlilikTuru::Kesme, None, g, k))
        .collect()
}

/// Kelime kendi başına bilinen bir özel ad mı ("Aliye")?
fn bilinen_ozel_ad(kelime: &str) -> bool {
    !cok_uzun(kelime)
        && motor().analyze(kelime).iter().any(|p| {
            p.secondary_pos == SecondaryPos::ProperNoun && kucuk(p.display_lemma()) == kucuk(kelime)
        })
}

/// Sözcük, `ad`ın kesmesiz çekimi olarak okunabiliyor mu? Çözümleyici onu
/// başka bir kelime ("Denizde": deniz) ya da başka bir ad ("Aliye") sayıyorsa hayır.
fn kesmesiz_ad_mi(kelime: &str, ad: &str) -> bool {
    if cok_uzun(kelime) {
        return false;
    }
    let cozumler = motor().analyze(kelime);
    cozumler.is_empty()
        || cozumler
            .iter()
            .all(|p| p.secondary_pos == SecondaryPos::ProperNoun && kucuk(p.display_lemma()) == ad)
}

// ---------------------------------------------------------------------------
// Büyük / küçük harf
// ---------------------------------------------------------------------------

/// Cümle ortasında hem baş harfi büyük hem küçük yazılan kelime. Her iki biçim
/// en az iki kez geçmelidir; metinde kesmeyle ek alan ya da çözümleyicinin
/// özel ad saydığı biçim ("Gül'ün", "Deniz") addır, sayılmaz.
fn buyuk_harf(s: &[Soz], k: &Konumlar) -> Vec<YazimGrubu> {
    let mut adlar: HashSet<String> = HashSet::new();
    for soz in s {
        if let Some((ad, _)) = soz.metin.split_once(kesme_mi) {
            adlar.insert(kucuk(ad));
        }
    }
    // Küçük harfli yazılış → (büyük, küçük) geçişleri.
    type Iki = (Vec<usize>, Vec<usize>);
    let mut yerler: HashMap<String, Iki> = HashMap::new();
    for (i, soz) in s.iter().enumerate() {
        if !soz.orta || soz.metin.chars().count() < 2 || soz.metin.contains(kesme_mi) {
            continue;
        }
        let buyuk = bas_harfi_buyuk(soz.metin);
        if !buyuk && !soz.metin.starts_with(char::is_lowercase) {
            continue;
        }
        let e = yerler.entry(kucuk(soz.metin)).or_default();
        if buyuk {
            e.0.push(i);
        } else {
            e.1.push(i);
        }
    }
    let mut sonuc = Vec::new();
    for (duz, (buyukler, kucukler)) in yerler {
        if buyukler.len() < EN_AZ_HARF || kucukler.len() < EN_AZ_HARF || adlar.contains(&duz) {
            continue;
        }
        if bilinen_ozel_ad(s[buyukler[0]].metin) {
            continue;
        }
        // Addan sonra gelen unvan adın parçasıdır: "Ali Bey", "Enver Paşa".
        let buyukler: Vec<usize> = buyukler.into_iter().filter(|&i| !unvan_mi(s, i)).collect();
        if buyukler.len() < EN_AZ_HARF {
            continue;
        }
        let gecisler = buyukler
            .iter()
            .map(|&i| ("büyük", i))
            .chain(kucukler.iter().map(|&i| ("küçük", i)))
            .map(|(b, i)| (b.to_owned(), s[i].metin, s[i].bas, s[i].son))
            .collect();
        sonuc.extend(grup(TutarlilikTuru::BuyukHarf, None, gecisler, k));
    }
    sonuc
}

/// Sözcük, kendinden önce boşlukla gelen bir adın unvanı mı ("Ali Bey")?
/// Önceki sözcük cümle ortasında büyük harfle yazılmış ya da bilinen bir özel
/// addır; cümle başındaki sıradan kelime ("Sonra Paşa geldi") sayılmaz.
fn unvan_mi(s: &[Soz], i: usize) -> bool {
    let Some(onceki) = i.checked_sub(1).map(|j| &s[j]) else {
        return false;
    };
    let bosluk = !s[i].once.is_empty() && s[i].once.chars().all(|c| c.is_whitespace() && c != '\n');
    bosluk && bas_harfi_buyuk(onceki.metin) && (onceki.orta || bilinen_ozel_ad(onceki.metin))
}

/// Metindeki yazım tutarsızlıkları: türe göre (şapka, bitişik, kesme, büyük
/// harf), her türde çok geçenden aza.
pub(crate) fn yazim_tutarliligi(metin: &str, k: &Konumlar) -> Vec<YazimGrubu> {
    let s = sozcukler(metin);
    let mut sonuc = sapka(&s, k);
    sonuc.extend(bitisik(metin, &s, k));
    sonuc.extend(kesme(&s, k));
    sonuc.extend(buyuk_harf(&s, k));
    let toplam = |g: &YazimGrubu| g.bicimler.iter().map(|b| b.adet).sum::<usize>();
    sonuc.sort_by_key(|g| {
        (
            g.tur as u8,
            std::cmp::Reverse(toplam(g)),
            g.bicimler[0].gecisler[0].bas,
        )
    });
    sonuc.truncate(EN_COK_GRUP);
    sonuc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calis(metin: &str) -> Vec<YazimGrubu> {
        yazim_tutarliligi(metin, &Konumlar::yeni(metin))
    }

    fn kes(metin: &str, a: Aralik) -> String {
        let u: Vec<u16> = metin.encode_utf16().collect();
        String::from_utf16(&u[a.bas..a.son]).unwrap()
    }

    /// Grupların (tür, [(yazılış, adet)]) özeti.
    fn ozet(g: &[YazimGrubu]) -> Vec<(TutarlilikTuru, Vec<(String, usize)>)> {
        g.iter()
            .map(|g| {
                let b = g
                    .bicimler
                    .iter()
                    .map(|b| (b.yazilis.clone(), b.adet))
                    .collect();
                (g.tur, b)
            })
            .collect()
    }

    fn tur(g: &[YazimGrubu], t: TutarlilikTuru) -> Vec<&YazimGrubu> {
        g.iter().filter(|g| g.tur == t).collect()
    }

    #[test]
    fn bos_ve_tutarli_metin() {
        for m in [
            "",
            "\n\n",
            "… 😀 123",
            "Ali eve geldi. Ali'nin kitabı masadaydı.",
        ] {
            assert!(calis(m).is_empty(), "{m}: {:?}", ozet(&calis(m)));
        }
    }

    #[test]
    fn sapkali_ve_sapkasiz() {
        let m = "😀 Dîvan toplandı. Divan uzun sürdü. Divan dağıldı. Mevcûd olan mevcud kalır.";
        let g = calis(m);
        let s = tur(&g, TutarlilikTuru::Sapka);
        assert_eq!(s.len(), 2, "{:?}", ozet(&g));
        let divan = &s[0];
        assert_eq!(divan.bicimler[0].yazilis, "Divan");
        assert_eq!(
            (divan.bicimler[0].adet, divan.bicimler[0].baskin),
            (2, true)
        );
        assert_eq!(
            (divan.bicimler[1].yazilis.as_str(), divan.bicimler[1].baskin),
            ("Dîvan", false)
        );
        assert_eq!(kes(m, divan.bicimler[1].gecisler[0]), "Dîvan");
        let yerler: Vec<String> = divan.bicimler[0]
            .gecisler
            .iter()
            .map(|a| kes(m, *a))
            .collect();
        assert_eq!(yerler, ["Divan", "Divan"]);
        assert!(divan.not.is_none());
        // Çekimli biçimler kökte birleşir.
        let g = calis("Kâtip geldi. Katibi gördüm.");
        assert_eq!(tur(&g, TutarlilikTuru::Sapka).len(), 1, "{:?}", ozet(&g));
        // Ayrı kelimeler olabilecek çiftler not alır.
        let g = calis("Hâlâ bekliyor. Halası geldi. Hala gelmedi.");
        let s = tur(&g, TutarlilikTuru::Sapka);
        assert_eq!(s.len(), 1, "{:?}", ozet(&g));
        assert!(s[0].not.is_some());
        let g = calis("Resmî bir yazı. Onun resmi duvarda.");
        assert!(tur(&g, TutarlilikTuru::Sapka)[0].not.is_some());
        // Şapkalı biçim tek başınaysa grup yok.
        assert!(calis("Hâlâ bekliyor. Kâğıt yok. Kalem var.").is_empty());
    }

    #[test]
    fn bitisik_ayri_cizgili() {
        let m = "Kubbealtı'nda toplandık. Kubbe altında konuştuk. Kubbe-altı dergisi çıktı. Birşey demedi, bir şey sormadı.";
        let g = calis(m);
        let b = tur(&g, TutarlilikTuru::Bitisik);
        assert_eq!(b.len(), 2, "{:?}", ozet(&g));
        let kubbe = b.iter().find(|g| g.bicimler.len() == 3).expect("kubbe");
        let mut y: Vec<&str> = kubbe.bicimler.iter().map(|b| b.yazilis.as_str()).collect();
        y.sort_unstable();
        assert_eq!(y, ["Kubbe altında", "Kubbe-altı", "Kubbealtı'nda"]);
        for b in &kubbe.bicimler {
            assert_eq!(kes(m, b.gecisler[0]), b.yazilis);
        }
        // Bağlaç ve soru eki ayrı yazılınca başka kelimedir.
        assert!(calis("Ben de geldim. Kitap bende kaldı. O da oda da.").is_empty());
        // Birleşim metinde tek sözcük olarak geçmiyorsa grup yok.
        assert!(calis("Bir şey demedi. Her şey yolunda.").is_empty());
        // Ayrı satırlardaki sözcükler ayrı yazılış değildir.
        for m in [
            "Bu iş hiç.\n  biri geldi. Hiçbiri gelmedi.",
            "Ne dedi her\n-biri geldi. Herbiri gelmedi.",
            "Kubbe\r\naltı Kubbealtı",
        ] {
            assert!(calis(m).is_empty(), "{m:?}: {:?}", ozet(&calis(m)));
        }
        let g = calis("Bugün geldi. Bu gün başka.");
        assert!(tur(&g, TutarlilikTuru::Bitisik)[0].not.is_some());
    }

    #[test]
    fn kesmesiz_ozel_ad() {
        let m = "Ali'nin kitabı burada. Sonra Alinin defteri de bulundu. Ali'ye verdim.";
        let g = calis(m);
        assert_eq!(
            ozet(&g),
            [(
                TutarlilikTuru::Kesme,
                vec![("Ali'nin".into(), 1), ("Alinin".into(), 1)]
            )]
        );
        assert_eq!(kes(m, g[0].bicimler[1].gecisler[0]), "Alinin");
        // Kesmeli biçim metinde yoksa, ya da sözcük başka bir kelimeyse grup yok.
        assert!(calis("Alinin defteri burada.").is_empty());
        assert!(
            calis("Deniz'de yüzdü. Denizde balık var.").is_empty(),
            "{:?}",
            ozet(&calis("Deniz'de yüzdü. Denizde balık var."))
        );
        assert!(calis("Ali'ye söyledim. Sonra Aliye geldi.").is_empty());
    }

    #[test]
    fn buyuk_kucuk_harf() {
        let m = "Dün Paşa geldi. Bugün Paşa gitti. Yarın paşa döner. Sonra paşa uyur.";
        let g = calis(m);
        assert_eq!(
            ozet(&g),
            [(
                TutarlilikTuru::BuyukHarf,
                vec![("Paşa".into(), 2), ("paşa".into(), 2)]
            )]
        );
        assert_eq!(kes(m, g[0].bicimler[1].gecisler[1]), "paşa");
        // Biri bir kez geçiyorsa, cümle başındaysa ya da başlıktaysa grup yok.
        assert!(calis("Dün Paşa geldi. Yarın paşa döner. Sonra paşa uyur.").is_empty());
        assert!(calis("Paşa geldi. Paşa gitti. Yarın paşa döner. Sonra paşa uyur.").is_empty());
        assert!(calis("Kırmızı Paşa\nKırmızı Paşa\nYarın paşa döner. Sonra paşa uyur.").is_empty());
        // Addan sonra gelen unvan büyük harfle yazılır.
        assert!(calis(
            "Dün Enver Paşa geldi. Sonra Talat Paşa gitti. Yarın paşa döner. O paşa güldü."
        )
        .is_empty());
        assert!(
            calis("Ali Bey geldi. Sonra Hasan Bey gitti. Yarın bey dedi ki gel. O bey güldü.")
                .is_empty()
        );
        // Cümle başındaki sıradan kelimeden sonra unvan sayılmaz.
        let g = calis("Sonra Paşa geldi. Dün Paşa gitti. Yarın paşa döner. O paşa güldü.");
        assert_eq!(
            tur(&g, TutarlilikTuru::BuyukHarf).len(),
            1,
            "{:?}",
            ozet(&g)
        );
        // Kesmeyle ek alan biçim özel addır.
        assert!(calis(
            "Dün Gül geldi. Bugün Gül'ün evi. Yine Gül. Kırmızı gül açtı. Beyaz gül soldu."
        )
        .is_empty());
    }

    #[test]
    fn buyuk_metin_makul_surede() {
        let parca = "Dîvan toplandı ve birşey demedi. Divan dağıldı, bir şey kalmadı. \
                     Ali'nin evi Alinin bahçesi. Dün Paşa geldi, yarın paşa gider. ";
        let metin = parca.repeat(10_000);
        let basla = std::time::Instant::now();
        let g = calis(&metin);
        let sure = basla.elapsed();
        assert_eq!(g.len(), 4, "{:?}", ozet(&g));
        assert!(sure.as_secs() < 10, "çok yavaş: {sure:?}");
    }
}
