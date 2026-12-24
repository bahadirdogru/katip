//! InDesign / InCopy metnini (ICML) düzenleyiciye almak. Katip'in yazdığı dosyalar
//! (`icml` modülü) eksiksiz geri okunur: başlık düzeyleri, alıntı, hiza, kalın, italik,
//! altı ve üstü çizili, üst ve alt simge, yabancı söz ve dipnotlar. InDesign'ın kendi
//! yazdığı ICML'de stil adları farklı olabilir; "Başlık N" / "Heading N" ve "Alıntı" /
//! "Quote" adları tanınır, ötekiler gövde paragrafı olur. Tablo düzeni, görüntü, not ve
//! silinmiş (izlenen) metin alınmaz. ICML yabancı sözün dilini taşımaz; dil "und" olur.

use std::collections::HashMap;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

use crate::ice_aktar::{basvuru_karakteri, paragraflar_html, tiresiz, Bicim, Icerik, Paragraf};

/// Paragraf içi satır sonu (InDesign'da "zorunlu satır sonu").
const SATIR_SONU: char = '\u{2028}';

fn ozellik(e: &BytesStart, ad: &str) -> Option<String> {
    e.try_get_attribute(ad)
        .ok()
        .flatten()
        .map(|a| a.value.into_owned())
}

/// "ParagraphStyle/Grup%3aBaşlık 1" → "başlık 1"
fn stil_adi(kimlik: &str) -> String {
    let ad = kimlik.rsplit('/').next().unwrap_or(kimlik);
    let ad = ad.rsplit("%3a").next().unwrap_or(ad);
    // "İ" küçültülünce "i" + birleşen nokta olur; nokta atılır.
    ad.rsplit(':')
        .next()
        .unwrap_or(ad)
        .trim()
        .to_lowercase()
        .replace('\u{307}', "")
}

/// Stil adından başlık düzeyi.
fn baslik_duzeyi(ad: &str) -> Option<u8> {
    if matches!(ad, "title" | "başlık" | "baslik") {
        return Some(1);
    }
    ["başlık ", "baslik ", "heading ", "h"]
        .iter()
        .find_map(|onek| ad.strip_prefix(onek))
        .and_then(|d| d.trim().parse::<u8>().ok())
        .filter(|d| (1..=9).contains(d))
        .map(|d| d.min(6))
}

fn alinti_mi(ad: &str) -> bool {
    matches!(
        ad,
        "alıntı" | "alinti" | "quote" | "block quote" | "blockquote"
    )
}

/// Yazı biçeminden (ör. "Bold Italic") kalın ve italik.
fn yazi_bicemi(bicem: &str) -> (bool, bool) {
    let b = bicem.to_lowercase();
    (
        b.contains("bold") || b.contains("black") || b.contains("heavy"),
        b.contains("italic") || b.contains("oblique"),
    )
}

/// Karakter stili tanımı: yazı biçemi ve "dil yok" (yabancı söz) bilgisi.
#[derive(Default, Clone)]
struct KarakterStili {
    bicem: Option<String>,
    yabanci: bool,
}

fn hiza(deger: Option<String>) -> Option<&'static str> {
    match deger.as_deref() {
        Some("CenterAlign" | "CenterJustified") => Some("center"),
        Some("RightAlign" | "RightJustified") => Some("right"),
        Some("LeftJustified" | "FullyJustified") => Some("justify"),
        _ => None,
    }
}

/// Geçerli paragraf aralığının özelliklerini taşıyan boş paragraf.
fn yeni_paragraf(duzey: Option<u8>, alinti: bool, hiza: Option<&'static str>) -> Paragraf {
    Paragraf {
        duzey,
        hiza,
        alinti,
        parcalar: Vec::new(),
    }
}

/// `Content` metnini satır sonlarından bölerek paragrafa ekler.
fn metin_ekle(p: &mut Paragraf, bicim: &Bicim, metin: &str) {
    for (i, satir) in tiresiz(metin).split(SATIR_SONU).enumerate() {
        if i > 0 {
            p.parcalar.push((bicim.clone(), Icerik::SatirSonu));
        }
        if !satir.is_empty() {
            p.parcalar
                .push((bicim.clone(), Icerik::Metin(satir.to_owned())));
        }
    }
}

