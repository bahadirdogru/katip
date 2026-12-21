//! InDesign / InCopy'ye aktarma: ICML (InCopy Markup). Dosya InDesign'da "Yerleştir"
//! (Ctrl+D) ile bir metin çerçevesine alınır. Her paragraf adlı bir paragraf stiliyle
//! (Gövde, Başlık 1…6, Alıntı, Dipnot), kalın/italik/yabancı söz adlı bir karakter
//! stiliyle gelir; mizanpajı yapan kişi görünümü bu stilleri bir kez düzenleyerek belirler.
//! Dipnotlar InDesign'ın gerçek dipnotlarıdır. Heceleme eklenmez: InDesign kendi heceler.

use crate::disa_aktar::{Blok, BlokTuru, Parca};

const NORMAL_KARAKTER: &str = "$ID/NormalCharacterStyle";
const NORMAL_PARAGRAF: &str = "$ID/NormalParagraphStyle";
/// Paragraf içi satır sonu (InDesign'da "zorunlu satır sonu").
const SATIR_SONU: char = '\u{2028}';

/// (ad, öznitelikler)
const PARAGRAF_STILLERI: &[(&str, &str)] = &[
    ("Gövde", r#" AppliedLanguage="$ID/Turkish""#),
    (
        "Başlık 1",
        r#" AppliedLanguage="$ID/Turkish" FontStyle="Bold" PointSize="24" SpaceBefore="24" SpaceAfter="12" KeepWithNext="1" Hyphenation="false""#,
    ),
    (
        "Başlık 2",
        r#" AppliedLanguage="$ID/Turkish" FontStyle="Bold" PointSize="18" SpaceBefore="18" SpaceAfter="9" KeepWithNext="1" Hyphenation="false""#,
    ),
    (
        "Başlık 3",
        r#" AppliedLanguage="$ID/Turkish" FontStyle="Bold" PointSize="14" SpaceBefore="14" SpaceAfter="7" KeepWithNext="1" Hyphenation="false""#,
    ),
    (
        "Başlık 4",
        r#" AppliedLanguage="$ID/Turkish" FontStyle="Bold" PointSize="12" SpaceBefore="12" SpaceAfter="6" KeepWithNext="1" Hyphenation="false""#,
    ),
    (
        "Başlık 5",
        r#" AppliedLanguage="$ID/Turkish" FontStyle="Bold" PointSize="11" SpaceBefore="11" SpaceAfter="5" KeepWithNext="1" Hyphenation="false""#,
    ),
    (
        "Başlık 6",
        r#" AppliedLanguage="$ID/Turkish" FontStyle="Italic" PointSize="11" SpaceBefore="11" SpaceAfter="5" KeepWithNext="1" Hyphenation="false""#,
    ),
    (
        "Alıntı",
        r#" AppliedLanguage="$ID/Turkish" LeftIndent="24" RightIndent="24""#,
    ),
    ("Dipnot", r#" AppliedLanguage="$ID/Turkish" PointSize="8""#),
];

const KARAKTER_STILLERI: &[(&str, &str)] = &[
    ("Kalın", r#" FontStyle="Bold""#),
    ("İtalik", r#" FontStyle="Italic""#),
    ("Kalın İtalik", r#" FontStyle="Bold Italic""#),
    // Yabancı söz: Türkçe heceleme ve yazım denetimi uygulanmaz.
    (
        "Yabancı",
        r#" FontStyle="Italic" AppliedLanguage="$ID/[No Language]""#,
    ),
];

fn kacir(s: &str, cikti: &mut String) {
    for c in s.chars() {
        match c {
            '&' => cikti.push_str("&amp;"),
            '<' => cikti.push_str("&lt;"),
            '>' => cikti.push_str("&gt;"),
            '"' => cikti.push_str("&quot;"),
            '\r' => {}
            '\n' => cikti.push(SATIR_SONU),
            // Yumuşak tire ve XML'de geçersiz denetim karakterleri atılır.
            '\u{AD}' | '\u{FFFE}' | '\u{FFFF}' => {}
            c if (c as u32) < 0x20 && c != '\t' => {}
            c => cikti.push(c),
        }
    }
}

fn paragraf_stili(blok: &Blok) -> String {
    match blok.tur {
        BlokTuru::P if blok.alinti => "Alıntı".into(),
        BlokTuru::P => "Gövde".into(),
        tur => {
            let varsayilan = if tur == BlokTuru::H1 { 1 } else { 2 };
            format!("Başlık {}", blok.duzey.unwrap_or(varsayilan).clamp(1, 6))
        }
    }
}

/// Parçanın karakter stili ve yerel biçim öznitelikleri.
///
/// InDesign'da karakter stilinin yazı biçemi paragraf stilininkini ezer (birleşmez); bu yüzden
/// kalın başlıktaki italik söz ayrıca "Bold Italic" olarak yazılır.
fn karakter_araligi(parca: &Parca, taban: (bool, bool), xml: &mut String) {
    let (stil, yerel_bicem) = match (parca.dil.is_some(), parca.kalin, parca.italik) {
        (true, true, _) => (Some("Yabancı"), Some("Bold Italic")),
        (true, false, _) => (Some("Yabancı"), None),
        (false, true, true) => (Some("Kalın İtalik"), None),
        (false, true, false) => (Some("Kalın"), None),
        (false, false, true) => (Some("İtalik"), None),
        (false, false, false) => (None, None),
    };
    let kalin = parca.kalin || taban.0;
    let italik = parca.italik || parca.dil.is_some() || taban.1;
    let yerel_bicem = if stil.is_some() && stil != Some("Kalın İtalik") && kalin && italik {
        Some("Bold Italic")
    } else {
        yerel_bicem
    };
    xml.push_str(r#"<CharacterStyleRange AppliedCharacterStyle=""#);
    match stil {
        Some(ad) => {
            xml.push_str("CharacterStyle/");
            xml.push_str(ad);
        }
        None => xml.push_str(NORMAL_KARAKTER),
    }
    xml.push('"');
    if let Some(b) = yerel_bicem {
        xml.push_str(r#" FontStyle=""#);
        xml.push_str(b);
        xml.push('"');
    }
    if parca.alti_cizili {
        xml.push_str(r#" Underline="true""#);
    }
    if parca.ustu_cizili {
        xml.push_str(r#" StrikeThru="true""#);
    }
    if parca.ust_simge {
        xml.push_str(r#" Position="Superscript""#);
    } else if parca.alt_simge {
        xml.push_str(r#" Position="Subscript""#);
    }
    xml.push('>');
}

fn dipnot_yaz(metin: &str, xml: &mut String) {
    xml.push_str(r#"<CharacterStyleRange AppliedCharacterStyle=""#);
    xml.push_str(NORMAL_KARAKTER);
    xml.push_str(r#"" Position="Superscript"><Footnote>"#);
    xml.push_str(r#"<ParagraphStyleRange AppliedParagraphStyle="ParagraphStyle/Dipnot">"#);
    xml.push_str(r#"<CharacterStyleRange AppliedCharacterStyle=""#);
    xml.push_str(NORMAL_KARAKTER);
    // <?ACE 4?>: dipnotun kendi numarası (InDesign numaralandırır).
    xml.push_str(r#""><Content><?ACE 4?>"#);
    xml.push('\t');
    kacir(metin.trim(), xml);
    xml.push_str("</Content></CharacterStyleRange></ParagraphStyleRange></Footnote>");
    xml.push_str("</CharacterStyleRange>");
}

/// Blokları ICML belgesine çevirir.
pub fn icml_yaz(bloklar: &[Blok]) -> String {
    let mut xml = String::with_capacity(4096 + bloklar.len() * 256);
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n");
    xml.push_str("<?aid style=\"50\" type=\"snippet\" readerVersion=\"6.0\" featureSet=\"513\" product=\"8.0(370)\" ?>\n");
    xml.push_str("<?aid SnippetType=\"InCopyInterchange\"?>\n");
    xml.push_str("<Document DOMVersion=\"8.0\" Self=\"katip_doc\">\n");

    xml.push_str("<RootCharacterStyleGroup Self=\"katip_character_styles\">\n");
    xml.push_str("<CharacterStyle Self=\"$ID/NormalCharacterStyle\" Name=\"Default\" />\n");
    for (ad, oznitelik) in KARAKTER_STILLERI {
        xml.push_str(&format!(
            "<CharacterStyle Self=\"CharacterStyle/{ad}\" Name=\"{ad}\"{oznitelik}><Properties><BasedOn type=\"object\">{NORMAL_KARAKTER}</BasedOn></Properties></CharacterStyle>\n"
        ));
    }
    xml.push_str("</RootCharacterStyleGroup>\n");

    xml.push_str("<RootParagraphStyleGroup Self=\"katip_paragraph_styles\">\n");
    xml.push_str(
        "<ParagraphStyle Self=\"$ID/NormalParagraphStyle\" Name=\"$ID/NormalParagraphStyle\" />\n",
    );
    for (ad, oznitelik) in PARAGRAF_STILLERI {
        xml.push_str(&format!(
            "<ParagraphStyle Self=\"ParagraphStyle/{ad}\" Name=\"{ad}\"{oznitelik}><Properties><BasedOn type=\"object\">{NORMAL_PARAGRAF}</BasedOn></Properties></ParagraphStyle>\n"
        ));
    }
    xml.push_str("</RootParagraphStyleGroup>\n");

    xml.push_str("<Story Self=\"katip_story\" TrackChanges=\"false\" StoryTitle=\"\" AppliedTOCStyle=\"n\" AppliedNamedGrid=\"n\">\n");
    xml.push_str("<StoryPreference OpticalMarginAlignment=\"false\" OpticalMarginSize=\"12\" />\n");

    for (i, blok) in bloklar.iter().enumerate() {
        let stil = paragraf_stili(blok);
        // Paragraf stilinin kendi yazı biçemi (kalın, italik)
        let taban = PARAGRAF_STILLERI.iter().find(|(ad, _)| *ad == stil).map_or(
            (false, false),
            |(_, o)| {
                (
                    o.contains(r#"FontStyle="Bold"#),
                    o.contains(r#"FontStyle="Italic""#) || o.contains(r#"FontStyle="Bold Italic""#),
                )
            },
        );
        xml.push_str("<ParagraphStyleRange AppliedParagraphStyle=\"ParagraphStyle/");
        xml.push_str(&stil);
        xml.push('"');
        let hiza = match (blok.ortali, blok.hiza.as_deref()) {
            (true, _) => Some("CenterAlign"),
            (false, Some("right")) => Some("RightAlign"),
            (false, Some("justify")) => Some("LeftJustified"),
            _ => None,
        };
        if let Some(h) = hiza {
            xml.push_str(" Justification=\"");
            xml.push_str(h);
            xml.push('"');
        }
        xml.push('>');
        for parca in &blok.parcalar {
            if let Some(dipnot) = &parca.dipnot {
                dipnot_yaz(dipnot, &mut xml);
            } else if !parca.metin.is_empty() {
                karakter_araligi(parca, taban, &mut xml);
                xml.push_str("<Content>");
                kacir(&parca.metin, &mut xml);
                xml.push_str("</Content></CharacterStyleRange>");
            }
        }
        // Paragraf sonu: son paragraf dışında her paragrafın sonunda.
        if i + 1 < bloklar.len() {
            xml.push_str("<CharacterStyleRange AppliedCharacterStyle=\"");
            xml.push_str(NORMAL_KARAKTER);
            xml.push_str("\"><Br /></CharacterStyleRange>");
        }
        xml.push_str("</ParagraphStyleRange>\n");
    }

    xml.push_str("</Story>\n</Document>\n");
    xml
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blok(tur: BlokTuru, parcalar: Vec<Parca>) -> Blok {
        Blok {
            tur,
            ortali: false,
            duzey: None,
            hiza: None,
            alinti: false,
            parcalar,
        }
    }

    fn parca(metin: &str) -> Parca {
        Parca {
            metin: metin.into(),
            ..Parca::default()
        }
    }

    /// Açılan her öğe kapanıyor mu (işlem yönergeleri ve kendini kapatanlar hariç).
    fn dengeli(xml: &str) -> bool {
        let mut yigin: Vec<&str> = Vec::new();
        let mut kalan = xml;
        while let Some(i) = kalan.find('<') {
            let son = match kalan[i..].find('>') {
                Some(s) => i + s,
                None => return false,
            };
            let etiket = &kalan[i + 1..son];
            kalan = &kalan[son + 1..];
            if etiket.starts_with('?') || etiket.ends_with('/') {
                continue;
            }
            if let Some(ad) = etiket.strip_prefix('/') {
                if yigin.pop() != Some(ad) {
                    return false;
                }
            } else {
                yigin.push(etiket.split_whitespace().next().unwrap_or(""));
            }
        }
        yigin.is_empty()
    }

    #[test]
    fn kalin_baslikta_italik() {
        let italik = Parca {
            metin: "aşk".into(),
            italik: true,
            ..Parca::default()
        };
        let xml = icml_yaz(&[
            blok(BlokTuru::H1, vec![parca("Mesnevi'de "), italik.clone()]),
            blok(BlokTuru::P, vec![italik]),
        ]);
        // Başlık kalın olduğundan italik söz kalınlığını yitirmesin; gövdede yalnızca italik.
        assert_eq!(
            xml.matches(
                r#"AppliedCharacterStyle="CharacterStyle/İtalik" FontStyle="Bold Italic">"#
            )
            .count(),
            1
        );
        assert_eq!(
            xml.matches(r#"AppliedCharacterStyle="CharacterStyle/İtalik">"#)
                .count(),
            1
        );
    }

    #[test]
    fn stiller_dipnot_ve_kacirma() {
        let mut baslik = blok(BlokTuru::H2, vec![parca("Birinci Bölüm")]);
        baslik.duzey = Some(3);
        baslik.ortali = true;
        let mut alinti = blok(BlokTuru::P, vec![parca("Söz uçar.")]);
        alinti.alinti = true;
        let bloklar = vec![
            baslik,
            blok(
                BlokTuru::P,
                vec![
                    parca("Ali & Veli <geldi>\nikinci satır "),
                    Parca {
                        metin: "kalın".into(),
                        kalin: true,
                        alti_cizili: true,
                        ..Parca::default()
                    },
                    Parca {
                        dipnot: Some(" Bkz. \"Divan\" ".into()),
                        ..Parca::default()
                    },
                    Parca {
                        metin: "carpe diem".into(),
                        dil: Some("la".into()),
                        ..Parca::default()
                    },
                    Parca {
                        metin: "2".into(),
                        ust_simge: true,
                        ..Parca::default()
                    },
                ],
            ),
            alinti,
        ];
        let xml = icml_yaz(&bloklar);
        assert!(dengeli(&xml), "{xml}");
        assert!(xml.starts_with("<?xml"));
        assert!(xml.contains("<?aid SnippetType=\"InCopyInterchange\"?>"));
        assert!(xml.contains(
            r#"<ParagraphStyleRange AppliedParagraphStyle="ParagraphStyle/Başlık 3" Justification="CenterAlign">"#
        ));
        assert!(xml.contains(r#"AppliedParagraphStyle="ParagraphStyle/Gövde">"#));
        assert!(xml.contains(r#"AppliedParagraphStyle="ParagraphStyle/Alıntı">"#));
        assert!(xml.contains("Ali &amp; Veli &lt;geldi&gt;\u{2028}ikinci satır "));
        assert!(xml.contains(
            r#"<CharacterStyleRange AppliedCharacterStyle="CharacterStyle/Kalın" Underline="true"><Content>kalın</Content>"#
        ));
        assert!(xml.contains(
            "<Footnote><ParagraphStyleRange AppliedParagraphStyle=\"ParagraphStyle/Dipnot\">"
        ));
        assert!(xml.contains("<Content><?ACE 4?>\tBkz. &quot;Divan&quot;</Content>"));
        assert!(xml.contains(
            r#"AppliedCharacterStyle="CharacterStyle/Yabancı"><Content>carpe diem</Content>"#
        ));
        assert!(xml.contains(r#"Position="Superscript"><Content>2</Content>"#));
        // Üç paragraf: iki paragraf sonu.
        assert_eq!(xml.matches("<Br />").count(), 2);
        // Kullanılan her stil tanımlıdır.
        for ad in ["Gövde", "Başlık 3", "Alıntı", "Dipnot"] {
            assert!(xml.contains(&format!("<ParagraphStyle Self=\"ParagraphStyle/{ad}\"")));
        }
        for ad in ["Kalın", "Yabancı"] {
            assert!(xml.contains(&format!("<CharacterStyle Self=\"CharacterStyle/{ad}\"")));
        }
        assert!(dengeli(&icml_yaz(&[])));
    }
}
