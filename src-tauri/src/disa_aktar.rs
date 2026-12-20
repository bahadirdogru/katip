//! Düzenleyicideki metni başka biçimlere vermek: Word (.docx) ve düz metin (.txt).
//! Ön yüz, belgeyi sade bir blok listesine çevirip gönderir (başlık, paragraf, ortalama,
//! kalın, italik, altı çizili, üstü çizili, satır sonu). İsteğe bağlı heceleme, baskıda
//! satır sonunda kelimenin bölünebileceği yerlere yumuşak tire koyar.

use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

use serde::Deserialize;

use crate::dil;

/// Yumuşak tire (U+00AD): yalnızca satır sonunda bölünürse görünür.
pub const YUMUSAK_TIRE: char = '\u{AD}';
/// Bundan kısa kelimeler hecelenmez.
const EN_KISA_HECELENEN: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BlokTuru {
    H1,
    H2,
    P,
}

/// Aynı biçimdeki metin parçası. Satır sonu, metin içinde `\n` ile gösterilir.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Parca {
    pub metin: String,
    pub kalin: bool,
    pub italik: bool,
    pub alti_cizili: bool,
    pub ustu_cizili: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Blok {
    pub tur: BlokTuru,
    #[serde(default)]
    pub ortali: bool,
    #[serde(default)]
    pub parcalar: Vec<Parca>,
}

/// Blokları `yol`un uzantısına göre (.docx ya da .txt) dosyaya yazar.
pub fn disa_aktar(yol: &Path, bloklar: &[Blok], hecele: bool) -> Result<(), String> {
    let uzanti = yol
        .extension()
        .and_then(|u| u.to_str())
        .unwrap_or("")
        .to_lowercase();
    let veri =
        match uzanti.as_str() {
            "docx" => docx_yaz(bloklar, hecele)?,
            "txt" | "text" => duz_metin(bloklar, hecele).into_bytes(),
            _ => return Err(
                "Bu dosya türüne dışa aktarılamıyor; Word (.docx) ya da düz metin (.txt) seçin."
                    .into(),
            ),
        };
    std::fs::write(yol, veri).map_err(|e| {
        format!("Dosya yazılamadı (başka bir programda açıksa kapatıp yeniden deneyin): {e}")
    })
}

// ---------------------------------------------------------------------------
// Heceleme
// ---------------------------------------------------------------------------

/// Kelimelerin hece sınırları (karakter sayısı olarak); aynı kelime bir kez hecelenir.
#[derive(Default)]
pub struct Heceleyici {
    onbellek: HashMap<String, Vec<usize>>,
}

fn kelime_harfi(c: char) -> bool {
    c.is_alphanumeric() || ('\u{0300}'..='\u{036F}').contains(&c) // birleşen işaretler (â, î)
}

impl Heceleyici {
    /// Metindeki 6+ harfli kelimelerin hece sınırlarına yumuşak tire koyar. Kesme işareti
    /// kelimeyi böler (Ali'nin → "Ali" ve "nin" ayrı ayrı); rakam içeren kelimeler, tümü
    /// büyük harfli kısaltmalar, web ve e-posta adresleri hecelenmez. İlk ya da son hece
    /// tek harfse o sınır atlanır (satır başında/sonunda tek harf kalmasın).
    pub fn isaretle(&mut self, metin: &str) -> String {
        let mut sonuc = String::with_capacity(metin.len() + metin.len() / 8);
        // Boşlukla ayrılmış öbekler: adres benzeri öbeklere dokunulmaz.
        let mut kalan = metin;
        while !kalan.is_empty() {
            let bosluk_sonu = kalan
                .find(|c: char| !c.is_whitespace())
                .unwrap_or(kalan.len());
            sonuc.push_str(&kalan[..bosluk_sonu]);
            kalan = &kalan[bosluk_sonu..];
            let obek_sonu = kalan.find(char::is_whitespace).unwrap_or(kalan.len());
            let obek = &kalan[..obek_sonu];
            kalan = &kalan[obek_sonu..];
            if obek.contains("://") || obek.contains('@') || obek.starts_with("www.") {
                sonuc.push_str(obek);
            } else {
                self.obek_isaretle(obek, &mut sonuc);
            }
        }
        sonuc
    }

