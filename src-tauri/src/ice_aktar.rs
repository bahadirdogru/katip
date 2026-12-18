//! Başka biçimlerdeki metni düzenleyiciye almak: Word (.docx), PDF ve düz metin (.txt, .md).
//! Çıktı, düzenleyicinin anladığı sade HTML'dir (başlık, paragraf, kalın, italik, altı çizili,
//! üstü çizili, satır sonu). Görüntü, tablo düzeni, dipnot ve sayfa yapısı alınmaz.

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use serde::Serialize;

/// Bundan büyük dosyalar reddedilir.
const EN_BUYUK_DOSYA: u64 = 200 << 20;
/// Sıkıştırılmış Word dosyasının içindeki XML için üst sınır (zip bombasına karşı).
const EN_BUYUK_XML: u64 = 128 << 20;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IceAktarilan {
    pub html: String,
    /// Uzantısız dosya adı (belgenin adı olarak kullanılır)
    pub ad: String,
    /// Paragraf sayısı
    pub paragraf: usize,
    /// Kullanıcıya gösterilecek not (ör. PDF'te paragrafların tahminî olduğu)
    pub not: Option<String>,
}

pub fn ice_aktar(yol: &Path) -> Result<IceAktarilan, String> {
    let boyut = std::fs::metadata(yol)
        .map_err(|e| format!("dosya okunamadı: {e}"))?
        .len();
    if boyut > EN_BUYUK_DOSYA {
        return Err("Dosya çok büyük (200 MB'tan büyük).".into());
    }
    let uzanti = yol
        .extension()
        .and_then(|u| u.to_str())
        .unwrap_or("")
        .to_lowercase();
    let veri = std::fs::read(yol).map_err(|e| format!("dosya okunamadı: {e}"))?;
    let (html, not) = match uzanti.as_str() {
        "docx" => (docx_html(&veri)?, None),
        "pdf" => (
            pdf_html(&veri)?,
            Some("PDF'te paragraf ve satır bölmeleri tahminîdir; biçimlendirme alınmaz. Metni gözden geçirin.".to_owned()),
        ),
        "txt" | "md" | "markdown" | "text" => (duz_metin_html(&metin_coz(&veri)), None),
        "doc" => return Err("Eski Word biçimi (.doc) desteklenmiyor; dosyayı Word'de .docx olarak kaydedip yeniden deneyin.".into()),
        _ => return Err("Bu dosya türü desteklenmiyor; Word (.docx), PDF ya da düz metin (.txt) seçin.".into()),
    };
    let paragraf = html.matches("</p>").count() + html.matches("</h").count();
    if paragraf == 0 {
        return Err(if uzanti == "pdf" {
            "Bu PDF'te okunabilir metin yok; taranmış bir görüntü olabilir (Katip görüntüden metin okuyamaz).".into()
        } else {
            "Dosyada metin bulunamadı.".into()
        });
    }
    let ad = yol
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("İçe aktarılan belge")
        .to_owned();
    Ok(IceAktarilan {
        html,
        ad,
        paragraf,
        not,
    })
}

fn kacis(s: &str) -> String {
    let mut c = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => c.push_str("&amp;"),
            '<' => c.push_str("&lt;"),
            '>' => c.push_str("&gt;"),
            '"' => c.push_str("&quot;"),
            _ => c.push(ch),
        }
    }
    c
}

/// UTF-8 değilse Windows-1254 (Türkçe) varsayılır; baştaki BOM atılır.
fn metin_coz(veri: &[u8]) -> String {
    let veri = veri.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(veri);
    match std::str::from_utf8(veri) {
        Ok(s) => s.to_owned(),
        Err(_) => veri.iter().map(|&b| cp1254(b)).collect(),
    }
}

