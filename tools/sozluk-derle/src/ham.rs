//! Proje sahibinin verdiği yerel ham dosyaların (`veri/yerel/ham/`) ayrıştırıcıları.
//!
//! Bu dosyaların kökeni ve lisansı belgelenmemiştir; her biri ayrı bir kaynak
//! olarak etiketlenir ve `--haric <kod>` ile derlemeden çıkarılabilir.
//! Büyük dosyalar `.gz` olarak saklanabilir; okuma saydamdır.

use crate::ayristir::viki_temizle;
use flate2::read::MultiGzDecoder;
use katip_sozluk::metin::{buyut_ilk, kucult, soz_anahtari, temizle};
use katip_sozluk::{Birlestirici, Cinsiyet, IliskiTipi, Kaynak, Ornek, OzelAdTuru, SozTipi, Tur};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

type Sonuc = Result<String, String>;

/// Kaynağın ham dosyasını bulur: `<dizin>/<ad>` ya da `<dizin>/<ad>.gz`.
pub fn ham_yolu(dizin: &Path, k: Kaynak) -> Option<PathBuf> {
    let ad = k.bilgi().ad;
    [dizin.join(ad), dizin.join(format!("{ad}.gz"))].into_iter().find(|y| y.is_file())
}

/// Dosyayı açar; `.gz` uzantılıysa açarak okur.
pub fn ac(yol: &Path) -> Result<Box<dyn BufRead>, String> {
    let f = File::open(yol).map_err(|e| format!("{}: {e}", yol.display()))?;
    let f = BufReader::with_capacity(1 << 20, f);
    Ok(if yol.extension().is_some_and(|u| u == "gz") {
        Box::new(BufReader::with_capacity(1 << 20, MultiGzDecoder::new(f)))
    } else {
        Box::new(f)
    })
}

fn tum_metin(yol: &Path) -> Result<String, String> {
    let mut s = String::new();
    ac(yol)?.read_to_string(&mut s).map_err(|e| format!("{}: {e}", yol.display()))?;
    Ok(s)
}

// ───────────────────────── Python sabit (repr) ayrıştırıcısı ─────────────────────────

/// `repr()` ile yazılmış Python değeri (liste/sözlük/dizgi/None/True/False/sayı).
#[derive(Debug, Clone, PartialEq)]
pub enum Py {
    Yok,
    Bool(bool),
    Sayi(String),
    Metin(String),
    Liste(Vec<Py>),
    Sozluk(Vec<(String, Py)>),
}

impl Py {
    pub fn al(&self, anahtar: &str) -> Option<&Py> {
        match self {
            Py::Sozluk(v) => v.iter().find(|(k, _)| k == anahtar).map(|(_, d)| d),
            _ => None,
        }
    }

    pub fn metin(&self, anahtar: &str) -> Option<&str> {
        match self.al(anahtar) {
            Some(Py::Metin(s)) => Some(s),
            _ => None,
        }
    }

    pub fn liste(&self, anahtar: &str) -> &[Py] {
        match self.al(anahtar) {
            Some(Py::Liste(v)) => v,
            _ => &[],
        }
    }
}

struct PyOkur<'a> {
    c: std::iter::Peekable<std::str::Chars<'a>>,
}

impl PyOkur<'_> {
    fn bosluk(&mut self) {
        while self.c.peek().is_some_and(|c| c.is_whitespace()) {
            self.c.next();
        }
    }

    fn bekle(&mut self, h: char) -> Result<(), String> {
        self.bosluk();
        match self.c.next() {
            Some(c) if c == h => Ok(()),
            diger => Err(format!("'{h}' bekleniyordu, {diger:?} bulundu")),
        }
    }

    fn onaltilik(&mut self, n: usize) -> Result<char, String> {
        let s: String = self.c.by_ref().take(n).collect();
        u32::from_str_radix(&s, 16).ok().and_then(char::from_u32).ok_or(format!("geçersiz kaçış \\{s}"))
    }

    fn dizgi(&mut self, tirnak: char) -> Result<String, String> {
        let mut o = String::new();
        loop {
            match self.c.next().ok_or("kapanmamış dizgi")? {
                c if c == tirnak => return Ok(o),
                '\\' => match self.c.next().ok_or("yarım kaçış")? {
                    'n' => o.push('\n'),
                    't' => o.push('\t'),
                    'r' => o.push('\r'),
                    'x' => o.push(self.onaltilik(2)?),
                    'u' => o.push(self.onaltilik(4)?),
                    'U' => o.push(self.onaltilik(8)?),
                    '\n' => {}
                    c @ ('\\' | '\'' | '"') => o.push(c),
                    c => {
                        o.push('\\');
                        o.push(c);
                    }
                },
                c => o.push(c),
            }
        }
    }

    fn deger(&mut self) -> Result<Py, String> {
        self.bosluk();
        match self.c.peek().copied().ok_or("beklenmeyen son")? {
            '[' => {
                self.c.next();
                let mut v = Vec::new();
                loop {
                    self.bosluk();
                    if self.c.peek() == Some(&']') {
                        self.c.next();
                        return Ok(Py::Liste(v));
                    }
                    v.push(self.deger()?);
                    self.bosluk();
                    if self.c.peek() == Some(&',') {
                        self.c.next();
                    }
                }
            }
            '{' => {
                self.c.next();
                let mut v = Vec::new();
                loop {
                    self.bosluk();
                    if self.c.peek() == Some(&'}') {
                        self.c.next();
                        return Ok(Py::Sozluk(v));
                    }
                    let Py::Metin(k) = self.deger()? else {
                        return Err("sözlük anahtarı dizgi olmalı".into());
                    };
                    self.bekle(':')?;
                    v.push((k, self.deger()?));
                    self.bosluk();
                    if self.c.peek() == Some(&',') {
                        self.c.next();
                    }
                }
            }
            t @ ('\'' | '"') => {
                self.c.next();
                Ok(Py::Metin(self.dizgi(t)?))
            }
            _ => {
                let mut s = String::new();
                while self.c.peek().is_some_and(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '+' | '_')) {
                    s.extend(self.c.next());
                }
                match s.as_str() {
                    "None" => Ok(Py::Yok),
                    "True" => Ok(Py::Bool(true)),
                    "False" => Ok(Py::Bool(false)),
                    _ if s.parse::<f64>().is_ok() => Ok(Py::Sayi(s)),
                    _ => Err(format!("tanınmayan değer '{s}'")),
                }
            }
        }
    }
}

/// Python `repr()` çıktısını ayrıştırır.
pub fn py_coz(s: &str) -> Result<Py, String> {
    let mut o = PyOkur { c: s.chars().peekable() };
    let d = o.deger()?;
    o.bosluk();
    match o.c.next() {
        None => Ok(d),
        Some(c) => Err(format!("değerden sonra fazladan '{c}'")),
    }
}

// ───────────────────────────── word_data_all.csv ─────────────────────────────

fn sozluk_turu(ad: &str) -> Option<Tur> {
    let ad = ad.trim_matches(|c: char| c == '(' || c == ')' || c.is_whitespace());
    if ad == "nesnesiz" || ad.starts_with('-') || ad.contains("fiil") {
        return Some(Tur::Eylem);
    }
    match ad {
        "isim" | "sıfat" | "zarf" | "ünlem" | "zamir" | "bağlaç" | "edat" => Tur::coz(ad),
        _ => None,
    }
}

