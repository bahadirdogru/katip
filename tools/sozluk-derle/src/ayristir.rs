//! İndirilen kaynak dosyalarının ayrıştırıcıları. Her biri kayıtları
//! [`Birlestirici`]'ye besler ve insan için kısa bir rapor satırı döndürür.

use flate2::read::MultiGzDecoder;
use katip_sozluk::metin::{duzle, kucult, ornek_uygun, temizle};
use katip_sozluk::{Birlestirici, IliskiTipi, Kaynak, SozTipi, Tur};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

type Sonuc = Result<String, String>;

fn ac(yol: &Path) -> Result<BufReader<File>, String> {
    File::open(yol).map(|f| BufReader::with_capacity(1 << 20, f)).map_err(|e| format!("{}: {e}", yol.display()))
}

// ───────────────────────────── KeNet (WN-LMF XML) ─────────────────────────────

#[derive(Default)]
struct Kume {
    uyeler: Vec<String>,
    tanim: String,
    ornekler: Vec<String>,
    zitlar: Vec<String>,
}

fn oznitelik(e: &BytesStart, ad: &str) -> Result<Option<String>, String> {
    match e.try_get_attribute(ad).map_err(|e| e.to_string())? {
        Some(a) => Ok(Some(a.unescape_value().map_err(|e| e.to_string())?.into_owned())),
        None => Ok(None),
    }
}

fn kenet_turu(pos: &str) -> Tur {
    match pos {
        "n" => Tur::Ad,
        "v" => Tur::Eylem,
        "a" | "s" => Tur::Sifat,
        "r" => Tur::Zarf,
        "c" => Tur::Baglac,
        "i" => Tur::Unlem,
        "p" => Tur::Edat,
        _ => Tur::Diger,
    }
}