fn cp1254(b: u8) -> char {
    match b {
        0xD0 => 'Ğ',
        0xDD => 'İ',
        0xDE => 'Ş',
        0xF0 => 'ğ',
        0xFD => 'ı',
        0xFE => 'ş',
        0x80 => '€',
        0x91 | 0x92 => '\'',
        0x93 | 0x94 => '"',
        0x96 => '–',
        0x97 => '—',
        0x85 => '…',
        _ => char::from(b), // Latin-1 ile aynı bölge (ç, ö, ü, Ç, Ö, Ü dâhil)
    }
}

// ---------------------------------------------------------------------------
// Düz metin ve PDF
// ---------------------------------------------------------------------------

fn paragraflari_html(paragraflar: impl IntoIterator<Item = String>) -> String {
    let mut html = String::new();
    for p in paragraflar {
        let p = p.split_whitespace().collect::<Vec<_>>().join(" ");
        if !p.is_empty() {
            html.push_str("<p>");
            html.push_str(&kacis(&p));
            html.push_str("</p>");
        }
    }
    html
}

/// Boş satırla ayrılmış bloklar paragraftır; hiç boş satır yoksa her satır bir paragraftır.
fn duz_metin_html(metin: &str) -> String {
    let metin = metin.replace("\r\n", "\n").replace('\r', "\n");
    let bos_satir_var = metin.contains("\n\n");
    if bos_satir_var {
        paragraflari_html(metin.split("\n\n").map(|b| b.replace('\n', " ")))
    } else {
        paragraflari_html(metin.lines().map(str::to_owned))
    }
}

fn pdf_html(veri: &[u8]) -> Result<String, String> {
    // Bozuk PDF'lerde çözümleyici panikleyebilir; uygulamayı düşürmesin.
    let sonuc = std::panic::catch_unwind(|| pdf_extract::extract_text_from_mem_by_pages(veri));
    let sayfalar = match sonuc {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => {
            let e = e.to_string();
            return Err(
                if e.to_lowercase().contains("encrypt") || e.contains("password") {
                    "PDF parolalı; önce parolasını kaldırıp yeniden deneyin.".into()
                } else {
                    format!("PDF okunamadı: {e}")
                },
            );
        }
        Err(_) => {
            return Err("PDF okunamadı (dosya bozuk ya da desteklenmeyen bir yapıda).".into())
        }
    };
    let satirlar: Vec<String> = sayfalar
        .iter()
        .flat_map(|s| {
            s.lines()
                .map(str::to_owned)
                .chain(std::iter::once(String::new()))
        })
        .collect();
    Ok(paragraflari_html(pdf_paragraflari(&satirlar)))
}

fn cumle_sonu(s: &str) -> bool {
    s.trim_end()
        .ends_with(['.', '!', '?', '…', ':', '"', '”', '»', ')'])
}

/// PDF satırlarını paragraflara toplar: boş satır paragraf biter; nokta ile biten ve
/// sayfa genişliğinden belirgin kısa satır paragrafı bitirir; tire ile başlayan satır
/// (konuşma) yeni paragraf açar; satır sonunda bölünmüş kelimeler birleştirilir;
/// yalnızca sayı olan satırlar (sayfa numarası) atılır.
fn pdf_paragraflari(satirlar: &[String]) -> Vec<String> {
    let mut uzunluklar: Vec<usize> = satirlar
        .iter()
        .map(|s| s.trim().chars().count())
        .filter(|&n| n > 20)
        .collect();
    uzunluklar.sort_unstable();
    // Tipik dolu satır uzunluğu: uzun satırların üst çeyreği.
    let tam = uzunluklar
        .get(uzunluklar.len() * 3 / 4)
        .copied()
        .unwrap_or(60);
    let mut paragraflar = Vec::new();
    let mut p = String::new();
    let bitir = |p: &mut String, paragraflar: &mut Vec<String>| {
        if !p.trim().is_empty() {
            paragraflar.push(std::mem::take(p));
        }
        p.clear();
    };
    for satir in satirlar {
        let s = satir.trim();
        if s.is_empty() {
            bitir(&mut p, &mut paragraflar);
            continue;
        }
        if s.chars().all(|c| c.is_ascii_digit()) && s.len() <= 4 {
            continue; // sayfa numarası
        }
        if s.starts_with(['—', '–']) || s.starts_with("- ") {
            bitir(&mut p, &mut paragraflar);
        }
        if p.is_empty() {
            p.push_str(s);
        } else if p.ends_with('-')
            && p.chars().rev().nth(1).is_some_and(char::is_alphabetic)
            && s.chars().next().is_some_and(char::is_lowercase)
        {
            p.pop(); // satır sonunda bölünmüş kelime
            p.push_str(s);
        } else {
            p.push(' ');
            p.push_str(s);
        }
        if cumle_sonu(s) && s.chars().count() * 10 < tam * 8 {
            bitir(&mut p, &mut paragraflar);
        }
    }
    bitir(&mut p, &mut paragraflar);
    paragraflar
}