    fn obek_isaretle(&mut self, obek: &str, sonuc: &mut String) {
        let mut bas: Option<usize> = None;
        for (i, c) in obek
            .char_indices()
            .chain(std::iter::once((obek.len(), ' ')))
        {
            if kelime_harfi(c) {
                bas.get_or_insert(i);
                continue;
            }
            if let Some(b) = bas.take() {
                self.kelime_isaretle(&obek[b..i], sonuc);
            }
            if i < obek.len() {
                sonuc.push(c);
            }
        }
    }

    fn kelime_isaretle(&mut self, kelime: &str, sonuc: &mut String) {
        let sinirlar = self.sinirlar(kelime);
        if sinirlar.is_empty() {
            sonuc.push_str(kelime);
            return;
        }
        let mut sinir = sinirlar.iter().peekable();
        for (n, c) in kelime.chars().enumerate() {
            if sinir.peek() == Some(&&n) {
                sonuc.push(YUMUSAK_TIRE);
                sinir.next();
            }
            sonuc.push(c);
        }
    }

    fn sinirlar(&mut self, kelime: &str) -> Vec<usize> {
        if let Some(s) = self.onbellek.get(kelime) {
            return s.clone();
        }
        let s = hece_sinirlari(kelime);
        self.onbellek.insert(kelime.to_owned(), s.clone());
        s
    }
}

/// Kelimenin içindeki hece sınırları (karakter sırası olarak, artan).
fn hece_sinirlari(kelime: &str) -> Vec<usize> {
    let uzunluk = kelime.chars().count();
    if uzunluk < EN_KISA_HECELENEN
        || !kelime.chars().all(kelime_harfi)
        || kelime.chars().any(|c| c.is_numeric())
        || !kelime.chars().any(char::is_lowercase)
    {
        return Vec::new();
    }
    let kucuk = dil::kucuk(kelime);
    if kucuk.chars().count() != uzunluk {
        return Vec::new();
    }
    let heceler = dil::hecele(&kucuk);
    // Heceleyici harfleri değiştirdiyse ya da atladıysa sınırlara güvenilmez.
    if heceler.len() < 2 || heceler.concat() != kucuk {
        return Vec::new();
    }
    let son = heceler.len() - 1;
    let mut sinirlar = Vec::with_capacity(son);
    let mut konum = 0;
    for (i, hece) in heceler[..son].iter().enumerate() {
        konum += hece.chars().count();
        let tek_harfli =
            (i == 0 && konum == 1) || (i + 1 == son && heceler[son].chars().count() == 1);
        if !tek_harfli {
            sinirlar.push(konum);
        }
    }
    sinirlar
}

// ---------------------------------------------------------------------------
// Düz metin
// ---------------------------------------------------------------------------

/// Paragraflar boş satırla ayrılır; satır sonu yeni satırdır. Boş paragraflar atlanır.
pub fn duz_metin(bloklar: &[Blok], hecele: bool) -> String {
    let mut heceleyici = Heceleyici::default();
    let mut metin = String::new();
    for blok in bloklar {
        let mut p: String = blok.parcalar.iter().map(|p| p.metin.as_str()).collect();
        if p.trim().is_empty() {
            continue;
        }
        if hecele {
            p = heceleyici.isaretle(&p);
        }
        if !metin.is_empty() {
            metin.push_str("\n\n");
        }
        metin.push_str(p.trim_end());
    }
    if !metin.is_empty() {
        metin.push('\n');
    }
    metin
}

// ---------------------------------------------------------------------------
// Word (.docx)
// ---------------------------------------------------------------------------

const W_AD_ALANI: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

const ICERIK_TURLERI: &str = concat!(
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#,
    r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#,
    r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#,
    r#"<Default Extension="xml" ContentType="application/xml"/>"#,
    r#"<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>"#,
    r#"<Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>"#,
    r#"</Types>"#
);

const PAKET_ILISKILERI: &str = concat!(
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#,
    r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>"#,
    r#"</Relationships>"#
);

const BELGE_ILISKILERI: &str = concat!(
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#,
    r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>"#,
    r#"</Relationships>"#
);