/// KeNet: lemma + tür + tanım + örnek; eş anlamlılar (aynı kümenin üyeleri) ve
/// zıt anlam ilişkileri (küme → üyeler çapraz çarpımı).
pub fn kenet(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let mut okuyucu = Reader::from_reader(ac(yol)?);
    okuyucu.config_mut().trim_text(true);
    let mut girdiler: HashMap<String, (String, Tur)> = HashMap::new();
    let mut kumeler: Vec<(String, Kume)> = Vec::new();
    let mut girdi_id: Option<String> = None;
    let mut kume: Option<(String, Kume)> = None;
    #[derive(PartialEq)]
    enum Metin {
        Yok,
        Tanim,
        Ornek,
    }
    let mut metin = Metin::Yok;
    let mut tampon = Vec::new();
    loop {
        let olay = okuyucu.read_event_into(&mut tampon).map_err(|e| format!("kenet.xml: {e}"))?;
        match &olay {
            Event::Start(e) | Event::Empty(e) => match e.name().as_ref() {
                b"LexicalEntry" => girdi_id = oznitelik(e, "id")?,
                b"Lemma" => {
                    if let (Some(id), Some(yazim), Some(pos)) =
                        (girdi_id.clone(), oznitelik(e, "writtenForm")?, oznitelik(e, "partOfSpeech")?)
                    {
                        girdiler.insert(id, (yazim, kenet_turu(&pos)));
                    }
                }
                b"Synset" => {
                    let id = oznitelik(e, "id")?.unwrap_or_default();
                    let uyeler = oznitelik(e, "members")?
                        .unwrap_or_default()
                        .split_whitespace()
                        .map(str::to_string)
                        .collect();
                    kume = Some((id, Kume { uyeler, ..Kume::default() }));
                    if matches!(olay, Event::Empty(_)) {
                        kumeler.extend(kume.take());
                    }
                }
                b"Definition" => metin = Metin::Tanim,
                b"Example" => metin = Metin::Ornek,
                b"SynsetRelation" if oznitelik(e, "relType")?.as_deref() == Some("antonym") => {
                    if let (Some((_, k)), Some(hedef)) = (kume.as_mut(), oznitelik(e, "target")?) {
                        k.zitlar.push(hedef);
                    }
                }
                _ => {}
            },
            Event::Text(t) => {
                if let Some((_, k)) = kume.as_mut() {
                    let s = t.unescape().map_err(|e| e.to_string())?;
                    match metin {
                        Metin::Tanim => k.tanim.push_str(&s),
                        Metin::Ornek => k.ornekler.push(s.into_owned()),
                        Metin::Yok => {}
                    }
                }
            }
            Event::End(e) => match e.name().as_ref() {
                b"Definition" | b"Example" => metin = Metin::Yok,
                b"Synset" => kumeler.extend(kume.take()),
                b"LexicalEntry" => girdi_id = None,
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
        tampon.clear();
    }

    let uyeleri_coz = |k: &Kume| -> Vec<(&str, Tur)> {
        k.uyeler
            .iter()
            .filter_map(|u| girdiler.get(u))
            .filter(|(y, _)| !y.trim_start().starts_with('('))
            .map(|(y, t)| (y.as_str(), *t))
            .collect()
    };
    let dizin: HashMap<&str, usize> = kumeler.iter().enumerate().map(|(i, (id, _))| (id.as_str(), i)).collect();
    let (mut tanim, mut ornekli, mut ornek_atilan) = (0u32, 0u32, 0u32);
    for (_, k) in &kumeler {
        let uyeler = uyeleri_coz(k);
        for (yazim, tur) in &uyeler {
            if k.tanim.trim().is_empty() {
                continue;
            }
            // Küme örnekleri üyelere göre yazılmıştır; her üyeye yalnızca kendisini içerenler verilir.
            let ornekler: Vec<String> = k.ornekler.iter().filter(|o| ornek_uygun(yazim, o)).cloned().collect();
            ornek_atilan += (k.ornekler.len() - ornekler.len()) as u32;
            ornekli += u32::from(!ornekler.is_empty());
            tanim += u32::from(b.tanim_ekle(Kaynak::Kenet, yazim, *tur, &k.tanim, &ornekler, &[]));
        }
        for (i, (x, _)) in uyeler.iter().enumerate() {
            for (y, _) in &uyeler[i + 1..] {
                b.iliski_ekle(Kaynak::Kenet, IliskiTipi::EsAnlam, x, y);
            }
        }
        for hedef in &k.zitlar {
            if let Some(&j) = dizin.get(hedef.as_str()) {
                for (x, _) in &uyeler {
                    for (y, _) in uyeleri_coz(&kumeler[j].1) {
                        b.iliski_ekle(Kaynak::Kenet, IliskiTipi::ZitAnlam, x, y);
                    }
                }
            }
        }
    }
    Ok(format!(
        "{} sözlük girdisi, {} küme; {} tanım kabul edildi ({} tanesi örnekli; {} örnek ilgili üyeyi içermediği için o üyeye verilmedi)",
        girdiler.len(),
        kumeler.len(),
        tanim,
        ornekli,
        ornek_atilan
    ))
}

// ───────────────────────── Vikisözlük (wiktextract JSONL) ─────────────────────────

#[derive(Deserialize)]
struct VBag {
    #[serde(default)]
    word: String,
}

#[derive(Deserialize)]
struct VOrnek {
    #[serde(default)]
    text: String,
}

#[derive(Deserialize)]
struct VAnlam {
    #[serde(default)]
    glosses: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    raw_tags: Vec<String>,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    examples: Vec<VOrnek>,
    #[serde(default)]
    form_of: Vec<VBag>,
    #[serde(default)]
    alt_of: Vec<VBag>,
}

#[derive(Deserialize)]
struct VGirdi {
    word: String,
    #[serde(default)]
    lang_code: String,
    #[serde(default)]
    pos: String,
    #[serde(default)]
    pos_title: String,
    #[serde(default)]
    senses: Vec<VAnlam>,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    synonyms: Vec<VBag>,
    #[serde(default)]
    antonyms: Vec<VBag>,
    #[serde(default)]
    proverbs: Vec<VBag>,
}

/// Viki biçimleme kalıntılarını temizler: `[[a|b]]` → b, `[1]` → "", süslü
/// ayraçlar ve kalın/italik işaretleri atılır.
pub fn viki_temizle(s: &str) -> String {
    let s = s.replace("'''", "").replace("''", "");
    let cs: Vec<char> = s.chars().collect();
    let mut o = String::with_capacity(s.len());
    let mut i = 0;
    while i < cs.len() {
        match cs[i] {
            '[' => {
                while i < cs.len() && cs[i] == '[' {
                    i += 1;
                }
                let bas = i;
                while i < cs.len() && !matches!(cs[i], ']' | '[' | '}') {
                    i += 1;
                }
                let ic: String = cs[bas..i].iter().collect();
                if i < cs.len() && cs[i] == ']' {
                    // Kapalı bağlantı: boru varsa görünen metin sonuncusudur.
                    let gorunen = ic.rsplit('|').next().unwrap_or("");
                    if !gorunen.chars().all(|c| c.is_ascii_digit()) {
                        o.push_str(gorunen);
                    }
                    while i < cs.len() && cs[i] == ']' {
                        i += 1;
                    }
                } else {
                    // Kapanmamış ayraç: içeriği düz metin olarak bırak.
                    o.push_str(&ic);
                }
            }
            ']' | '{' | '}' => i += 1,
            c => {
                o.push(c);
                i += 1;
            }
        }
    }
    // Ayraçsız kalmış boru kalıntıları: "yer|yerden" → "yerden".
    let o: Vec<&str> = o
        .split_whitespace()
        .map(|t| if t.contains('|') { t.rsplit('|').next().unwrap_or("") } else { t })
        .filter(|t| !t.is_empty())
        .collect();
    temizle(&o.join(" ")).replace(" ,", ",").replace(" .", ".").replace("( ", "(")
}

fn viki_turu(pos: &str, baslik: &str) -> Option<Tur> {
    Some(match pos {
        "noun" => Tur::Ad,
        "verb" => Tur::Eylem,
        "adj" => Tur::Sifat,
        "adv" => Tur::Zarf,
        "name" => Tur::OzelAd,
        "pron" => Tur::Zamir,
        "particle" | "postp" | "prep" => Tur::Edat,
        "conj" => Tur::Baglac,
        "intj" => Tur::Unlem,
        "abbrev" => Tur::Kisaltma,
        "num" => Tur::Sayi,
        "phrase" if baslik != "Deyim" => Tur::Ifade,
        // Ekler, semboller, harfler ve "Yanlış" başlıkları madde olarak alınmaz.
        _ => return None,
    })
}

fn viki_etiketi(tag: &str) -> Option<&'static str> {
    Some(match tag {
        "metaphoric" => "mecaz",
        "slang" => "argo",
        "dialectal" => "halk ağzı",
        "obsolete" => "eskimiş",
        "informal" => "teklifsiz konuşma",
        "vulgar" => "kaba",
        "humorous" => "şaka",
        "pejorative" => "aşağılayıcı",
        "offensive" => "hakaret",
        "rare" => "seyrek",
        "childish" => "çocuk dili",
        "euphemistic" => "örtmece",
        "abbreviation" => "kısaltma",
        _ => return None,
    })
}

/// Yerleşim yeri saplamaları (ör. "… ilçesine bağlı köy"): sözlük değeri taşımaz.
const ATILAN_KATEGORILER: &[&str] = &["Türkçede köyler", "Türkçede beldeler", "Türkçede mahalleler"];

/// Bir ilişki alanındaki "a, b; c" gibi listeleri ayırır.
fn bag_kelimeleri(v: &[VBag]) -> impl Iterator<Item = &str> {
    v.iter().flat_map(|b| b.word.split([',', ';'])).map(str::trim).filter(|w| !w.is_empty())
}

#[derive(Default)]
struct VikiSayac {
    satir: u64,
    turkce: u32,
    yalniz_cekim: u32,
    cekim_anlami: u32,
    bos_anlam: u32,
    yerlesim: u32,
    tursuz: u32,
    tanim: u32,
    deyim: u32,
    atasozu: u32,
    atasozu_listeden: u32,
    yanlis: u32,
}

/// Vikisözlük: yalnızca Türkçe girdiler. Çekim tabloları (`forms`) hiç
/// okunmaz; "form-of" anlamları madde olmaz, biçim→kök eşlemesine gider.
pub fn vikisozluk(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let okuyucu = BufReader::with_capacity(1 << 20, MultiGzDecoder::new(ac(yol)?));
    let mut s = VikiSayac::default();
    for satir in okuyucu.lines() {
        let satir = satir.map_err(|e| format!("vikisozluk: {e}"))?;
        s.satir += 1;
        if !satir.contains("\"lang_code\": \"tr\"") && !satir.contains("\"lang_code\":\"tr\"") {
            continue;
        }
        let g: VGirdi = serde_json::from_str(&satir).map_err(|e| format!("vikisozluk satır {}: {e}", s.satir))?;
        if g.lang_code != "tr" {
            continue;
        }
        s.turkce += 1;
        viki_girdisi(&g, b, &mut s);
    }
    if s.turkce == 0 {
        return Err("vikisozluk: hiç Türkçe girdi bulunamadı (biçim değişmiş olabilir)".into());
    }
    Ok(format!(
        "{} satır, {} Türkçe girdi; {} tanım, {} deyim, {} atasözü sayfası (+{} madde içi atasözü listesinden), {} yazım yanlışı; \
         atılan: {} yalnızca çekimli biçim sayfası, {} çekim anlamı, {} boş anlam, {} köy/belde/mahalle anlamı, {} türü alınmayan girdi (ek/sembol/harf)",
        s.satir, s.turkce, s.tanim, s.deyim, s.atasozu, s.atasozu_listeden, s.yanlis,
        s.yalniz_cekim, s.cekim_anlami, s.bos_anlam, s.yerlesim, s.tursuz
    ))
}

fn viki_girdisi(g: &VGirdi, b: &mut Birlestirici, s: &mut VikiSayac) {
    let kategori = |ad: &str| g.categories.iter().any(|c| c == ad);
    let cok_sozcuklu = g.word.split_whitespace().count() >= 2;
    let soz_tipi = if g.pos_title == "Atasözü" || g.pos == "proverb" || kategori("Türkçe atasözleri") {
        Some(SozTipi::Atasozu)
    } else if g.pos_title == "Deyim" || kategori("Türkçe deyimler") {
        Some(SozTipi::Deyim)
    } else {
        None
    }
    .filter(|_| cok_sozcuklu);
    let tur = viki_turu(&g.pos, &g.pos_title);
    let mut kabul = 0u32;
    let mut cekim = 0u32;

    for a in &g.senses {
        let etiketli = |t: &str| a.tags.iter().any(|x| x == t);
        // Yazım yanlışı sayfaları: "X kavramının yanlış kullanımı".
        if etiketli("misspelling") {
            for d in a.alt_of.iter().chain(&a.form_of) {
                s.yanlis += u32::from(b.yanlis_ekle(Kaynak::Vikisozluk, &g.word, &d.word, None));
            }
            continue;
        }
        if etiketli("form-of") && !etiketli("abbreviation") && !etiketli("alt-of") {
            for d in &a.form_of {
                b.cekim_ekle(&g.word, &d.word);
            }
            cekim += 1;
            continue;
        }
        if etiketli("no-gloss") || a.glosses.is_empty() {
            s.bos_anlam += 1;
            continue;
        }
        let yerlesim_saplamasi = a.glosses.iter().any(|g| g.contains("ilçesine bağlı") || g.contains("köyünün eski adı"));
        if yerlesim_saplamasi || a.categories.iter().any(|c| ATILAN_KATEGORILER.contains(&c.as_str())) {
            s.yerlesim += 1;
            continue;
        }
        let mut metin = viki_temizle(&a.glosses.join(" "));
        let kucuk = kucult(&metin);
        // Etiketsiz kalmış çekim açıklamaları.
        if kucuk.starts_with("çoğul ad çekimi")
            || kucuk.ends_with("çekimi")
            || kucuk.ends_with("çekimi.")
            || kucuk.contains("çekimi:")
            || kucuk.contains("kelimesinin tamlayanı")
            || kucuk.contains("sahiplik şekli")
            || kucuk.contains("çekimi ")
            || ((kucuk.contains("sözcüğünün") || kucuk.contains("eyleminin") || kucuk.contains("fiilinin") || kucuk.contains("şahıs"))
                && kucuk.contains("çekim"))
            || (kucuk.contains("kelimesinin") && (kucuk.contains("hâli") || kucuk.contains("hali")))
        {
            cekim += 1;
            continue;
        }
        // "(doğrusu): Moldova" biçimindeki yanlış yazım notları.
        if let Some(dogru) = kucuk.strip_prefix("(doğrusu):").map(|_| metin["(doğrusu):".len()..].trim()) {
            s.yanlis += u32::from(b.yanlis_ekle(Kaynak::Vikisozluk, &g.word, dogru, None));
            continue;
        }
        let mut etiketler: Vec<String> = a.tags.iter().filter_map(|t| viki_etiketi(t)).map(str::to_string).collect();
        // Baştaki "(mecaz) …" gibi ayraçlı etiketi ayır.
        if metin.starts_with('(') {
            if let Some(son) = metin.find(')') {
                let ic = metin[1..son].trim().to_string();
                let kalan = metin[son + 1..].trim().to_string();
                if !ic.is_empty() && ic.chars().count() <= 30 && kalan.chars().filter(|c| c.is_alphabetic()).count() >= 2 {
                    etiketler.push(ic);
                    metin = kalan;
                }
            }
        }
        etiketler.extend(a.raw_tags.iter().cloned());
        let ornekler: Vec<String> = a.examples.iter().map(|o| viki_temizle(&o.text)).collect();

        if let Some(tip) = soz_tipi {
            kabul += u32::from(b.soz_ekle(Kaynak::Vikisozluk, tip, &g.word, Some(&metin), ornekler.first().map(String::as_str)));
        } else if let Some(tur) = tur {
            if b.tanim_ekle(Kaynak::Vikisozluk, &g.word, tur, &metin, &ornekler, &etiketler) {
                kabul += 1;
                s.tanim += 1;
            }
        }
    }

    if let Some(tip) = soz_tipi {
        // Anlamı yazılmamış deyim/atasözü sayfaları da (anlamsız olarak) listelenir.
        if kabul == 0 {
            kabul += u32::from(b.soz_ekle(Kaynak::Vikisozluk, tip, &g.word, None, None));
        }
        if kabul > 0 {
            match tip {
                SozTipi::Deyim => s.deyim += 1,
                SozTipi::Atasozu => s.atasozu += 1,
            }
        }
        return;
    }
    s.cekim_anlami += cekim;
    if kabul == 0 {
        if cekim > 0 {
            s.yalniz_cekim += 1;
        } else if tur.is_none() {
            s.tursuz += 1;
        }
        return;
    }
    // İlişkiler ve atasözü listeleri yalnızca gerçek (tanımı kabul edilmiş) maddelerden alınır.
    for w in bag_kelimeleri(&g.synonyms) {
        b.iliski_ekle(Kaynak::Vikisozluk, IliskiTipi::EsAnlam, &g.word, w);
    }
    for w in bag_kelimeleri(&g.antonyms) {
        b.iliski_ekle(Kaynak::Vikisozluk, IliskiTipi::ZitAnlam, &g.word, w);
    }
    for p in &g.proverbs {
        if p.word.split_whitespace().count() >= 3 {
            s.atasozu_listeden += u32::from(b.soz_ekle(Kaynak::Vikisozluk, SozTipi::Atasozu, &p.word, None, None));
        }
    }
}

// ───────────────────── Kreb1907/turkish-proverbs-idioms (CSV) ─────────────────────

pub fn atasozu_deyim(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let mut okuyucu = csv::Reader::from_reader(ac(yol)?);
    let basliklar = okuyucu.headers().map_err(|e| e.to_string())?.clone();
    let sutun = |ad: &str| basliklar.iter().position(|h| h == ad).ok_or(format!("atasozu-deyim.csv: '{ad}' sütunu yok"));
    let (i_metin, i_tip, i_anlam) = (sutun("text")?, sutun("type")?, sutun("meaning_tr")?);
    let (mut n, mut kabul) = (0u32, 0u32);
    for kayit in okuyucu.records() {
        let kayit = kayit.map_err(|e| format!("atasozu-deyim.csv: {e}"))?;
        n += 1;
        let Some(tip) = kayit.get(i_tip).and_then(SozTipi::coz) else {
            continue;
        };
        let anlam = kayit.get(i_anlam).filter(|a| !a.trim().is_empty());
        kabul += u32::from(b.soz_ekle(Kaynak::AtasozuDeyim, tip, kayit.get(i_metin).unwrap_or(""), anlam, None));
    }
    Ok(format!("{n} satır, {kabul} kabul edildi"))
}

// ──────────────── agmmnn/turkish-thesaurus-synonyms-antonyms (JSON) ────────────────

#[derive(Deserialize)]
struct EsAnlamKaydi {
    word: String,
    #[serde(default)]
    synonyms: Option<Vec<String>>,
    #[serde(default)]
    antonyms: Option<Vec<String>>,
}

pub fn es_anlam(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let kayitlar: Vec<EsAnlamKaydi> = serde_json::from_reader(ac(yol)?).map_err(|e| format!("esanlam.json: {e}"))?;
    let (mut es, mut zit, mut ret) = (0u32, 0u32, 0u32);
    for k in &kayitlar {
        for (liste, tip, sayac) in [
            (&k.synonyms, IliskiTipi::EsAnlam, &mut es),
            (&k.antonyms, IliskiTipi::ZitAnlam, &mut zit),
        ] {
            for w in liste.iter().flatten() {
                if b.iliski_ekle(Kaynak::EsAnlam, tip, &k.word, w) {
                    *sayac += 1;
                } else {
                    ret += 1;
                }
            }
        }
    }
    Ok(format!("{} madde; {es} eş, {zit} zıt anlam çifti kabul edildi, {ret} reddedildi (rakam/ayraç/uzun ifade)", kayitlar.len()))
}

// ───────────────────────────── Sıklık listeleri ─────────────────────────────

/// DerlemTR: lisans başlığından sonra `adet sözcük` satırları (azalan sıklık).
pub fn derlemtr(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let (mut sira, mut atlanan) = (0u32, 0u32);
    for satir in ac(yol)?.lines() {
        let satir = satir.map_err(|e| e.to_string())?;
        let mut p = satir.split_whitespace();
        match (p.next().and_then(|a| a.parse::<u64>().ok()), p.next(), p.next()) {
            (Some(adet), Some(kelime), None) => {
                sira += 1;
                if !b.siklik_ekle(Kaynak::Derlemtr, kelime, sira, adet) {
                    atlanan += 1;
                }
            }
            _ => atlanan += 1,
        }
    }
    if sira == 0 {
        return Err("derlemtr: hiç 'adet sözcük' satırı bulunamadı".into());
    }
    Ok(format!("{sira} sıklık satırı ({atlanan} başlık/geçersiz satır atlandı)"))
}

/// FrequencyWords: `sözcük adet` satırları (azalan sıklık).
pub fn frequency_words(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let (mut sira, mut atlanan) = (0u32, 0u32);
    for satir in ac(yol)?.lines() {
        let satir = satir.map_err(|e| e.to_string())?;
        let mut p = satir.split_whitespace();
        match (p.next(), p.next().and_then(|a| a.parse::<u64>().ok())) {
            (Some(kelime), Some(adet)) => {
                sira += 1;
                if !b.siklik_ekle(Kaynak::FrequencyWords, kelime, sira, adet) {
                    atlanan += 1;
                }
            }
            _ => atlanan += 1,
        }
    }
    if sira == 0 {
        return Err("frequencywords: hiç 'sözcük adet' satırı bulunamadı".into());
    }
    Ok(format!("{sira} sıklık satırı ({atlanan} harf dışı karakter içeren satır atlandı)"))
}

// ───────────────────────────── Etkisiz sözcükler ─────────────────────────────

pub fn trstop(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let (mut n, mut kabul) = (0u32, 0u32);
    for satir in ac(yol)?.lines() {
        let satir = satir.map_err(|e| e.to_string())?;
        let kelime = satir.trim();
        if kelime.is_empty() {
            continue;
        }
        n += 1;
        // Türk abecesinde olmayan harfler: sınama kalıntıları ("zxtest").
        if kelime.contains(['q', 'w', 'x']) {
            continue;
        }
        kabul += u32::from(b.etkisiz_ekle(Kaynak::Trstop, kelime));
    }
    Ok(format!("{n} satır, {kabul} kabul edildi (yinelenenler veritabanında tekilleşir)"))
}

// ───────────────────────────── Yazım yanlışları ─────────────────────────────

/// Starlang `turkish_misspellings.txt`: `yanlış doğru` çiftleri. Liste büyük
/// ölçüde otomatik üretilmiştir; yalnızca sözcük→sözcük niteliğindeki, aksan
/// eksikliğinden ibaret olmayan çiftler alınır.
pub fn starlang_yanlis(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let turkce_kucuk = |s: &str| s.chars().all(|c| matches!(c, 'a'..='z' | 'ç' | 'ğ' | 'ı' | 'ö' | 'ş' | 'ü' | 'â' | 'î' | 'û'));
    let (mut n, mut bicim, mut harf_disi, mut ozel, mut aksan, mut kisa, mut kabul) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    for satir in ac(yol)?.lines() {
        let satir = satir.map_err(|e| e.to_string())?;
        if satir.trim().is_empty() {
            continue;
        }
        n += 1;
        let mut p = satir.split_whitespace();
        let (Some(yanlis), Some(dogru), None) = (p.next(), p.next(), p.next()) else {
            bicim += 1;
            continue;
        };
        if dogru.chars().any(char::is_uppercase) && dogru.chars().all(char::is_alphabetic) {
            ozel += 1; // özel adlar ve markalar ("cadenve → Cadence")
        } else if !turkce_kucuk(yanlis) || !turkce_kucuk(dogru) {
            harf_disi += 1; // rakam, kesme, nokta, yabancı harf
        } else if duzle(yanlis) == duzle(dogru) {
            aksan += 1; // yalnızca aksan/ı-i farkı: aksansız arama zaten karşılar
        } else if yanlis.chars().count() < 4 {
            kisa += 1;
        } else {
            kabul += u32::from(b.yanlis_ekle(Kaynak::StarlangYanlis, yanlis, dogru, None));
        }
    }
    Ok(format!(
        "{n} çift; {kabul} kabul edildi; atılan: {aksan} yalnızca aksan farkı, {harf_disi} rakam/kesme/yabancı harf içeren, {ozel} özel ad, {kisa} çok kısa, {bicim} biçimi bozuk"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use katip_sozluk::Sozluk;
    use std::io::Write;

    #[test]
    fn viki_kalintilari() {
        assert_eq!(viki_temizle("haftanın çarşambadan sonra ve cumadan [[önce}} gelen günü"), "haftanın çarşambadan sonra ve cumadan önce gelen günü");
        assert_eq!(viki_temizle("kesintiye uğramaması [germek|gereken]] görevler"), "kesintiye uğramaması gereken görevler");
        assert_eq!(viki_temizle("[[su|suyun]] kaynağı"), "suyun kaynağı");
        assert_eq!(viki_temizle("San Marino [1] devletinin başkenti."), "San Marino devletinin başkenti.");
        assert_eq!(viki_temizle("} atom numarası 52 olan {element"), "atom numarası 52 olan element");
        assert_eq!(viki_temizle("'''kalın''' ve ''eğik''"), "kalın ve eğik");
        assert_eq!(viki_temizle("sembolü [Cs] olan"), "sembolü Cs olan");
        assert_eq!(viki_temizle("gö\u{ad}zünü"), "gözünü");
        assert_eq!(viki_temizle("Su buharının yer|yerden havaya çıkışı"), "Su buharının yerden havaya çıkışı");
    }

    fn yaz(dizin: &Path, ad: &str, icerik: &str) -> std::path::PathBuf {
        let y = dizin.join(ad);
        std::fs::write(&y, icerik).unwrap();
        y
    }

    #[test]
    fn kenet_ayristirma() {
        let d = tempfile::tempdir().unwrap();
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<LexicalResource><Lexicon id="kenet">
 <LexicalEntry id="e-yer"><Lemma writtenForm="(özel isim)" partOfSpeech="n"/><Sense id="s0" synset="k0"/></LexicalEntry>
 <LexicalEntry id="e-emek"><Lemma writtenForm="emek" partOfSpeech="n"/><Sense id="s1" synset="k1"/></LexicalEntry>
 <LexicalEntry id="e-mesai"><Lemma writtenForm="mesai" partOfSpeech="n"/><Sense id="s2" synset="k1"/></LexicalEntry>
 <LexicalEntry id="e-iyi"><Lemma writtenForm="iyi" partOfSpeech="a"/><Sense id="s3" synset="k2"/></LexicalEntry>
 <LexicalEntry id="e-kotu"><Lemma writtenForm="kötü" partOfSpeech="a"/><Sense id="s4" synset="k3"/></LexicalEntry>
 <LexicalEntry id="e-fena"><Lemma writtenForm="fena" partOfSpeech="a"/><Sense id="s5" synset="k3"/></LexicalEntry>
 <Synset id="k0" ili="" partOfSpeech="n" members="e-yer"><Definition>Yer tutucu</Definition></Synset>
 <Synset id="k1" ili="" partOfSpeech="n" members="e-emek e-mesai">
  <Definition>Bir işin yapılması için harcanan beden ve kafa gücü</Definition>
  <Example>Bu işte çok emeği var.</Example>
  <Example>Mesaiye kaldı &amp; yoruldu.</Example>
 </Synset>
 <Synset id="k2" ili="" partOfSpeech="a" members="e-iyi"><Definition>İstenilen nitelikte olan</Definition>
  <SynsetRelation relType="antonym" target="k3"/><SynsetRelation relType="hypernym" target="k1"/></Synset>
 <Synset id="k3" ili="" partOfSpeech="a" members="e-kotu e-fena"><Definition>İstenilen nitelikte olmayan</Definition></Synset>
</Lexicon></LexicalResource>"#;
        let y = yaz(d.path(), "kenet.xml", xml);
        let mut b = Birlestirici::yeni();
        kenet(&y, &mut b).unwrap();
        let db = d.path().join("s.db");
        b.yaz(&db).unwrap();
        let sz = Sozluk::ac(&db).unwrap();
        let emek = sz.ara("emek").unwrap().unwrap();
        assert_eq!(emek.turler[0].tur, Tur::Ad);
        // Örnekler üyeye göre dağıtılır.
        assert_eq!(emek.turler[0].tanimlar[0].ornekler, ["Bu işte çok emeği var."]);
        assert_eq!(sz.ara("mesai").unwrap().unwrap().turler[0].tanimlar[0].ornekler, ["Mesaiye kaldı & yoruldu."]);
        assert_eq!(emek.es_anlamlilar[0].kelime, "mesai");
        let zit: Vec<String> = sz.zit_anlamlilar("iyi").unwrap().into_iter().map(|i| i.kelime).collect();
        assert_eq!(zit, ["fena", "kötü"]);
        assert_eq!(sz.es_anlamlilar("kötü").unwrap()[0].kelime, "fena");
        assert!(sz.ara("özel isim").unwrap().is_none());
    }

    #[test]
    fn vikisozluk_ayristirma() {
        let d = tempfile::tempdir().unwrap();
        let satirlar = [
            r#"{"word":"göz","lang_code":"tr","pos":"noun","pos_title":"Ad","forms":[{"form":"gözler","tags":["plural"]}],"senses":[{"glosses":["[[görmek|Görme]] organı."],"raw_tags":["organlar"],"examples":[{"text":"Gözü iki numara miyop."}]},{"glosses":["(mecaz) sevgi, ilgi"],"tags":["metaphoric"]},{"tags":["no-gloss"]}],"synonyms":[{"word":"ayn, çeşm"}],"proverbs":[{"word":"Göz görmeyince gönül katlanır"},{"word":"kısa söz"}]}"#,
            r#"{"word":"gözler","lang_code":"tr","pos":"noun","pos_title":"Ad","senses":[{"glosses":["göz sözcüğünün çoğul çekimi"],"tags":["form-of"],"form_of":[{"word":"göz"}]}],"antonyms":[{"word":"gözlemez"}]}"#,
            r#"{"word":"eye","lang_code":"en","pos":"noun","pos_title":"Ad","senses":[{"glosses":["göz"]}]}"#,
            r#"{"word":"göz boyamak","lang_code":"tr","pos":"phrase","pos_title":"Deyim","tags":["idiomatic"],"categories":["Türkçe deyimler"],"senses":[{"glosses":["gösterişle aldatmak"]}]}"#,
            r#"{"word":"köprü","lang_code":"tr","pos":"phrase","pos_title":"Deyim","senses":[{"tags":["no-gloss"]}]}"#,
            r#"{"word":"damlaya damlaya göl olur","lang_code":"tr","pos":"proverb","pos_title":"Atasözü","categories":["Türkçe atasözleri"],"senses":[{"glosses":["Azar azar biriken şeyler çoğalır."]}]}"#,
            r#"{"word":"onbirinci","lang_code":"tr","pos":"unknown","pos_title":"Yanlış","senses":[{"glosses":["on birinci kavramının yanlış kullanımı"],"tags":["alt-of","misspelling"],"alt_of":[{"word":"on birinci"}]}]}"#,
            r#"{"word":"Moldovya","lang_code":"tr","pos":"unknown","pos_title":"Yanlış","senses":[{"glosses":["(doğrusu): Moldova"]}]}"#,
            r#"{"word":"Akçaköy","lang_code":"tr","pos":"name","pos_title":"Özel ad","senses":[{"glosses":["Bir köy."],"categories":["Türkçede köyler"]}]}"#,
            r#"{"word":"-lık","lang_code":"tr","pos":"suffix","pos_title":"Son ek","senses":[{"glosses":["ad yapım eki"]}]}"#,
            r#"{"word":"FB","lang_code":"tr","pos":"abbrev","pos_title":"Kısaltma","senses":[{"glosses":["Facebook kavramının kısaltması"],"tags":["abbreviation","form-of"],"form_of":[{"word":"Facebook"}]}]}"#,
        ];
        let y = d.path().join("v.jsonl.gz");
        let mut gz = flate2::write::GzEncoder::new(File::create(&y).unwrap(), flate2::Compression::fast());
        for s in satirlar {
            writeln!(gz, "{s}").unwrap();
        }
        gz.finish().unwrap();

        let mut b = Birlestirici::yeni();
        let rapor = vikisozluk(&y, &mut b).unwrap();
        assert!(rapor.contains("10 Türkçe girdi"), "{rapor}");
        let db = d.path().join("s.db");
        b.yaz(&db).unwrap();
        let sz = Sozluk::ac(&db).unwrap();

        let goz = sz.ara("göz").unwrap().unwrap();
        let t = &goz.turler[0].tanimlar;
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].metin, "Görme organı");
        assert_eq!(t[0].etiketler, ["organlar"]);
        assert_eq!(t[1].metin, "Sevgi, ilgi");
        assert_eq!(t[1].etiketler, ["mecaz"]);
        let es: Vec<String> = goz.es_anlamlilar.iter().map(|i| i.kelime.clone()).collect();
        assert_eq!(es, ["ayn", "çeşm"]);
        assert_eq!(goz.deyimler[0].metin, "göz boyamak");
        assert_eq!(goz.atasozleri[0].metin, "Göz görmeyince gönül katlanır.");
        // Çekimli sayfa madde olmaz, köke yönlenir; ilişkileri alınmaz.
        assert_eq!(sz.kokler("gözler").unwrap(), ["göz"]);
        assert!(sz.zit_anlamlilar("gözler").unwrap().is_empty());
        assert_eq!(sz.onerile("goz", 10).unwrap(), ["göz"]);
        // Başka diller, köyler, ekler alınmaz.
        assert!(sz.ara("eye").unwrap().is_none());
        assert!(sz.ara("Akçaköy").unwrap().is_none());
        assert!(sz.ara("lık").unwrap().is_none());
        // Kısaltma anlamı "form-of" etiketine rağmen korunur.
        assert_eq!(sz.ara("fb").unwrap().unwrap().turler[0].tur, Tur::Kisaltma);
        assert_eq!(sz.deyim_ara("damlaya", None, 5).unwrap().len(), 1);
        assert_eq!(sz.yanlis_yazim("onbirinci").unwrap().unwrap().dogru, "on birinci");
        assert_eq!(sz.yanlis_yazim("moldovya").unwrap().unwrap().dogru, "Moldova");
        let ist = sz.istatistik().unwrap();
        assert_eq!((ist.sayim.deyim, ist.sayim.atasozu), (1, 2));
    }

    #[test]
    fn kucuk_kaynaklar() {
        let d = tempfile::tempdir().unwrap();
        let mut b = Birlestirici::yeni();
        b.tanim_ekle(Kaynak::Kenet, "hızlı", Tur::Sifat, "Çabuk", &[], &[]);
        let y = yaz(d.path(), "a.csv", "\"id\",\"text\",\"type\",\"meaning_tr\",\"meaning_en\",\"literal_en\"\n1,\"Damlaya damlaya göl olur.\",\"proverb\",\"Küçük birikimler büyür.\",\"x\",\"y\"\n2,\"göz boyamak\",\"idiom\",\"Gösterişle aldatmak.\",\"x\",\"y\"\n3,\"x y\",\"other\",\"z\",\"\",\"\"\n");
        assert_eq!(atasozu_deyim(&y, &mut b).unwrap(), "3 satır, 2 kabul edildi");
        let y = yaz(d.path(), "t.json", r#"[{"word":"hızlı","synonyms":["çabuk","seri"],"antonyms":["yavaş"]},{"word":"milyon","synonyms":["1.000.000"],"antonyms":null}]"#);
        assert!(es_anlam(&y, &mut b).unwrap().contains("2 eş, 1 zıt"));
        let y = yaz(d.path(), "d.txt", "Copyright (c) 2016\n\n00000900 bir\n00000800 hızlı\n");
        assert!(derlemtr(&y, &mut b).unwrap().starts_with("2 sıklık"));
        let y = yaz(d.path(), "f.txt", "bir 6034903\nhızlı 500\nc3po 4\n");
        frequency_words(&y, &mut b).unwrap();
        let y = yaz(d.path(), "s.txt", "ve\nama\nve\nzxtest\n");
        trstop(&y, &mut b).unwrap();
        let y = yaz(d.path(), "y.txt", "herkez herkes\nyetiskinler yetişkinler\n1deki 1'deki\ncadenve Cadence\nhızlı hizli\nbozuk\nlervane pervane\n");
        let rapor = starlang_yanlis(&y, &mut b).unwrap();
        assert!(rapor.contains("2 kabul"), "{rapor}");

        let db = d.path().join("s.db");
        b.yaz(&db).unwrap();
        let sz = Sozluk::ac(&db).unwrap();
        assert_eq!(sz.es_anlamlilar("hızlı").unwrap().len(), 2);
        assert_eq!(sz.zit_anlamlilar("yavaş").unwrap()[0].kelime, "hızlı");
        let f = sz.siklik("hızlı").unwrap().unwrap();
        assert_eq!((f.derlem.unwrap().sira, f.altyazi.unwrap().sira), (2, 2));
        assert!(sz.siklik("c3po").unwrap().is_none());
        assert_eq!(sz.etkisiz_kelimeler().unwrap(), ["ama", "ve"]);
        assert_eq!(sz.yanlis_yazim("herkez").unwrap().unwrap().dogru, "herkes");
        assert!(sz.yanlis_yazim("yetiskinler").unwrap().is_none());
        assert!(sz.yanlis_yazim("cadenve").unwrap().is_none());
        assert_eq!(sz.deyim_ara("goz", None, 5).unwrap().len(), 1);
    }
}