pub fn icml_html(veri: &[u8]) -> Result<String, String> {
    let mut okuyucu = Reader::from_reader(veri);
    let mut tampon = Vec::new();

    let mut karakter_stilleri: HashMap<String, KarakterStili> = HashMap::new();
    let mut paragraflar: Vec<Paragraf> = Vec::new();
    // Geçerli paragraf aralığının özellikleri (dipnot içindeki aralıklar bunları değiştirmez).
    let (mut duzey, mut alinti, mut hizasi) = (None, false, None);
    let mut p: Option<Paragraf> = None;
    let mut bicim = Bicim::default();
    let mut dipnot: Option<String> = None;
    let mut dipnot_derinligi = 0usize;
    let mut icerikte = false; // Content içinde
    let mut atlanan = 0usize; // Not ya da silinmiş metin içinde
    let mut belge_var = false;

    loop {
        let olay = okuyucu
            .read_event_into(&mut tampon)
            .map_err(|e| format!("ICML dosyası okunamadı: {e}"))?;
        match olay {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let bos = matches!(olay, Event::Empty(_));
                match e.name().as_ref() {
                    "Document" | "Story" => belge_var = true,
                    "CharacterStyle" => {
                        if let Some(kimlik) = ozellik(e, "Self") {
                            let dil = ozellik(e, "AppliedLanguage").unwrap_or_default();
                            karakter_stilleri.insert(
                                kimlik,
                                KarakterStili {
                                    bicem: ozellik(e, "FontStyle"),
                                    yabanci: dil.contains("No Language"),
                                },
                            );
                        }
                    }
                    "Note" if !bos => atlanan += 1,
                    "Change" if !bos => {
                        if atlanan > 0 || ozellik(e, "ChangeType").as_deref() == Some("DeletedText")
                        {
                            atlanan += 1;
                        }
                    }
                    "Footnote" if !bos && atlanan == 0 => {
                        dipnot_derinligi += 1;
                        if dipnot.is_none() {
                            dipnot = Some(String::new());
                        }
                    }
                    "ParagraphStyleRange" if !bos && atlanan == 0 && dipnot.is_none() => {
                        let ad = stil_adi(&ozellik(e, "AppliedParagraphStyle").unwrap_or_default());
                        duzey = baslik_duzeyi(&ad);
                        alinti = alinti_mi(&ad);
                        hizasi = hiza(ozellik(e, "Justification"));
                        p = Some(yeni_paragraf(duzey, alinti, hizasi));
                    }
                    "ParagraphStyleRange" if !bos && atlanan == 0 => {
                        // Dipnotun ikinci paragrafı: araya boşluk
                        if let Some(d) = dipnot.as_mut() {
                            if !d.trim().is_empty() {
                                d.push(' ');
                            }
                        }
                    }
                    "CharacterStyleRange" if atlanan == 0 && dipnot.is_none() => {
                        let kimlik = ozellik(e, "AppliedCharacterStyle").unwrap_or_default();
                        let ad = stil_adi(&kimlik);
                        let tanim = karakter_stilleri.get(&kimlik).cloned().unwrap_or_default();
                        // Yerel yazı biçemi stilinkini ezer; ikisi de yoksa stil adına bakılır.
                        let (kalin, italik) = match ozellik(e, "FontStyle").or(tanim.bicem) {
                            Some(b) => yazi_bicemi(&b),
                            None => yazi_bicemi(match ad.as_str() {
                                "kalın" => "bold",
                                "italik" => "italic",
                                "kalın italik" => "bold italic",
                                _ => "",
                            }),
                        };
                        let yabanci = tanim.yabanci || ad == "yabancı";
                        let konum = ozellik(e, "Position");
                        bicim = Bicim {
                            kalin,
                            italik: italik && !yabanci,
                            alti: ozellik(e, "Underline").as_deref() == Some("true"),
                            ustu: ozellik(e, "StrikeThru").as_deref() == Some("true"),
                            ust_simge: konum.as_deref() == Some("Superscript"),
                            alt_simge: konum.as_deref() == Some("Subscript"),
                            dil: yabanci.then(|| "und".to_owned()),
                        };
                    }
                    "Content" if !bos && atlanan == 0 => icerikte = true,
                    "Br" if atlanan == 0 => match dipnot.as_mut() {
                        Some(d) => d.push(' '),
                        None => {
                            if let Some(biten) = p.replace(yeni_paragraf(duzey, alinti, hizasi)) {
                                paragraflar.push(biten);
                            }
                        }
                    },
                    _ => {}
                }
            }
            Event::End(ref e) => match e.name().as_ref() {
                "Content" => icerikte = false,
                "Note" | "Change" => atlanan = atlanan.saturating_sub(1),
                "Footnote" if dipnot_derinligi > 0 => {
                    dipnot_derinligi -= 1;
                    if dipnot_derinligi == 0 {
                        let metin = dipnot.take().unwrap_or_default();
                        let metin = metin.split_whitespace().collect::<Vec<_>>().join(" ");
                        if let (Some(p), false) = (p.as_mut(), metin.is_empty()) {
                            p.parcalar.push((Bicim::default(), Icerik::Dipnot(metin)));
                        }
                    }
                }
                "ParagraphStyleRange" if atlanan == 0 && dipnot.is_none() => {
                    if let Some(biten) = p.take() {
                        paragraflar.push(biten);
                    }
                }
                _ => {}
            },
            Event::Text(ref t) if icerikte => match dipnot.as_mut() {
                Some(d) => d.push_str(&tiresiz(t.as_ref()).replace(SATIR_SONU, " ")),
                None => {
                    if let Some(p) = p.as_mut() {
                        metin_ekle(p, &bicim, t.as_ref());
                    }
                }
            },
            Event::GeneralRef(ref r) if icerikte => {
                if let Some(ch) = basvuru_karakteri(r) {
                    match dipnot.as_mut() {
                        Some(d) => d.push(ch),
                        None => {
                            if let Some(p) = p.as_mut() {
                                p.parcalar
                                    .push((bicim.clone(), Icerik::Metin(ch.to_string())));
                            }
                        }
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
        tampon.clear();
    }
    if !belge_var {
        return Err("Dosya ICML (InDesign / InCopy) biçiminde değil.".into());
    }
    Ok(paragraflar_html(&paragraflar))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disa_aktar::{Blok, BlokTuru, Parca};
    use crate::icml::icml_yaz;

    fn parca(metin: &str) -> Parca {
        Parca {
            metin: metin.into(),
            ..Parca::default()
        }
    }

    fn blok(tur: BlokTuru, duzey: Option<u8>, parcalar: Vec<Parca>) -> Blok {
        Blok {
            tur,
            ortali: false,
            duzey,
            hiza: None,
            alinti: false,
            parcalar,
        }
    }

    #[test]
    fn katipin_yazdigi_icml_geri_okunur() {
        let mut saga = blok(
            BlokTuru::P,
            None,
            vec![
                parca("H"),
                Parca {
                    metin: "2".into(),
                    alt_simge: true,
                    ..Parca::default()
                },
                parca("O & m"),
                Parca {
                    metin: "2".into(),
                    ust_simge: true,
                    ..Parca::default()
                },
                parca("\nikinci satır"),
            ],
        );
        saga.hiza = Some("right".into());
        let mut alinti = blok(BlokTuru::P, None, vec![parca("Söz uçar, yazı kalır.")]);
        alinti.alinti = true;
        let mut ortali = blok(BlokTuru::H2, Some(3), vec![parca("Ara Başlık")]);
        ortali.ortali = true;
        let bloklar = vec![
            blok(BlokTuru::H1, Some(1), vec![parca("Biçim <Denemesi>")]),
            blok(
                BlokTuru::P,
                None,
                vec![
                    parca("Biri "),
                    Parca {
                        metin: "kalın".into(),
                        kalin: true,
                        ..Parca::default()
                    },
                    parca(", biri "),
                    Parca {
                        metin: "italik".into(),
                        italik: true,
                        ..Parca::default()
                    },
                    parca(", biri "),
                    Parca {
                        metin: "çizili".into(),
                        alti_cizili: true,
                        ustu_cizili: true,
                        ..Parca::default()
                    },
                    parca("; "),
                    Parca {
                        metin: "status quo".into(),
                        dil: Some("la".into()),
                        ..Parca::default()
                    },
                    Parca {
                        dipnot: Some("Latince: mevcut durum.".into()),
                        ..Parca::default()
                    },
                    parca("."),
                ],
            ),
            ortali,
            alinti,
            saga,
        ];
        let html = icml_html(icml_yaz(&bloklar).as_bytes()).unwrap();
        assert_eq!(
            html,
            concat!(
                "<h1>Biçim &lt;Denemesi&gt;</h1>",
                "<p>Biri <strong>kalın</strong>, biri <em>italik</em>, biri <u><s>çizili</s></u>; ",
                r#"<span class="yabanci" lang="und">status quo</span>"#,
                r#"<span data-dipnot role="doc-footnote" class="dipnot">Latince: mevcut durum.</span>.</p>"#,
                r#"<h3 style="text-align: center">Ara Başlık</h3>"#,
                "<blockquote><p>Söz uçar, yazı kalır.</p></blockquote>",
                r#"<p style="text-align: right">H<sub>2</sub>O &amp; m<sup>2</sup><br>ikinci satır</p>"#,
            )
        );
    }

    #[test]
    fn indesign_bicimi_ve_bozuk_dosya() {
        // InDesign bir paragraf aralığına birden çok paragraf koyar; stil adları İngilizcedir.
        let icml = concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?><Document DOMVersion="16.0">"#,
            r#"<RootCharacterStyleGroup><CharacterStyle Self="CharacterStyle/Vurgu" Name="Vurgu" FontStyle="Italic"/></RootCharacterStyleGroup>"#,
            r#"<Story Self="u1"><ParagraphStyleRange AppliedParagraphStyle="ParagraphStyle/Heading 2">"#,
            r#"<CharacterStyleRange AppliedCharacterStyle="CharacterStyle/$ID/[No character style]"><Content>Bölüm</Content><Br/></CharacterStyleRange></ParagraphStyleRange>"#,
            r#"<ParagraphStyleRange AppliedParagraphStyle="ParagraphStyle/Body" Justification="LeftJustified">"#,
            r#"<CharacterStyleRange AppliedCharacterStyle="CharacterStyle/$ID/[No character style]"><Content>İlk </Content></CharacterStyleRange>"#,
            r#"<CharacterStyleRange AppliedCharacterStyle="CharacterStyle/Vurgu"><Content>vurgulu</Content></CharacterStyleRange>"#,
            r#"<CharacterStyleRange AppliedCharacterStyle="CharacterStyle/$ID/[No character style]"><Content> paragraf.</Content><Br/>"#,
            r#"<Change ChangeType="DeletedText"><Content>silinen</Content></Change><Note><ParagraphStyleRange><CharacterStyleRange><Content>not</Content></CharacterStyleRange></ParagraphStyleRange></Note>"#,
            r#"<Content>İkinci paragraf.</Content></CharacterStyleRange></ParagraphStyleRange></Story></Document>"#,
        );
        assert_eq!(
            icml_html(icml.as_bytes()).unwrap(),
            concat!(
                "<h2>Bölüm</h2>",
                r#"<p style="text-align: justify">İlk <em>vurgulu</em> paragraf.</p>"#,
                r#"<p style="text-align: justify">İkinci paragraf.</p>"#,
            )
        );
        assert!(icml_html(b"<html><body>metin</body></html>").is_err());
        assert!(icml_html(b"bu xml degil <<<").is_err());
    }
}