/// Biçem kimlikleri İngilizce kalır (Word her dilde "heading 1" adını kendi diline çevirir).
const BICEMLER: &str = concat!(
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#,
    r#"<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">"#,
    r#"<w:docDefaults><w:rPrDefault><w:rPr>"#,
    r#"<w:rFonts w:ascii="Times New Roman" w:hAnsi="Times New Roman" w:eastAsia="Times New Roman" w:cs="Times New Roman"/>"#,
    r#"<w:sz w:val="24"/><w:szCs w:val="24"/><w:lang w:val="tr-TR" w:eastAsia="tr-TR" w:bidi="ar-SA"/>"#,
    r#"</w:rPr></w:rPrDefault>"#,
    r#"<w:pPrDefault><w:pPr><w:spacing w:after="160" w:line="276" w:lineRule="auto"/></w:pPr></w:pPrDefault>"#,
    r#"</w:docDefaults>"#,
    r#"<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style>"#,
    r#"<w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/><w:basedOn w:val="Normal"/>"#,
    r#"<w:next w:val="Normal"/><w:uiPriority w:val="10"/><w:qFormat/>"#,
    r#"<w:pPr><w:spacing w:after="240"/><w:jc w:val="center"/></w:pPr><w:rPr><w:b/><w:sz w:val="48"/><w:szCs w:val="48"/></w:rPr></w:style>"#,
    r#"<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/>"#,
    r#"<w:next w:val="Normal"/><w:uiPriority w:val="9"/><w:qFormat/>"#,
    r#"<w:pPr><w:keepNext/><w:spacing w:before="360" w:after="120"/><w:outlineLvl w:val="0"/></w:pPr>"#,
    r#"<w:rPr><w:b/><w:sz w:val="36"/><w:szCs w:val="36"/></w:rPr></w:style>"#,
    r#"<w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:basedOn w:val="Normal"/>"#,
    r#"<w:next w:val="Normal"/><w:uiPriority w:val="9"/><w:unhideWhenUsed/><w:qFormat/>"#,
    r#"<w:pPr><w:keepNext/><w:spacing w:before="240" w:after="80"/><w:outlineLvl w:val="1"/></w:pPr>"#,
    r#"<w:rPr><w:b/><w:sz w:val="30"/><w:szCs w:val="30"/></w:rPr></w:style>"#,
    r#"</w:styles>"#
);

/// A4 sayfa, 2,5 cm kenar boşlukları.
const BOLUM_OZELLIKLERI: &str = concat!(
    r#"<w:sectPr><w:pgSz w:w="11906" w:h="16838"/>"#,
    r#"<w:pgMar w:top="1417" w:right="1417" w:bottom="1417" w:left="1417" w:header="708" w:footer="708" w:gutter="0"/>"#,
    r#"</w:sectPr>"#
);

/// XML metninde geçersiz denetim karakterlerini atar, özel karakterleri kaçırır.
fn xml_metin(s: &str, cikti: &mut String) {
    for c in s.chars() {
        match c {
            '&' => cikti.push_str("&amp;"),
            '<' => cikti.push_str("&lt;"),
            '>' => cikti.push_str("&gt;"),
            '"' => cikti.push_str("&quot;"),
            '\'' => cikti.push_str("&apos;"),
            '\t' | '\n' | '\r' => cikti.push(' '),
            c if (c as u32) < 0x20 || c == '\u{FFFE}' || c == '\u{FFFF}' => {}
            c => cikti.push(c),
        }
    }
}