fn mastar_mi(madde: &str) -> bool {
    let son = madde.rsplit(' ').next().unwrap_or("");
    son.chars().count() > 3 && (son.ends_with("mak") || son.ends_with("mek"))
}

/// sozluk.gov.tr yanıt biçimindeki sözlük dökümü. `cesit` 0 olanlar madde
/// başı, diğerleri bir madde altındaki deyim/atasözü/birleşik fiil kayıtlarıdır.
pub fn word_data(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let k = Kaynak::WordDataCsv;
    let mut okuyucu = csv::Reader::from_reader(ac(yol)?);
    let basliklar = okuyucu.headers().map_err(|e| e.to_string())?.clone();
    let sutun = |ad: &str| basliklar.iter().position(|h| h == ad).ok_or(format!("word_data_all.csv: '{ad}' sütunu yok"));
    let (i_madde, i_cesit, i_ozel, i_lisan, i_telaffuz, i_birlesik, i_anlam, i_atasozu) = (
        sutun("madde")?,
        sutun("cesit")?,
        sutun("ozel_mi")?,
        sutun("lisan")?,
        sutun("telaffuz")?,
        sutun("birlesikler")?,
        sutun("anlamlarListe")?,
        sutun("atasozu")?,
    );
    let (mut n, mut hucre, mut hata, mut tanim, mut soz, mut baglanti) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    let mut ilk_hata = String::new();
    for kayit in okuyucu.records() {
        let kayit = kayit.map_err(|e| format!("word_data_all.csv: {e}"))?;
        n += 1;
        let al = |i: usize| kayit.get(i).unwrap_or("").trim();
        let madde = al(i_madde);
        let mut coz = |ham: &str| -> Option<Py> {
            if ham.is_empty() {
                return None;
            }
            hucre += 1;
            match py_coz(ham) {
                Ok(d) => Some(d),
                Err(e) => {
                    hata += 1;
                    if ilk_hata.is_empty() {
                        ilk_hata = format!("{madde}: {e}");
                    }
                    None
                }
            }
        };
        let anlamlar = coz(al(i_anlam));
        if let Some(Py::Liste(v)) = coz(al(i_atasozu)) {
            baglanti += v.len() as u32;
        }
        let Some(Py::Liste(anlamlar)) = anlamlar else {
            continue;
        };
        let ornekler = |a: &Py| -> Vec<Ornek> {
            a.liste("orneklerListe")
                .iter()
                .filter_map(|o| Some(Ornek::yeni(o.metin("ornek")?, o.liste("yazar").first().and_then(|y| y.metin("tam_adi")))))
                .collect()
        };
        if al(i_cesit) != "0" {
            let mut kabul = false;
            for a in &anlamlar {
                let Some(metin) = a.metin("anlam") else { continue };
                let o = ornekler(a);
                kabul |= b.soz_ekle_tipsiz(k, None, madde, Some(&metin.replace('`', "\"")), o.first().map(|x| x.metin.as_str()));
            }
            soz += u32::from(kabul);
            continue;
        }
        let varsayilan = if al(i_ozel) == "1" {
            Some(Tur::OzelAd)
        } else if mastar_mi(madde) {
            Some(Tur::Eylem)
        } else {
            None
        };
        let mut son_tur: Option<Tur> = None;
        let mut kabul = 0u32;
        for a in &anlamlar {
            let Some(metin) = a.metin("anlam") else { continue };
            let mut etiketler = Vec::new();
            let mut tur = None;
            for o in a.liste("ozelliklerListe") {
                let Some(ad) = o.metin("tam_adi") else { continue };
                match (o.metin("tur"), sozluk_turu(ad)) {
                    (Some("3"), Some(t)) => tur = tur.or(Some(t)),
                    (Some("3"), None) => {}
                    _ => etiketler.push(ad.to_string()),
                }
            }
            // Türü yazılmamış anlamlar, sözlük geleneğince bir önceki anlamın türündedir.
            son_tur = tur.or(son_tur);
            let metin = metin.replace('`', "\"");
            kabul += u32::from(b.tanim_ekle_ayrintili(k, madde, son_tur.or(varsayilan), &metin, &ornekler(a), &etiketler));
        }
        tanim += kabul;
        if kabul > 0 {
            b.kelime_bilgisi_ekle(k, madde, Some(al(i_lisan)), Some(al(i_telaffuz)));
            for bir in al(i_birlesik).split(',') {
                b.birlesik_ekle(k, madde, bir);
            }
        }
    }
    let oran = if hucre == 0 { 0.0 } else { f64::from(hata) * 100.0 / f64::from(hucre) };
    Ok(format!(
        "{n} satır; {tanim} tanım, {soz} deyim/atasözü maddesi kabul edildi; Python-sabit ayrıştırma: {hucre} hücrede {hata} hata (%{oran:.3}){}; {baglanti} madde→söz bağlantısı okundu (bağlar veritabanında sözcük eşleştirmesiyle yeniden kurulur)",
        if ilk_hata.is_empty() { String::new() } else { format!(" — ilk hata: {ilk_hata}") }
    ))
}

// ───────────────────────────────── sozluk.xml ─────────────────────────────────

#[derive(Default)]
struct XAnlam {
    metin: String,
    bilgi: String,
    ornekler: Vec<Ornek>,
}

#[derive(Default)]
struct XGrup {
    bilgi: String,
    anlamlar: Vec<XAnlam>,
    birlesikler: Vec<String>,
    sozler: Vec<String>,
}

#[derive(Default)]
struct XKayit {
    kelime: String,
    gruplar: Vec<XGrup>,
}

/// "isim, eskimiş" gibi bir bilgi alanını (tür, etiketler) olarak ayırır.
fn bilgi_ayir(bilgi: &str) -> (Option<Tur>, Vec<String>) {
    let mut tur = None;
    let mut etiketler = Vec::new();
    for p in bilgi.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        match sozluk_turu(p) {
            Some(t) => tur = tur.or(Some(t)),
            None if p.contains("durum") || p.contains("edatıyla") => tur = tur.or(Some(Tur::Eylem)),
            None => etiketler.push(p.trim_matches(|c| c == '(' || c == ')').to_string()),
        }
    }
    (tur, etiketler)
}