// ---------------------------------------------------------------------------
// Word (.docx)
// ---------------------------------------------------------------------------

fn zip_oku(arsiv: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>, ad: &str) -> Option<Vec<u8>> {
    let dosya = arsiv.by_name(ad).ok()?;
    let mut veri = Vec::new();
    dosya.take(EN_BUYUK_XML).read_to_end(&mut veri).ok()?;
    Some(veri)
}

fn ozellik(e: &BytesStart, ad: &str) -> Option<String> {
    e.try_get_attribute(ad)
        .ok()
        .flatten()
        .map(|a| a.value.into_owned())
}

/// `w:b`, `w:i` gibi aç/kapa özellikleri: `w:val` yoksa ya da "0/false/none" değilse açıktır.
fn acik_mi(e: &BytesStart) -> bool {
    !matches!(
        ozellik(e, "w:val").as_deref(),
        Some("0" | "false" | "off" | "none")
    )
}

/// styles.xml: biçem kimliği → başlık düzeyi (1 ya da 2).
fn baslik_bicemleri(xml: &[u8]) -> HashMap<String, u8> {
    let mut bicemler = HashMap::new();
    let mut okuyucu = Reader::from_reader(xml);
    let mut tampon = Vec::new();
    let mut kimlik: Option<String> = None;
    loop {
        match okuyucu.read_event_into(&mut tampon) {
            Ok(Event::Start(e)) if e.name().as_ref() == "w:style" => {
                kimlik = ozellik(&e, "w:styleId");
            }
            Ok(Event::Empty(e)) if e.name().as_ref() == "w:name" => {
                if let (Some(k), Some(ad)) = (kimlik.as_ref(), ozellik(&e, "w:val")) {
                    let ad = ad.to_lowercase();
                    let duzey = match ad.as_str() {
                        "title" | "heading 1" => Some(1),
                        "subtitle" => Some(2),
                        _ if ad.starts_with("heading ") => Some(2),
                        _ => None,
                    };
                    if let Some(d) = duzey {
                        bicemler.insert(k.clone(), d);
                    }
                }
            }
            Ok(Event::End(e)) if e.name().as_ref() == "w:style" => kimlik = None,
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        tampon.clear();
    }
    bicemler
}

#[derive(Default, Clone, Copy, PartialEq)]
struct Bicim {
    kalin: bool,
    italik: bool,
    alti: bool,
    ustu: bool,
}

impl Bicim {
    fn ac(&self, html: &mut String) {
        if self.kalin {
            html.push_str("<strong>");
        }
        if self.italik {
            html.push_str("<em>");
        }
        if self.alti {
            html.push_str("<u>");
        }
        if self.ustu {
            html.push_str("<s>");
        }
    }
    fn kapat(&self, html: &mut String) {
        if self.ustu {
            html.push_str("</s>");
        }
        if self.alti {
            html.push_str("</u>");
        }
        if self.italik {
            html.push_str("</em>");
        }
        if self.kalin {
            html.push_str("</strong>");
        }
    }
}

#[derive(Default)]
struct Paragraf {
    bicem: Option<String>,
    duzey: Option<u8>,
    ortali: bool,
    /// (biçim, metin) parçaları; `None` metin satır sonudur.
    parcalar: Vec<(Bicim, Option<String>)>,
}

impl Paragraf {
    fn yaz(self, bicemler: &HashMap<String, u8>, html: &mut String) {
        let bos = self
            .parcalar
            .iter()
            .all(|(_, m)| m.as_deref().is_some_and(|m| m.trim().is_empty()) || m.is_none());
        if bos {
            return;
        }
        let duzey = self
            .duzey
            .or_else(|| self.bicem.as_ref().and_then(|b| bicemler.get(b).copied()));
        let etiket = match duzey {
            Some(1) => "h1",
            Some(_) => "h2",
            None => "p",
        };
        html.push('<');
        html.push_str(etiket);
        if self.ortali {
            html.push_str(" style=\"text-align: center\"");
        }
        html.push('>');
        // Aynı biçimdeki ardışık parçalar tek etikette birleşir; başlıkta biçim yazılmaz.
        let mut onceki = Bicim::default();
        for (b, m) in &self.parcalar {
            let b = if etiket == "p" { *b } else { Bicim::default() };
            if b != onceki {
                onceki.kapat(html);
                b.ac(html);
                onceki = b;
            }
            match m {
                Some(m) => html.push_str(&kacis(m)),
                None => html.push_str("<br>"),
            }
        }
        onceki.kapat(html);
        html.push_str("</");
        html.push_str(etiket);
        html.push('>');
    }
}

fn docx_html(veri: &[u8]) -> Result<String, String> {
    let mut arsiv = zip::ZipArchive::new(std::io::Cursor::new(veri))
        .map_err(|_| "Word dosyası açılamadı (bozuk ya da .docx değil).".to_owned())?;
    let belge = zip_oku(&mut arsiv, "word/document.xml")
        .ok_or("Word dosyasında belge bölümü bulunamadı.")?;
    let bicemler = zip_oku(&mut arsiv, "word/styles.xml")
        .map(|x| baslik_bicemleri(&x))
        .unwrap_or_default();

    let mut okuyucu = Reader::from_reader(belge.as_slice());
    let mut tampon = Vec::new();
    let mut html = String::new();
    let mut p: Option<Paragraf> = None;
    let mut bicim = Bicim::default();
    let mut rpr = false; // w:rPr içinde
    let mut metinde = false; // w:t içinde
    let mut silinmis = 0usize; // w:del içinde (izlenen silme)
    loop {
        let olay = okuyucu
            .read_event_into(&mut tampon)
            .map_err(|e| format!("Word belgesi okunamadı: {e}"))?;
        match olay {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let bos = matches!(olay, Event::Empty(_));
                match e.name().as_ref() {
                    "w:p" if !bos => p = Some(Paragraf::default()),
                    "w:pStyle" => {
                        if let Some(p) = p.as_mut() {
                            p.bicem = ozellik(e, "w:val");
                        }
                    }
                    "w:outlineLvl" => {
                        if let (Some(p), Some(d)) = (
                            p.as_mut(),
                            ozellik(e, "w:val").and_then(|v| v.parse::<u8>().ok()),
                        ) {
                            if d < 9 {
                                p.duzey = Some(if d == 0 { 1 } else { 2 });
                            }
                        }
                    }
                    "w:jc" => {
                        if let Some(p) = p.as_mut() {
                            p.ortali = ozellik(e, "w:val").as_deref() == Some("center");
                        }
                    }
                    "w:r" if !bos => bicim = Bicim::default(),
                    "w:rPr" if !bos => rpr = true,
                    "w:b" if rpr => bicim.kalin = acik_mi(e),
                    "w:i" if rpr => bicim.italik = acik_mi(e),
                    "w:u" if rpr => bicim.alti = acik_mi(e),
                    "w:strike" | "w:dstrike" if rpr => bicim.ustu = acik_mi(e),
                    "w:t" if !bos => metinde = true,
                    "w:tab" if !rpr => {
                        if let Some(p) = p.as_mut() {
                            p.parcalar.push((bicim, Some(" ".into())));
                        }
                    }
                    "w:br" | "w:cr" => {
                        if let Some(p) = p.as_mut() {
                            p.parcalar.push((bicim, None));
                        }
                    }
                    "w:del" if !bos => silinmis += 1,
                    _ => {}
                }
            }
            Event::End(ref e) => match e.name().as_ref() {
                "w:p" => {
                    if let Some(bitti) = p.take() {
                        bitti.yaz(&bicemler, &mut html);
                    }
                }
                "w:rPr" => rpr = false,
                "w:t" => metinde = false,
                "w:del" => silinmis = silinmis.saturating_sub(1),
                _ => {}
            },
            Event::Text(ref t) if metinde && silinmis == 0 => {
                if let Some(p) = p.as_mut() {
                    p.parcalar.push((bicim, Some(t.as_ref().to_owned())));
                }
            }
            Event::GeneralRef(ref r) if metinde && silinmis == 0 => {
                let ch = if r.is_char_ref() {
                    r.resolve_char_ref().ok().flatten()
                } else {
                    match r.as_ref() {
                        "amp" => Some('&'),
                        "lt" => Some('<'),
                        "gt" => Some('>'),
                        "quot" => Some('"'),
                        "apos" => Some('\''),
                        _ => None,
                    }
                };
                if let (Some(p), Some(ch)) = (p.as_mut(), ch) {
                    p.parcalar.push((bicim, Some(ch.to_string())));
                }
            }
            Event::Eof => break,
            _ => {}
        }
        tampon.clear();
    }
    Ok(html)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn docx_yap(govde: &str, bicemler: &str) -> Vec<u8> {
        let mut tampon = std::io::Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut tampon);
            let s = zip::write::SimpleFileOptions::default();
            z.start_file("word/document.xml", s).unwrap();
            write!(
                z,
                r#"<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="x"><w:body>{govde}</w:body></w:document>"#
            )
            .unwrap();
            z.start_file("word/styles.xml", s).unwrap();
            write!(z, r#"<w:styles xmlns:w="x">{bicemler}</w:styles>"#).unwrap();
            z.finish().unwrap();
        }
        tampon.into_inner()
    }

    #[test]
    fn word_baslik_bicim_ve_ozel_karakterler() {
        let bicemler = r#"<w:style w:type="paragraph" w:styleId="Balk1"><w:name w:val="heading 1"/></w:style>"#;
        let govde = concat!(
            r#"<w:p><w:pPr><w:pStyle w:val="Balk1"/></w:pPr><w:r><w:rPr><w:b/></w:rPr><w:t>Pembe İncili Kaftan</w:t></w:r></w:p>"#,
            r#"<w:p><w:pPr><w:jc w:val="center"/></w:pPr><w:r><w:t xml:space="preserve">Büyük </w:t></w:r>"#,
            r#"<w:r><w:rPr><w:i/></w:rPr><w:t>kubbeli</w:t></w:r><w:r><w:rPr><w:b w:val="0"/></w:rPr><w:t xml:space="preserve"> serin &amp; &lt;Dîvan&gt;</w:t></w:r>"#,
            r#"<w:del><w:r><w:delText>silinen</w:delText></w:r></w:del><w:r><w:br/><w:t>son</w:t></w:r></w:p>"#,
            r#"<w:p><w:r><w:t>  </w:t></w:r></w:p>"#,
            r#"<w:p><w:pPr><w:outlineLvl w:val="1"/></w:pPr><w:r><w:t>Bölüm</w:t></w:r></w:p>"#,
        );
        let html = docx_html(&docx_yap(govde, bicemler)).unwrap();
        assert_eq!(
            html,
            concat!(
                "<h1>Pembe İncili Kaftan</h1>",
                r#"<p style="text-align: center">Büyük <em>kubbeli</em> serin &amp; &lt;Dîvan&gt;<br>son</p>"#,
                "<h2>Bölüm</h2>"
            )
        );
    }

    #[test]
    fn bozuk_word_hata_verir() {
        assert!(docx_html(b"bu bir zip degil").is_err());
    }

    #[test]
    fn duz_metin() {
        assert_eq!(
            duz_metin_html("Bir.\r\nİki <b>\n\nÜç"),
            "<p>Bir. İki &lt;b&gt;</p><p>Üç</p>"
        );
        assert_eq!(duz_metin_html("Bir\nİki"), "<p>Bir</p><p>İki</p>");
        assert_eq!(metin_coz(b"\xFD\xF0\xFE\xDD\xE7"), "ığşİç");
        assert_eq!(metin_coz("\u{feff}ğ".as_bytes()), "ğ");
    }

    #[test]
    fn pdf_satirlari_paragraflara_toplanir() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let satirlar = s(&[
            "Büyük kubbeli serin Dîvan, bugün daha sakin, daha gölgeliydi. Pen-",
            "cerelerden süzülen mavi, mor, sincâbî bahar ışıkları, çinilerinin yeşil",
            "derinliklerinde birikiyor, koyulaşıyordu.",
            "— Cesur bir adam lazım; paşalar... dedi. Biz onun sırmalara, altınlara,",
            "elmaslara garkederek gönderdiği elçisine, padişahımızın elini öptürmedik.",
            "— Şüphesiz.",
            "12",
            "",
            "Sadrazam bu adamı tanımıyordu. Sordu:",
        ]);
        let p = pdf_paragraflari(&satirlar);
        assert_eq!(p.len(), 4, "{p:#?}");
        assert!(
            p[0].contains("gölgeliydi. Pencerelerden süzülen"),
            "{}",
            p[0]
        );
        assert!(p[0].ends_with("koyulaşıyordu."));
        assert!(p[1].starts_with("— Cesur") && p[1].ends_with("öptürmedik."));
        assert_eq!(p[2], "— Şüphesiz.");
        assert_eq!(p[3], "Sadrazam bu adamı tanımıyordu. Sordu:");
    }

    /// `KATIP_ICE_AKTAR` dizinindeki .docx/.pdf/.txt dosyalarını aktarıp yanına `.html` yazar.
    #[test]
    fn gercek_dosyalar() {
        let Ok(dizin) = std::env::var("KATIP_ICE_AKTAR") else {
            return;
        };
        for g in std::fs::read_dir(dizin).unwrap() {
            let yol = g.unwrap().path();
            if !matches!(
                yol.extension().and_then(|u| u.to_str()),
                Some("docx" | "pdf" | "txt")
            ) {
                continue;
            }
            let s = ice_aktar(&yol).unwrap();
            eprintln!(
                "{}: {} paragraf, not: {:?}",
                yol.display(),
                s.paragraf,
                s.not
            );
            std::fs::write(
                yol.with_extension(format!(
                    "{}.html",
                    yol.extension().unwrap().to_str().unwrap()
                )),
                s.html,
            )
            .unwrap();
        }
    }

    #[test]
    fn desteklenmeyen_tur() {
        let tmp = tempfile::tempdir().unwrap();
        let yol = tmp.path().join("a.doc");
        std::fs::write(&yol, b"x").unwrap();
        assert!(ice_aktar(&yol).unwrap_err().contains(".docx"));
        let yol = tmp.path().join("bos.txt");
        std::fs::write(&yol, b"  \n ").unwrap();
        assert!(ice_aktar(&yol).is_err());
        let yol = tmp.path().join("Deneme.txt");
        std::fs::write(&yol, "Merhaba dünya.").unwrap();
        let s = ice_aktar(&yol).unwrap();
        assert_eq!((s.ad.as_str(), s.paragraf), ("Deneme", 1));
    }
}