/// Bir parçayı `w:r` olarak yazar: satır sonu `w:br`, sekme `w:tab`, yumuşak tire `w:softHyphen`.
fn calisma_yaz(parca: &Parca, metin: &str, xml: &mut String) {
    if metin.is_empty() {
        return;
    }
    xml.push_str("<w:r>");
    // Şemadaki sıra: b, i, strike, u.
    if parca.kalin || parca.italik || parca.alti_cizili || parca.ustu_cizili {
        xml.push_str("<w:rPr>");
        if parca.kalin {
            xml.push_str("<w:b/><w:bCs/>");
        }
        if parca.italik {
            xml.push_str("<w:i/><w:iCs/>");
        }
        if parca.ustu_cizili {
            xml.push_str("<w:strike/>");
        }
        if parca.alti_cizili {
            xml.push_str(r#"<w:u w:val="single"/>"#);
        }
        xml.push_str("</w:rPr>");
    }
    let mut parca_metni = String::new();
    let bosalt = |parca_metni: &mut String, xml: &mut String| {
        if !parca_metni.is_empty() {
            xml.push_str(r#"<w:t xml:space="preserve">"#);
            xml_metin(parca_metni, xml);
            xml.push_str("</w:t>");
            parca_metni.clear();
        }
    };
    let mut onceki_cr = false;
    for c in metin.chars() {
        let cr = c == '\r';
        match c {
            '\n' if onceki_cr => {}
            '\n' | '\r' => {
                bosalt(&mut parca_metni, xml);
                xml.push_str("<w:br/>");
            }
            '\t' => {
                bosalt(&mut parca_metni, xml);
                xml.push_str("<w:tab/>");
            }
            YUMUSAK_TIRE => {
                bosalt(&mut parca_metni, xml);
                xml.push_str("<w:softHyphen/>");
            }
            c => parca_metni.push(c),
        }
        onceki_cr = cr;
    }
    bosalt(&mut parca_metni, xml);
    xml.push_str("</w:r>");
}

/// `word/document.xml` içeriği.
pub fn belge_xml(bloklar: &[Blok], hecele: bool) -> String {
    let mut heceleyici = Heceleyici::default();
    let mut xml = String::with_capacity(1024 + bloklar.len() * 128);
    xml.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
    xml.push_str(r#"<w:document xmlns:w=""#);
    xml.push_str(W_AD_ALANI);
    xml.push_str(r#""><w:body>"#);
    for blok in bloklar {
        xml.push_str("<w:p>");
        let bicem = match blok.tur {
            BlokTuru::H1 => Some("Heading1"),
            BlokTuru::H2 => Some("Heading2"),
            BlokTuru::P => None,
        };
        if bicem.is_some() || blok.ortali {
            xml.push_str("<w:pPr>");
            if let Some(b) = bicem {
                xml.push_str(r#"<w:pStyle w:val=""#);
                xml.push_str(b);
                xml.push_str(r#""/>"#);
            }
            if blok.ortali {
                xml.push_str(r#"<w:jc w:val="center"/>"#);
            }
            xml.push_str("</w:pPr>");
        }
        if hecele {
            // Kelime parça sınırını aşabilir (ör. yarısı kalın): bütün paragraf hecelenip
            // işaretli metin parçalara geri dağıtılır.
            let duz: String = blok.parcalar.iter().map(|p| p.metin.as_str()).collect();
            let isaretli = heceleyici.isaretle(&duz);
            let mut kaynak = isaretli.chars().peekable();
            for parca in &blok.parcalar {
                let mut metin = String::with_capacity(parca.metin.len() + 8);
                for c in parca.metin.chars() {
                    while kaynak.peek() == Some(&YUMUSAK_TIRE) && c != YUMUSAK_TIRE {
                        metin.push(YUMUSAK_TIRE);
                        kaynak.next();
                    }
                    kaynak.next();
                    metin.push(c);
                }
                calisma_yaz(parca, &metin, &mut xml);
            }
        } else {
            for parca in &blok.parcalar {
                calisma_yaz(parca, &parca.metin, &mut xml);
            }
        }
        xml.push_str("</w:p>");
    }
    if bloklar.is_empty() {
        xml.push_str("<w:p/>");
    }
    xml.push_str(BOLUM_OZELLIKLERI);
    xml.push_str("</w:body></w:document>");
    xml
}

pub fn docx_yaz(bloklar: &[Blok], hecele: bool) -> Result<Vec<u8>, String> {
    let belge = belge_xml(bloklar, hecele);
    let mut tampon = std::io::Cursor::new(Vec::with_capacity(belge.len() / 3 + 4096));
    let hata = |e: &dyn std::fmt::Display| format!("Word dosyası oluşturulamadı: {e}");
    {
        let mut z = zip::ZipWriter::new(&mut tampon);
        let s = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (ad, icerik) in [
            ("[Content_Types].xml", ICERIK_TURLERI),
            ("_rels/.rels", PAKET_ILISKILERI),
            ("word/_rels/document.xml.rels", BELGE_ILISKILERI),
            ("word/styles.xml", BICEMLER),
            ("word/document.xml", belge.as_str()),
        ] {
            z.start_file(ad, s).map_err(|e| hata(&e))?;
            z.write_all(icerik.as_bytes()).map_err(|e| hata(&e))?;
        }
        z.finish().map_err(|e| hata(&e))?;
    }
    Ok(tampon.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parca(metin: &str) -> Parca {
        Parca {
            metin: metin.into(),
            ..Parca::default()
        }
    }

    fn blok(tur: BlokTuru, parcalar: Vec<Parca>) -> Blok {
        Blok {
            tur,
            ortali: false,
            parcalar,
        }
    }

    fn isaretle(metin: &str) -> String {
        Heceleyici::default()
            .isaretle(metin)
            .replace(YUMUSAK_TIRE, "-")
    }

    #[test]
    fn heceleme_sinirlari() {
        assert_eq!(isaretle("kitaplarımızdan"), "ki-tap-la-rı-mız-dan");
        assert_eq!(isaretle("Kitaplarımızdan"), "Ki-tap-la-rı-mız-dan");
        // Kesmenin iki yanı ayrı; 5 harfliye ve kısaya dokunulmaz.
        assert_eq!(isaretle("Ali'nin kalem"), "Ali'nin kalem");
        assert_eq!(isaretle("İstanbul'dakiler"), "İs-tan-bul'da-ki-ler");
        assert_eq!(isaretle("kitap"), "kitap");
        // İlk ya da son hece tek harfse o sınır atlanır.
        assert_eq!(isaretle("ilerideki"), "ile-ri-de-ki");
        assert_eq!(isaretle("arabaya"), "ara-ba-ya");
        // Sayı, kısaltma, adres, noktalama.
        assert_eq!(
            isaretle("1990'larda 123456 UNESCO"),
            "1990'larda 123456 UNESCO"
        );
        assert_eq!(isaretle("https://ornekleme.com"), "https://ornekleme.com");
        assert_eq!(
            isaretle("«Kitaplarımızdan», dedi.\n  Bekledi..."),
            "«Ki-tap-la-rı-mız-dan», dedi.\n  Bek-le-di..."
        );
        assert_eq!(isaretle(""), "");
    }

    #[test]
    fn xml_ozel_karakterleri() {
        let bloklar = vec![blok(
            BlokTuru::P,
            vec![parca(r#"Tom & Jerry <b> "tırnak" 'tek' a]]>b"#)],
        )];
        let xml = belge_xml(&bloklar, false);
        assert!(
            xml.contains("Tom &amp; Jerry &lt;b&gt; &quot;tırnak&quot; &apos;tek&apos; a]]&gt;b")
        );
        let tmp = tempfile::tempdir().unwrap();
        let yol = tmp.path().join("ozel.docx");
        disa_aktar(&yol, &bloklar, true).unwrap();
        let html = crate::ice_aktar::ice_aktar(&yol).unwrap().html;
        assert_eq!(
            html,
            "<p>Tom &amp; Jerry &lt;b&gt; &quot;tırnak&quot; 'tek' a]]&gt;b</p>"
        );
    }

    #[test]
    fn word_gidis_donus() {
        let mut ortali = blok(
            BlokTuru::P,
            vec![
                parca("Büyük kubbeli serin "),
                Parca {
                    metin: "Dîvan".into(),
                    kalin: true,
                    ..Parca::default()
                },
                parca(", bugün "),
                Parca {
                    metin: "gölgeliydi".into(),
                    italik: true,
                    ..Parca::default()
                },
                parca(".\nPencerelerden"),
            ],
        );
        ortali.ortali = true;
        let bloklar = vec![
            blok(BlokTuru::H1, vec![parca("Pembe İncili Kaftan")]),
            ortali,
            blok(BlokTuru::H2, vec![parca("Birinci Bölüm")]),
            blok(
                BlokTuru::P,
                vec![
                    parca("Kita"),
                    Parca {
                        metin: "plarımızdan".into(),
                        alti_cizili: true,
                        ustu_cizili: true,
                        ..Parca::default()
                    },
                    parca(" süzülen ışıklar."),
                ],
            ),
        ];
        let beklenen = concat!(
            "<h1>Pembe İncili Kaftan</h1>",
            r#"<p style="text-align: center">Büyük kubbeli serin <strong>Dîvan</strong>, bugün <em>gölgeliydi</em>.<br>Pencerelerden</p>"#,
            "<h2>Birinci Bölüm</h2>",
            "<p>Kita<u><s>plarımızdan</s></u> süzülen ışıklar.</p>",
        );
        let tmp = tempfile::tempdir().unwrap();
        for hecele in [false, true] {
            let yol = tmp.path().join(format!("Deneme {hecele}.docx"));
            disa_aktar(&yol, &bloklar, hecele).unwrap();
            let sonuc = crate::ice_aktar::ice_aktar(&yol).unwrap();
            assert_eq!(sonuc.html, beklenen, "hecele={hecele}");
            assert_eq!(sonuc.paragraf, 4);
            assert!(!sonuc.html.contains(YUMUSAK_TIRE));
        }
        let xml = belge_xml(&bloklar, true);
        // Parça sınırını aşan kelime de hecelenir: Ki|ta + p|la|rı|mız|dan
        assert!(xml.contains(
            r#"<w:t xml:space="preserve">Ki</w:t><w:softHyphen/><w:t xml:space="preserve">ta</w:t>"#
        ));
        assert!(xml.contains("<w:softHyphen/><w:t xml:space=\"preserve\">la</w:t>"));
        assert!(!belge_xml(&bloklar, false).contains("softHyphen"));
    }

    #[test]
    fn duz_metin_ve_uzanti() {
        let bloklar = vec![
            blok(BlokTuru::H1, vec![parca("Başlık")]),
            blok(BlokTuru::P, vec![parca("  ")]),
            blok(BlokTuru::P, vec![parca("Bir\nİki kitaplarımızdan")]),
        ];
        assert_eq!(
            duz_metin(&bloklar, false),
            "Başlık\n\nBir\nİki kitaplarımızdan\n"
        );
        assert_eq!(
            duz_metin(&bloklar, true),
            "Baş\u{AD}lık\n\nBir\nİki ki\u{AD}tap\u{AD}la\u{AD}rı\u{AD}mız\u{AD}dan\n"
        );
        assert_eq!(duz_metin(&[], true), "");

        let tmp = tempfile::tempdir().unwrap();
        let yol = tmp.path().join("a.TXT");
        disa_aktar(&yol, &bloklar, false).unwrap();
        let geri = crate::ice_aktar::ice_aktar(&yol).unwrap();
        assert_eq!(geri.paragraf, 2);
        assert!(disa_aktar(&tmp.path().join("a.pdf"), &bloklar, false)
            .unwrap_err()
            .contains(".docx"));
        assert!(disa_aktar(&tmp.path().join("uzantisiz"), &bloklar, false).is_err());
        // Boş belge de geçerli bir Word dosyasıdır.
        let bos = tmp.path().join("bos.docx");
        disa_aktar(&bos, &[], true).unwrap();
        assert!(zip::ZipArchive::new(std::fs::File::open(&bos).unwrap()).is_ok());
    }

    #[test]
    fn json_bicimi() {
        let bloklar: Vec<Blok> = serde_json::from_str(
            r#"[{"tur":"h2","ortali":true,"parcalar":[{"metin":"a","kalin":true,"altiCizili":true}]},{"tur":"p","parcalar":[]}]"#,
        )
        .unwrap();
        assert_eq!(bloklar[0].tur, BlokTuru::H2);
        assert!(bloklar[0].ortali && bloklar[0].parcalar[0].alti_cizili);
        assert!(!bloklar[0].parcalar[0].italik);
        assert!(serde_json::from_str::<Vec<Blok>>(r#"[{"tur":"h3"}]"#).is_err());
    }

    /// `KATIP_DISA_AKTAR` dizinine örnek .docx ve .txt yazar (LibreOffice ile denemek için).
    #[test]
    fn ornek_dosyalar() {
        let Ok(dizin) = std::env::var("KATIP_DISA_AKTAR") else {
            return;
        };
        let mut ortali = blok(BlokTuru::H1, vec![parca("Pembe İncili Kaftan")]);
        ortali.ortali = true;
        let mut bloklar = vec![ortali, blok(BlokTuru::H2, vec![parca("Ömer Seyfettin")])];
        for _ in 0..30 {
            bloklar.push(blok(
                BlokTuru::P,
                vec![
                    parca("Büyük kubbeli serin Dîvan, bugün daha sakin, daha gölgeliydi. Pencerelerden süzülen mavi, mor, sincâbî bahar ışıkları, "),
                    Parca { metin: "çinilerinin yeşil derinliklerinde".into(), italik: true, ..Parca::default() },
                    parca(" birikiyor, koyulaşıyordu. Ali'nin & Veli'nin <kitaplarımızdan> haberi yoktu."),
                ],
            ));
        }
        let dizin = Path::new(&dizin);
        disa_aktar(&dizin.join("ornek.docx"), &bloklar, true).unwrap();
        disa_aktar(&dizin.join("ornek.txt"), &bloklar, true).unwrap();
    }
}