pub fn sozluk_xml(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let k = Kaynak::SozlukXml;
    let mut okuyucu = Reader::from_reader(ac(yol)?);
    let mut kayitlar: Vec<XKayit> = Vec::new();
    let mut yigin: Vec<Vec<u8>> = Vec::new();
    let mut ornek = (String::new(), String::new());
    let mut tampon = Vec::new();
    loop {
        match okuyucu.read_event_into(&mut tampon).map_err(|e| format!("sozluk.xml: {e}"))? {
            Event::Start(e) => {
                match e.name().as_ref() {
                    b"kayit" => kayitlar.push(XKayit::default()),
                    b"grup" => kayitlar.last_mut().ok_or("sozluk.xml: kayıtsız grup")?.gruplar.push(XGrup::default()),
                    b"grup_anlam" => {
                        if let Some(g) = kayitlar.last_mut().and_then(|x| x.gruplar.last_mut()) {
                            g.anlamlar.push(XAnlam::default());
                        }
                    }
                    b"ornek" => ornek = (String::new(), String::new()),
                    _ => {}
                }
                yigin.push(e.name().as_ref().to_vec());
            }
            Event::End(e) => {
                if e.name().as_ref() == b"ornek" {
                    if let Some(a) = kayitlar.last_mut().and_then(|x| x.gruplar.last_mut()).and_then(|g| g.anlamlar.last_mut()) {
                        a.ornekler.push(Ornek::yeni(ornek.0.trim(), Some(ornek.1.as_str())));
                    }
                }
                yigin.pop();
            }
            Event::Text(t) => {
                let s = t.unescape().map_err(|e| e.to_string())?;
                let Some(kayit) = kayitlar.last_mut() else { continue };
                let etiket = yigin.last().map(Vec::as_slice).unwrap_or(b"");
                let ust = yigin.iter().rev().nth(1).map(Vec::as_slice).unwrap_or(b"");
                let grup = kayit.gruplar.last_mut();
                match (etiket, grup) {
                    (b"kelime", _) => kayit.kelime.push_str(&s),
                    (b"grup_bilgi", Some(g)) => g.bilgi.push_str(&s),
                    (b"anlam", Some(g)) => {
                        if let Some(a) = g.anlamlar.last_mut() {
                            a.metin.push_str(&s);
                        }
                    }
                    (b"bilgi", Some(g)) => {
                        if let Some(a) = g.anlamlar.last_mut() {
                            a.bilgi.push_str(&s);
                        }
                    }
                    (b"ornek_metin", _) => ornek.0.push_str(&s),
                    (b"ornek_kaynak", _) => ornek.1.push_str(&s),
                    (b"soz", Some(g)) if ust == b"grup_birlesiksoz" => g.birlesikler.push(s.trim().to_string()),
                    (b"soz", Some(g)) => g.sozler.push(s.trim().to_string()),
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
        tampon.clear();
    }

    // Bir madde altında "atasözü, deyim, birleşik fiil" olarak listelenen kayıtlar söz sayılır.
    let soz_kumesi: HashSet<String> =
        kayitlar.iter().flat_map(|x| &x.gruplar).flat_map(|g| &g.sozler).map(|s| soz_anahtari(s)).collect();
    let (mut tanim, mut soz, mut liste) = (0u32, 0u32, 0u32);
    for x in &kayitlar {
        let kelime = x.kelime.trim();
        let soz_mu = kelime.contains(' ') && soz_kumesi.contains(&soz_anahtari(kelime));
        for g in &x.gruplar {
            let (grup_turu, grup_etiketi) = bilgi_ayir(&g.bilgi);
            for (sira, a) in g.anlamlar.iter().enumerate() {
                if soz_mu {
                    soz += u32::from(b.soz_ekle_tipsiz(k, None, kelime, Some(&a.metin), a.ornekler.first().map(|o| o.metin.as_str())));
                    continue;
                }
                let (tur, mut etiketler) = bilgi_ayir(&a.bilgi);
                // Grup başlığındaki etiketler ("isim, anatomi") sözlük biçiminde yalnızca
                // ilk anlama aittir; hepsine yayılırsa "göz → oda" bile "anatomi" olur.
                if sira == 0 {
                    etiketler.extend(grup_etiketi.iter().cloned());
                }
                let tur = tur.or(grup_turu).or(mastar_mi(kelime).then_some(Tur::Eylem));
                tanim += u32::from(b.tanim_ekle_ayrintili(k, kelime, tur, &a.metin, &a.ornekler, &etiketler));
            }
            for bir in &g.birlesikler {
                b.birlesik_ekle(k, kelime, bir);
            }
            for s in &g.sozler {
                liste += u32::from(b.soz_ekle_tipsiz(k, None, s, None, None));
            }
        }
    }
    if kayitlar.is_empty() {
        return Err("sozluk.xml: hiç <kayit> bulunamadı".into());
    }
    Ok(format!("{} kayıt; {tanim} tanım, {soz} deyim/atasözü anlamı, {liste} madde altı söz listesi öğesi kabul edildi", kayitlar.len()))
}

// ───────────────────────────── MySQL dökümleri ─────────────────────────────

/// Bir MySQL dökümündeki tüm `INSERT … VALUES (…),(…);` satırlarının değerlerini döndürür.
pub fn sql_satirlari(metin: &str) -> Result<Vec<Vec<String>>, String> {
    let mut satirlar = Vec::new();
    let mut kalan = metin;
    while let Some(i) = kalan.find("INSERT INTO") {
        kalan = &kalan[i..];
        let Some(v) = kalan.find("VALUES") else { break };
        let mut c = kalan[v + 6..].char_indices().peekable();
        let govde = &kalan[v + 6..];
        let mut son = govde.len();
        let mut satir: Option<Vec<String>> = None;
        while let Some((konum, h)) = c.next() {
            match (h, satir.as_mut()) {
                (';', None) => {
                    son = konum + 1;
                    break;
                }
                ('(', None) => satir = Some(Vec::new()),
                (')', Some(_)) => satirlar.extend(satir.take()),
                ('\'', Some(s)) => {
                    let mut d = String::new();
                    loop {
                        match c.next().ok_or("kapanmamış SQL dizgisi")?.1 {
                            '\\' => match c.next().ok_or("yarım SQL kaçışı")?.1 {
                                'n' => d.push('\n'),
                                'r' => d.push('\r'),
                                't' => d.push('\t'),
                                '0' => {}
                                diger => d.push(diger),
                            },
                            '\'' if c.peek().is_some_and(|x| x.1 == '\'') => {
                                c.next();
                                d.push('\'');
                            }
                            '\'' => break,
                            diger => d.push(diger),
                        }
                    }
                    s.push(d);
                }
                (h, Some(s)) if !h.is_whitespace() && h != ',' => {
                    let mut d = String::from(h);
                    while let Some(x) = c.next_if(|x| !matches!(x.1, ',' | ')')) {
                        d.push(x.1);
                    }
                    s.push(d.trim().to_string());
                }
                _ => {}
            }
        }
        kalan = &govde[son.min(govde.len())..];
    }
    Ok(satirlar)
}

fn html_ayikla(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut etiket = false;
    for c in s.chars() {
        match c {
            '<' => etiket = true,
            '>' if etiket => {
                etiket = false;
                o.push(' ');
            }
            _ if !etiket => o.push(c),
            _ => {}
        }
    }
    temizle(&o.replace("&quot;", "\"").replace("&amp;", "&").replace("&nbsp;", " ").replace("&lt;", "<").replace("&gt;", ">"))
}

/// Deyim açıklamasını anlamlara böler: (anlam, örnek) çiftleri. Örnekler
/// `<b>…</b>` içindedir; anlamlar `<br />` ile ayrılır ve "1." gibi numaralıdır.
pub fn deyim_aciklamasi(aciklama: &str) -> Vec<(String, Option<String>)> {
    let mut sonuc = Vec::new();
    for parca in aciklama.replace("<br>", "<br />").replace("<br/>", "<br />").split("<br />") {
        let mut anlam = String::new();
        let mut ornekler: Vec<String> = Vec::new();
        let mut kalan = parca;
        while let Some(i) = kalan.find("<b>") {
            anlam.push_str(&kalan[..i]);
            let ic = &kalan[i + 3..];
            let j = ic.find("</b>").unwrap_or(ic.len());
            ornekler.push(html_ayikla(&ic[..j]));
            kalan = &ic[(j + 4).min(ic.len())..];
        }
        anlam.push_str(kalan);
        let mut anlam = html_ayikla(&anlam);
        // Anlam, örneğin çevresine yazılmışsa ("<b>…</b> anlamında kullanılır") tümünü anlam say.
        let ornek = if anlam.chars().filter(|c| c.is_alphabetic()).count() < 25 && anlam.contains("anlamında") {
            anlam = html_ayikla(parca);
            None
        } else {
            ornekler.into_iter().find(|o| !o.is_empty())
        };
        let anlam = anlam.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ').to_string();
        if !anlam.is_empty() {
            sonuc.push((anlam, ornek));
        }
    }
    sonuc
}

/// Deyim başlıkları dosyada büyük harfle başlar; özel adla başlamayanların ilk
/// harfi küçültülür ("Göz boyamak" → "göz boyamak").
pub fn deyim_basligi(ad: &str) -> String {
    const OZEL: &[&str] = &[
        "Allah", "Tanrı", "Hak", "Hızır", "Nuh", "Azrail", "Mevla", "Hanya", "Konya", "Kâbe", "Çin", "Arap", "Acem",
        "Rum", "Frenk", "Ali", "Abbas", "Mısır", "Kerbela", "Karun", "Eyüp", "Yusuf", "Hint", "Bağdat", "Halep", "Şam",
        "Truva", "İsa", "Musa", "Yunus", "Türk", "Osmanlı", "Nasrettin", "Rabb", "Azap", "Hazreti", "Hz",
    ];
    let ad = ad.trim();
    let ilk = ad.split(' ').next().unwrap_or("");
    if OZEL.iter().any(|o| ilk.starts_with(o)) {
        return ad.to_string();
    }
    match ad.chars().next() {
        Some(c) => format!("{}{}", kucult(c.encode_utf8(&mut [0; 4])), &ad[c.len_utf8()..]),
        None => String::new(),
    }
}

pub fn deyimler_sql(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let satirlar = sql_satirlari(&tum_metin(yol)?)?;
    let (mut kabul, mut ornekli) = (0u32, 0u32);
    for s in &satirlar {
        let [_, ad, aciklama] = s.as_slice() else { continue };
        let ad = &deyim_basligi(ad);
        let anlamlar = deyim_aciklamasi(aciklama);
        if anlamlar.is_empty() {
            kabul += u32::from(b.soz_ekle(Kaynak::DeyimlerSql, SozTipi::Deyim, ad, None, None));
        }
        for (i, (anlam, ornek)) in anlamlar.iter().enumerate() {
            let ok = b.soz_ekle(Kaynak::DeyimlerSql, SozTipi::Deyim, ad, Some(anlam), ornek.as_deref());
            kabul += u32::from(ok && i == 0);
            ornekli += u32::from(ok && ornek.is_some());
        }
    }
    Ok(format!("{} satır, {kabul} deyim kabul edildi ({ornekli} anlam örnekli)", satirlar.len()))
}

pub fn bulmaca_sql(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let k = Kaynak::BulmacaSql;
    let satirlar = sql_satirlari(&tum_metin(yol)?)?;
    let tek_sozcuk = |s: &str| !s.is_empty() && s.chars().all(char::is_alphabetic);
    let (mut kabul, mut iliski) = (0u32, 0u32);
    for s in &satirlar {
        let [_, soru, cevap] = s.as_slice() else { continue };
        // Yanıtlar büyük harflidir: Türkçe kurallarıyla küçültülür (İ→i, I→ı).
        let yanitlar: Vec<String> = cevap.split(',').map(|y| kucult(&temizle(y))).filter(|y| !y.is_empty()).collect();
        kabul += u32::from(b.bulmaca_ekle(k, soru, &yanitlar.join(", ")));
        let soru = temizle(soru);
        if tek_sozcuk(&soru) {
            for y in yanitlar.iter().filter(|y| tek_sozcuk(y)) {
                iliski += u32::from(b.iliski_ekle(k, IliskiTipi::EsAnlam, &soru, y));
            }
        }
    }
    Ok(format!("{} satır, {kabul} soru kabul edildi; tek sözcüklü sorulardan {iliski} eş anlam ilişkisi", satirlar.len()))
}

pub fn turkce_sozluk_sql(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let satirlar = sql_satirlari(&tum_metin(yol)?)?;
    let (mut kabul, mut yok) = (0u32, 0u32);
    for s in &satirlar {
        let [_, kelime, anlam] = s.as_slice() else { continue };
        let anlam = html_ayikla(anlam);
        if anlam == "yok" || anlam.is_empty() {
            yok += 1;
            continue;
        }
        kabul += u32::from(b.tanim_ekle_ayrintili(Kaynak::TurkceSozlukSql, kelime, None, &anlam, &[], &[]));
    }
    Ok(format!("{} satır, {kabul} tanım kabul edildi, {yok} 'yok'/boş satır atlandı", satirlar.len()))
}

// ───────────────────────────── Yöresel kelimeler ─────────────────────────────

/// Plaka kodu (1–81) → il adı.
const ILLER: [&str; 81] = [
    "Adana", "Adıyaman", "Afyonkarahisar", "Ağrı", "Amasya", "Ankara", "Antalya", "Artvin", "Aydın", "Balıkesir", "Bilecik", "Bingöl", "Bitlis",
    "Bolu", "Burdur", "Bursa", "Çanakkale", "Çankırı", "Çorum", "Denizli", "Diyarbakır", "Edirne", "Elazığ", "Erzincan", "Erzurum", "Eskişehir",
    "Gaziantep", "Giresun", "Gümüşhane", "Hakkâri", "Hatay", "Isparta", "Mersin", "İstanbul", "İzmir", "Kars", "Kastamonu", "Kayseri",
    "Kırklareli", "Kırşehir", "Kocaeli", "Konya", "Kütahya", "Malatya", "Manisa", "Kahramanmaraş", "Mardin", "Muğla", "Muş", "Nevşehir",
    "Niğde", "Ordu", "Rize", "Sakarya", "Samsun", "Siirt", "Sinop", "Sivas", "Tekirdağ", "Tokat", "Trabzon", "Tunceli", "Şanlıurfa", "Uşak",
    "Van", "Yozgat", "Zonguldak", "Aksaray", "Bayburt", "Karaman", "Kırıkkale", "Batman", "Şırnak", "Bartın", "Ardahan", "Iğdır", "Yalova",
    "Karabük", "Kilis", "Osmaniye", "Düzce",
];

/// `alan: '...'` biçimindeki tek tırnaklı bir TypeScript alanını okur (`'` kaçışıyla).
fn ts_alani(satir: &str, alan: &str) -> Option<String> {
    let bas = satir.find(&format!("{alan}: '"))? + alan.len() + 3;
    let mut o = String::new();
    let mut kacis = false;
    for c in satir[bas..].chars() {
        match (kacis, c) {
            (true, _) => {
                o.push(c);
                kacis = false;
            }
            (false, '\\') => kacis = true,
            (false, '\'') => return Some(o),
            _ => o.push(c),
        }
    }
    None
}

/// erhanmeydan/yoresel-kelimeler deposunun örnek kayıtları (`scripts/seed-entries.ts`).
/// Kelimeler "yöresel" ve il adı etiketli tanım, deyim/atasözleri il notuyla söz olarak eklenir.
pub fn yoresel_kelimeler(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let k = Kaynak::YoreselKelimeler;
    let (mut satir_sayisi, mut tanim, mut soz, mut atlanan) = (0u32, 0u32, 0u32, 0u32);
    for satir in tum_metin(yol)?.lines() {
        let satir = satir.trim();
        if !satir.starts_with("{ word:") {
            continue;
        }
        satir_sayisi += 1;
        let (Some(kelime), Some(tip), Some(anlam)) = (ts_alani(satir, "word"), ts_alani(satir, "type"), ts_alani(satir, "meaning")) else {
            atlanan += 1;
            continue;
        };
        let ornek = ts_alani(satir, "exampleSentence").filter(|o| !o.trim().is_empty());
        let il = ts_alani(satir, "plateCode").and_then(|p| p.parse::<usize>().ok()).and_then(|n| ILLER.get(n.wrapping_sub(1)).copied());
        match tip.as_str() {
            "kelime" => {
                let mut etiketler = vec!["yöresel".to_string()];
                etiketler.extend(il.map(str::to_string));
                let ornekler: Vec<Ornek> = ornek.iter().map(|o| Ornek::yeni(o.as_str(), None)).collect();
                tanim += u32::from(b.tanim_ekle_ayrintili(k, &kelime, None, &anlam, &ornekler, &etiketler));
            }
            "deyim" | "atasözü" => {
                let tip = if tip == "deyim" { SozTipi::Deyim } else { SozTipi::Atasozu };
                let anlam = il.map_or(anlam.clone(), |il| format!("{anlam} (yöre: {il})"));
                soz += u32::from(b.soz_ekle(k, tip, &kelime, Some(&anlam), ornek.as_deref()));
            }
            _ => atlanan += 1,
        }
    }
    Ok(format!("{satir_sayisi} kayıt, {tanim} yöresel tanım ve {soz} deyim/atasözü kabul edildi, {atlanan} atlandı"))
}

// ───────────────────────────── Atasözü listeleri ─────────────────────────────

fn sablonsuz(s: &str) -> String {
    let mut o = String::new();
    let mut kalan = s;
    while let Some(i) = kalan.find("{{") {
        o.push_str(&kalan[..i]);
        kalan = kalan[i..].find("}}").map_or("", |j| &kalan[i + j + 2..]);
    }
    o.push_str(kalan);
    o
}

/// Atasözü sayfasının vikimetninden anlam satırlarını çıkarır (`:[1] …` ve `# …`).
pub fn vikimetin_anlamlari(vikimetin: &str) -> Vec<String> {
    let mut anlamlar = Vec::new();
    let mut baslik = 0;
    for satir in vikimetin.lines().map(str::trim) {
        if satir.starts_with("====") {
            baslik += 1;
            continue;
        }
        // Yalnızca ilk alt başlıktan (Köken, Kaynakça...) önceki anlam satırları.
        if baslik > 0 || satir.starts_with("#:") || satir.starts_with("#*") {
            continue;
        }
        let govde = if let Some(k) = satir.strip_prefix(':') {
            let k = k.trim_start();
            let Some(k) = k.strip_prefix('[') else { continue };
            let Some((no, k)) = k.split_once(']') else { continue };
            if !no.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            k
        } else if let Some(k) = satir.strip_prefix('#') {
            k
        } else {
            continue;
        };
        // Aynı satıra yapışmış alt başlık ("….====Kaynakça====") anlamın parçası değildir.
        let govde = govde.split("==").next().unwrap_or("");
        let temiz = viki_temizle(&sablonsuz(govde));
        if temiz.chars().filter(|c| c.is_alphabetic()).count() >= 4 {
            anlamlar.push(temiz);
        }
    }
    anlamlar
}

/// Vikisözlük atasözü sayfalarının ham vikimetni (kaynak: Vikisözlük).
pub fn atasozleri_ham(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    // Vikimetni boş olan satırlar eksik sütunlu olabilir.
    let mut okuyucu = csv::ReaderBuilder::new().flexible(true).from_reader(ac(yol)?);
    let (mut n, mut anlamli, mut anlamsiz) = (0u32, 0u32, 0u32);
    for kayit in okuyucu.records() {
        let kayit = kayit.map_err(|e| format!("atasozleri_ham.csv: {e}"))?;
        n += 1;
        let (baslik, vikimetin) = (kayit.get(0).unwrap_or(""), kayit.get(2).unwrap_or(""));
        let anlamlar = vikimetin_anlamlari(vikimetin);
        if anlamlar.is_empty() {
            anlamsiz += u32::from(b.soz_ekle(Kaynak::Vikisozluk, SozTipi::Atasozu, baslik, None, None));
        }
        for (i, a) in anlamlar.iter().enumerate() {
            anlamli += u32::from(b.soz_ekle(Kaynak::Vikisozluk, SozTipi::Atasozu, baslik, Some(a), None) && i == 0);
        }
    }
    Ok(format!("atasozleri_ham.csv: {n} sayfa; {anlamli} atasözü anlamıyla, {anlamsiz} anlamsız kabul edildi"))
}

pub fn atasozleri_txt(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let (mut n, mut kabul) = (0u32, 0u32);
    for satir in tum_metin(yol)?.lines().filter(|s| !s.trim().is_empty()) {
        n += 1;
        kabul += u32::from(b.soz_ekle(Kaynak::AtasozleriTxt, SozTipi::Atasozu, satir, None, None));
    }
    Ok(format!("{n} satır, {kabul} kabul edildi"))
}

pub fn atasozleri_json(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let v: serde_json::Value = serde_json::from_str(&tum_metin(yol)?).map_err(|e| format!("DATA.json: {e}"))?;
    let harfler = v["data"].as_object().ok_or("DATA.json: 'data' nesnesi yok")?;
    let (mut n, mut kabul) = (0u32, 0u32);
    for metin in harfler.values().filter_map(|l| l.as_array()).flatten().filter_map(|x| x.as_str()) {
        n += 1;
        kabul += u32::from(b.soz_ekle(Kaynak::AtasozleriJson, SozTipi::Atasozu, metin, None, None));
    }
    Ok(format!("{n} atasözü, {kabul} kabul edildi"))
}

// ───────────────────────────── Yazım listeleri ─────────────────────────────

fn ayracsiz(s: &str) -> String {
    match (s.find('('), s.rfind(')')) {
        (Some(i), Some(j)) if i < j => format!("{}{}", &s[..i], &s[j + 1..]),
        _ => s.to_string(),
    }
}

/// Satır başına bir sözcük; yazım kılavuzunda `sözcük,-ek` biçiminde ek ipucu olabilir.
pub fn yazim_listesi(k: Kaynak, yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let (mut n, mut kabul, mut ekli) = (0u32, 0u32, 0u32);
    for satir in tum_metin(yol)?.lines().map(str::trim).filter(|s| !s.is_empty()) {
        n += 1;
        // "a / e", "gerek ... gerek ..." gibi çiftli gösterimler sözcük değildir.
        if satir.contains('/') || satir.contains("...") {
            continue;
        }
        let (kelime, ek) = match satir.split_once(',') {
            Some((s, e)) if e.trim().starts_with('-') => (s, Some(e.trim())),
            _ => (satir, None),
        };
        if b.yazim_ekle(k, ayracsiz(kelime).trim(), ek) {
            kabul += 1;
            ekli += u32::from(ek.is_some());
        }
    }
    Ok(format!("{n} satır, {kabul} sözcük kabul edildi ({ekli} tanesi ek ipuçlu)"))
}

// ───────────────────────────────── Özel adlar ─────────────────────────────────

pub fn isim_listesi(k: Kaynak, cinsiyet: Option<Cinsiyet>, yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let (mut n, mut kabul) = (0u32, 0u32);
    for satir in tum_metin(yol)?.lines().map(str::trim).filter(|s| !s.is_empty()) {
        n += 1;
        kabul += u32::from(b.ozel_ad_ekle(k, satir, OzelAdTuru::Kisi, cinsiyet, None, None, None));
    }
    Ok(format!("{n} satır, {kabul} ad kabul edildi (harf dışı karakter içerenler atıldı)"))
}

/// Kişi adları sözlüğü: İSİM, KÖKEN, CİNSİYET, SÖYLEYİŞ, ANLAM sütunları.
pub fn isimler_sozlugu(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    use calamine::{open_workbook_auto, Data, Reader as _};
    let mut kitap = open_workbook_auto(yol).map_err(|e| format!("{}: {e}", yol.display()))?;
    let (mut n, mut kabul, mut anlamli) = (0u32, 0u32, 0u32);
    for ad in kitap.sheet_names().to_owned() {
        let Ok(sayfa) = kitap.worksheet_range(&ad) else { continue };
        let mut satirlar = sayfa.rows();
        let Some(baslik) = satirlar.next() else { continue };
        let hucre = |d: &Data| temizle(&d.to_string());
        let sutun = |adlar: &[&str]| baslik.iter().position(|h| adlar.contains(&kucult(&hucre(h)).as_str()));
        let Some(i_ad) = sutun(&["isim", "ad"]) else { continue };
        let (i_koken, i_cins, i_soy, i_anlam) =
            (sutun(&["köken"]), sutun(&["cinsiyet"]), sutun(&["söyleyiş"]), sutun(&["anlam"]));
        for s in satirlar {
            let al = |i: Option<usize>| i.and_then(|i| s.get(i)).map(hucre).filter(|x| !x.is_empty());
            let Some(isim) = al(Some(i_ad)) else { continue };
            n += 1;
            let cins = al(i_cins).map(|c| kucult(&c)).and_then(|c| {
                match (c.contains("erkek"), c.contains("kız") || c.contains("kadın")) {
                    (true, true) => Some(Cinsiyet::Uniseks),
                    (true, false) => Some(Cinsiyet::Erkek),
                    (false, true) => Some(Cinsiyet::Kadin),
                    _ => None,
                }
            });
            let anlam = al(i_anlam);
            if b.ozel_ad_ekle(Kaynak::IsimlerSozlugu, &isim, OzelAdTuru::Kisi, cins, al(i_koken).as_deref(), al(i_soy).as_deref(), anlam.as_deref()) {
                kabul += 1;
                anlamli += u32::from(anlam.is_some());
            }
        }
    }
    if n == 0 {
        return Err("isimler sözlüğü: 'İSİM' sütunlu sayfa bulunamadı".into());
    }
    Ok(format!("{n} satır, {kabul} ad kabul edildi ({anlamli} tanesi anlamlı)"))
}

/// Büyük harfli bir yer adını gösterim biçimine çevirir: "AFYONKARAHİSAR" → "Afyonkarahisar".
pub fn baslik_bicimi(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for parca in kucult(s).split_inclusive([' ', '-']) {
        o.push_str(&buyut_ilk(parca));
    }
    o
}

pub fn yer_isimleri(yol: &Path, b: &mut Birlestirici) -> Sonuc {
    let (mut n, mut kabul) = (0u32, 0u32);
    for satir in tum_metin(yol)?.lines().map(str::trim).filter(|s| !s.is_empty()) {
        n += 1;
        // Kısaltmalı ("M.AKİF ERSOY") ve rakamlı ("100.YIL") adlar güvenle açılamaz.
        if satir.contains(['.', ':']) || satir.chars().any(|c| c.is_ascii_digit()) {
            continue;
        }
        let ad = baslik_bicimi(&temizle(&ayracsiz(satir)));
        kabul += u32::from(b.ozel_ad_ekle(Kaynak::YerIsimleri, &ad, OzelAdTuru::Yer, None, None, None, None));
    }
    Ok(format!("{n} satır, {kabul} kabul edildi (yinelenen adlar veritabanında tekilleşir; kısaltmalı/rakamlı adlar atıldı)"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use katip_sozluk::Sozluk;

    #[test]
    fn python_sabitleri() {
        let d = py_coz(r#"[{'a': '1', 'b': None, 'c': [{'x': "Evini a'dan z'ye değiştirdi."}], 'd': True, 'e': 3.5, 'f': 'tek \' tırnak \\ \n \x41 ğ'}]"#).unwrap();
        let Py::Liste(v) = &d else { panic!() };
        assert_eq!(v[0].metin("a"), Some("1"));
        assert_eq!(v[0].al("b"), Some(&Py::Yok));
        assert_eq!(v[0].liste("c")[0].metin("x"), Some("Evini a'dan z'ye değiştirdi."));
        assert_eq!(v[0].al("d"), Some(&Py::Bool(true)));
        assert_eq!(v[0].al("e"), Some(&Py::Sayi("3.5".into())));
        assert_eq!(v[0].metin("f"), Some("tek ' tırnak \\ \n A ğ"));
        assert_eq!(py_coz("[]").unwrap(), Py::Liste(vec![]));
        assert_eq!(py_coz(" {} ").unwrap(), Py::Sozluk(vec![]));
        assert!(py_coz("[{'a': 'kapanmamış}]").is_err());
        assert!(py_coz("[1, 2] fazlası").is_err());
        assert!(py_coz("{'a' 1}").is_err());
        assert!(py_coz("bilinmeyen").is_err());
    }

    #[test]
    fn sql_dokumu() {
        let sql = "CREATE TABLE `t` (x int);\n\nINSERT INTO `t` (`a`, `b`, `c`) VALUES\n(1,\t'Abay\\'ın; (adı)',\t'A, B'),\n(2,\t'iki''li',\tNULL);\nINSERT INTO `t` VALUES (3, 'x', 'y');\n";
        let s = sql_satirlari(sql).unwrap();
        assert_eq!(s.len(), 3);
        assert_eq!(s[0], ["1", "Abay'ın; (adı)", "A, B"]);
        assert_eq!(s[1], ["2", "iki'li", "NULL"]);
        assert_eq!(s[2], ["3", "x", "y"]);
    }

    #[test]
    fn deyim_aciklamalari() {
        let a = deyim_aciklamasi("1. Yola çıkmaya kesin kararlı. <b>Abbas yolcu! Daha fazla oyalamayın. </b> <br />2. Ölmek üzere (olan). <b>Komaya girdi.</b>");
        assert_eq!(a, vec![
            ("Yola çıkmaya kesin kararlı.".to_string(), Some("Abbas yolcu! Daha fazla oyalamayın.".to_string())),
            ("Ölmek üzere (olan).".to_string(), Some("Komaya girdi.".to_string())),
        ]);
        let a = deyim_aciklamasi("<b>Tamam, ama sen neci oluyorsun</b> anlamında kullanılır.");
        assert_eq!(a, vec![("Tamam, ama sen neci oluyorsun anlamında kullanılır.".to_string(), None)]);
        assert!(deyim_aciklamasi("  ").is_empty());
    }

    #[test]
    fn vikimetin() {
        let w = "==Türkçe==\n===Atasözü===\n{{başlık başı|tr|atasözü}}\n[[Dünya]] bir, işin bin\n\n:[1] Bu [[dünya]]da türlü {{t|x}}durumlar ortaya çıkar.\n:[2] İkinci anlam.\n\n====Köken====\n:[1] {{k|dil=tr|otk}} [[Alp yağıda]]\n";
        assert_eq!(vikimetin_anlamlari(w), ["Bu dünyada türlü durumlar ortaya çıkar.", "İkinci anlam."]);
        let w = "{{başlık başı|tr|atasözü}}\n# [[ekmek parası|Ekmek parası]] kazanmak ayıp değildir.\n#: örnek\n";
        assert_eq!(vikimetin_anlamlari(w), ["Ekmek parası kazanmak ayıp değildir."]);
        assert_eq!(vikimetin_anlamlari(":[1] Böyle şeyler beklenmez.====Kaynakça===="), ["Böyle şeyler beklenmez."]);
    }

    #[test]
    fn yardimcilar() {
        assert_eq!(baslik_bicimi("AFYONKARAHİSAR"), "Afyonkarahisar");
        assert_eq!(baslik_bicimi("IĞDIR"), "Iğdır");
        assert_eq!(baslik_bicimi("İSTANBUL YOLU-IŞIKLAR"), "İstanbul Yolu-Işıklar");
        assert_eq!(ayracsiz("Abana (ilçe)").trim(), "Abana");
        assert_eq!(deyim_basligi("İğne atsan yere düşmez"), "iğne atsan yere düşmez");
        assert_eq!(deyim_basligi("Işık tutmak"), "ışık tutmak");
        assert_eq!(deyim_basligi("Allah'a emanet"), "Allah'a emanet");
        assert_eq!(bilgi_ayir("isim,  anatomi"), (Some(Tur::Ad), vec!["anatomi".to_string()]));
        assert_eq!(bilgi_ayir("(-i durum ekiyle kullanılan fiil, -e durum ekiyle kullanılan fiil)").0, Some(Tur::Eylem));
        assert_eq!(bilgi_ayir("(nesne almayan fiil)"), (Some(Tur::Eylem), vec![]));
        assert_eq!(bilgi_ayir("eskimiş"), (None, vec!["eskimiş".to_string()]));
    }

    #[test]
    fn ham_dosyalar_uctan_uca() {
        let d = tempfile::tempdir().unwrap();
        let yaz = |ad: &str, icerik: &str| {
            let y = d.path().join(ad);
            std::fs::write(&y, icerik).unwrap();
            y
        };
        let mut b = Birlestirici::yeni();
        // word_data_all.csv (.gz olarak, saydam okuma)
        let csv = "madde_id,cesit,madde,ozel_mi,lisan,telaffuz,birlesikler,anlamlarListe,atasozu\n\
1,0,acube,0,Arapça uʿcūbe,acu:be,,\"[{'anlam': 'Tuhaf kimse', 'orneklerListe': [{'ornek': 'Acubelerin diline düşmekten korkuyorum.', 'yazar': [{'tam_adi': 'Peyami Safa'}]}], 'ozelliklerListe': [{'tur': '3', 'tam_adi': 'isim'}, {'tur': '4', 'tam_adi': 'mecaz'}]}, {'anlam': 'Tuhaf, garip şey'}]\",\n\
2,0,göz,0,,,\"göz akı, gözyaşı\",\"[{'anlam': 'Görme organı', 'ozelliklerListe': [{'tur': '3', 'tam_adi': 'isim'}, {'tur': '1', 'tam_adi': 'anatomi'}]}]\",\"[{'madde_id': '3', 'madde': 'göz atmak', 'on_taki': None}]\"\n\
3,2,göz atmak,0,,,,\"[{'anlam': 'kısa bir süre bakıvermek', 'orneklerListe': [{'ornek': 'Pencereye göz atıyorum.', 'yazar_id': '0'}]}]\",\n\
4,1,damlaya damlaya göl olur,0,,,,\"[{'anlam': '`azar azar biriken şeyler çoğalır` anlamında kullanılan bir söz'}]\",\n\
5,0,bozuk,0,,,,\"[{'anlam': 'kapanmamış}]\",\n\
6,0,gelmek,0,,,,\"[{'anlam': 'Ulaşmak, varmak', 'ozelliklerListe': [{'tur': '3', 'tam_adi': 'nesnesiz'}]}]\",\n";
        let y = d.path().join("word_data_all.csv.gz");
        let mut gz = flate2::write::GzEncoder::new(File::create(&y).unwrap(), flate2::Compression::fast());
        std::io::Write::write_all(&mut gz, csv.as_bytes()).unwrap();
        gz.finish().unwrap();
        assert_eq!(ham_yolu(d.path(), Kaynak::WordDataCsv), Some(y.clone()));
        let rapor = word_data(&y, &mut b).unwrap();
        assert!(rapor.contains("7 hücrede 1 hata"), "{rapor}");

        let y = yaz("sozluk.xml", "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<sozluk>\n<kayit><kelime>göz</kelime><grup><grup_ID>göz</grup_ID><grup_bilgi>isim,  anatomi</grup_bilgi>\
<grup_anlam><anlam>Görme organı.</anlam></grup_anlam>\
<grup_anlam><anlam>Delik, boşluk</anlam><ornek><ornek_metin>Köprünün gözleri kazılmıştır.</ornek_metin><ornek_kaynak>S. F. Abasıyanık</ornek_kaynak></ornek></grup_anlam>\
<grup_atasozu_deyim_birlesikfiil><soz>göz boyamak</soz></grup_atasozu_deyim_birlesikfiil><grup_birlesiksoz><soz>göz bebeği</soz></grup_birlesiksoz></grup></kayit>\n\
<kayit><kelime>göz boyamak</kelime><grup><grup_ID>göz boyamak</grup_ID><grup_anlam><anlam>Gösterişle aldatmak.</anlam></grup_anlam></grup></kayit>\n\
<kayit><kelime>abanmak</kelime><grup><grup_ID>abanmak</grup_ID><grup_bilgi>(-e durum ekiyle kullanılan fiil)</grup_bilgi><grup_anlam><anlam>Yaslanmak &amp; dayanmak.</anlam></grup_anlam></grup></kayit>\n</sozluk>\n");
        assert!(sozluk_xml(&y, &mut b).unwrap().starts_with("3 kayıt; 3 tanım, 1 deyim"));

        let y = yaz("deyimler.sql", "INSERT INTO `deyimler` (`deyim_id`, `deyim_adi`, `deyim_aciklama`) VALUES\n(1,\t'Göz boyamak',\t'Gösterişle aldatmak. <b>Bu rapor göz boyamak için yazılmış. </b>');\n");
        assert!(deyimler_sql(&y, &mut b).unwrap().contains("1 deyim"));
        let y = yaz("bulmaca.sql", "INSERT INTO `bulmaca` (`sira`, `soru`, `cevap`) VALUES\n(1,\t'Abartı',\t'MÜBALAĞA'),\n(2,\t'Aksak, topal',\t'LENG'),\n(3,\t'ABD\\'de bir kent',\t'ATLANTA, ŞİKAGO');\n");
        assert!(bulmaca_sql(&y, &mut b).unwrap().contains("3 soru kabul edildi; tek sözcüklü sorulardan 1"));
        let y = yaz("turkce_sozluk.sql", "INSERT INTO `turkce_sozluk` (`id`, `kelime`, `anlami`) VALUES\n(1,\t'göz',\t'Görme organı.'),\n(2,\t'aban',\t'yok'),\n(3,\t'abece',\t'<I>bakınız </I>alfabe.');\n");
        assert!(turkce_sozluk_sql(&y, &mut b).unwrap().contains("2 tanım kabul edildi, 1 'yok'"));
        let y = yaz("atasozleri_ham.csv", "title,pageid,wikitext\n\"Damlaya damlaya göl olur\",1,\"==Türkçe==\n:[1] Küçük birikimler [[zaman]]la büyür.\n====Kaynakça====\"\n");
        atasozleri_ham(&y, &mut b).unwrap();
        let y = yaz("atasozleri.txt", "Damlaya damlaya göl olur.\nAbanın kadri yağmurda bilinir.\n");
        atasozleri_txt(&y, &mut b).unwrap();
        let y = yaz("DATA.json", r#"{"data": {"a": ["Abanın kadri yağmurda bilinir", "Baba koruk (erik) yer, oğlunun dişi kamaşır"]}}"#);
        assert!(atasozleri_json(&y, &mut b).unwrap().starts_with("2 atasözü, 2"));
        let y = yaz("imla_kilavuzu.txt", "abacılık,-ğı\nAbana (ilçe)\na / e\ngöz\n");
        assert!(yazim_listesi(Kaynak::ImlaKilavuzu, &y, &mut b).unwrap().contains("3 sözcük kabul edildi (1 tanesi"));
        let y = yaz("erkek_isimler.txt", "Abay\nDeniz\nDevr˜m\n");
        isim_listesi(Kaynak::ErkekIsimler, Some(Cinsiyet::Erkek), &y, &mut b).unwrap();
        let y = yaz("kadin_isimler.txt", "Deniz\n");
        isim_listesi(Kaynak::KadinIsimler, Some(Cinsiyet::Kadin), &y, &mut b).unwrap();
        let y = yaz("yer_isimleri.txt", "ADANA\nKUMBAĞ \nKUMBAĞ\n100.YIL\nKIRKLAR (TAHTALI )\n");
        assert!(yer_isimleri(&y, &mut b).unwrap().starts_with("5 satır, 4 kabul"));

        let db = d.path().join("s.db");
        b.yaz(&db).unwrap();
        let sz = Sozluk::ac(&db).unwrap();
        let g = sz.ara("acube").unwrap().unwrap();
        assert_eq!((g.koken.as_deref(), g.telaffuz.as_deref()), (Some("Arapça uʿcūbe"), Some("acu:be")));
        let t = &g.turler[0];
        assert_eq!((t.tur, t.tanimlar.len()), (Tur::Ad, 2));
        assert_eq!(t.tanimlar[0].ornekler[0].yazar.as_deref(), Some("Peyami Safa"));
        assert_eq!(t.tanimlar[0].etiketler, ["mecaz"]);
        // Öncelik: csv → xml → … → turkce_sozluk; aynı tanım tek kayıtta birleşir.
        let goz = sz.ara("göz").unwrap().unwrap();
        let t = &goz.turler[0].tanimlar;
        assert_eq!(t[0].kaynaklar, ["word-data-csv", "sozluk-xml", "turkce-sozluk-sql"]);
        assert_eq!(t[0].etiketler, ["anatomi"]);
        assert_eq!(t[1].ornekler[0], Ornek { metin: "Köprünün gözleri kazılmıştır.".into(), yazar: Some("S. F. Abasıyanık".into()) });
        assert_eq!(goz.birlesikler, ["göz akı", "göz bebeği", "gözyaşı"]);
        assert!(goz.yazim.is_some());
        let deyimler: Vec<&str> = goz.deyimler.iter().map(|x| x.metin.as_str()).collect();
        assert_eq!(deyimler, ["göz atmak", "göz boyamak"]);
        assert_eq!(goz.deyimler[0].anlamlar[0].ornek.as_deref(), Some("Pencereye göz atıyorum."));
        let boya = &goz.deyimler[1];
        assert_eq!(boya.kaynaklar, ["sozluk-xml", "deyimler-sql"]);
        assert_eq!(boya.anlamlar.len(), 1);
        assert_eq!(boya.anlamlar[0].ornek.as_deref(), Some("Bu rapor göz boyamak için yazılmış."));
        assert_eq!(sz.ara("gelmek").unwrap().unwrap().turler[0].tur, Tur::Eylem);
        assert_eq!(sz.ara("abanmak").unwrap().unwrap().turler[0].tanimlar[0].metin, "Yaslanmak & dayanmak");
        assert_eq!(sz.ara("abece").unwrap().unwrap().turler[0].tur, Tur::Diger);
        assert!(sz.ara("aban").unwrap().is_none());
        // Atasözü: tipi Vikisözlük bildirir; anlamlar iki kaynaktan.
        let a = &sz.deyim_ara("damlaya", None, 5).unwrap()[0];
        assert_eq!(a.tip, SozTipi::Atasozu);
        assert_eq!(a.kaynaklar, ["word-data-csv", "vikisozluk", "atasozleri-txt"]);
        assert_eq!(a.anlamlar.len(), 2);
        assert!(a.anlamlar[0].metin.starts_with("\"azar azar"));
        assert_eq!(sz.deyim_ara("koruk", None, 5).unwrap()[0].metin, "Baba koruk (erik) yer, oğlunun dişi kamaşır.");
        assert_eq!(sz.deyim_ara("abanın kadri", None, 5).unwrap()[0].kaynaklar, ["atasozleri-txt", "atasozleri-json"]);
        // Bulmaca + tek sözcüklü sorudan eş anlam
        assert_eq!(sz.bulmaca_ara("aksak", 5).unwrap()[0].cevap, "leng");
        assert_eq!(sz.bulmaca_ara("sikago", 5).unwrap()[0].cevap, "atlanta, şikago");
        let es = sz.es_anlamlilar("abartı").unwrap();
        assert_eq!((es[0].kelime.as_str(), es[0].kaynaklar[0].as_str()), ("mübalağa", "bulmaca-sql"));
        // Yazım ve özel adlar
        assert_eq!(sz.yazim("abacılık").unwrap().unwrap().ek.as_deref(), Some("-ğı"));
        assert!(sz.yazim_var_mi("Abana").unwrap() && !sz.yazim_var_mi("a").unwrap());
        assert_eq!(sz.ozel_ad("deniz").unwrap()[0].cinsiyet, Some(Cinsiyet::Uniseks));
        assert_eq!(sz.ozel_ad("abay").unwrap()[0].cinsiyet, Some(Cinsiyet::Erkek));
        let yer = sz.ozel_ad("Kumbağ").unwrap();
        assert_eq!((yer.len(), yer[0].ad.as_str(), yer[0].tur), (1, "Kumbağ", OzelAdTuru::Yer));
        assert_eq!(sz.ozel_ad("kırklar").unwrap()[0].ad, "Kırklar");
        assert!(sz.ozel_ad("devrim").unwrap().is_empty());
    }
}
