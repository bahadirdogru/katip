//! Başka biçimlerdeki metni düzenleyiciye almak: Word (.docx), InDesign / InCopy (.icml),
//! PDF ve düz metin (.txt, .md). Katip'in dışa aktardığı her biçim geri alınabilir.
//! Çıktı, düzenleyicinin anladığı sade HTML'dir (başlık düzeyleri, paragraf, alıntı, hiza,
//! kalın, italik, altı ve üstü çizili, üst ve alt simge, yabancı söz, dipnot, satır sonu).
//! Görüntü, tablo düzeni ve sayfa yapısı alınmaz.
//! Taranmış PDF sayfaları ve görüntü dosyaları metin tanıma (`ocr` modülü) ile okunur.

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::sync::Arc;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use serde::Serialize;

use crate::ocr::{pdf_sayfa_sayisi, taranmis_sayfalar};

/// Bundan büyük dosyalar reddedilir.
pub(crate) const EN_BUYUK_DOSYA: u64 = 200 << 20;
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
    /// PDF'te metni olmayan (taranmış, metin tanıma gerektiren) sayfa sayısı; öteki türlerde 0.
    pub taranmis_sayfa: usize,
    /// Metin tanıma sonrası yapılan otomatik Türkçe düzeltme sayısı; metin tanıma dışında 0.
    pub duzeltme: usize,
}

/// Metin tanıma ile okunan görüntü dosyası uzantıları (küçük harfli).
pub(crate) const GORUNTU_UZANTILARI: &[&str] =
    &["png", "jpg", "jpeg", "tif", "tiff", "bmp", "webp"];

/// Boşluk dışı bundan az karakteri olan PDF sayfası metinsiz sayılır.
const METINSIZ_SAYFA_SINIRI: usize = 20;

/// Küçük harfli dosya uzantısı.
pub(crate) fn uzanti(yol: &Path) -> String {
    yol.extension()
        .and_then(|u| u.to_str())
        .unwrap_or("")
        .to_lowercase()
}

/// Uzantısız dosya adı (belgenin adı).
pub(crate) fn belge_adi(yol: &Path) -> String {
    yol.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("İçe aktarılan belge")
        .to_owned()
}

/// Dosyayı boyut sınırını denetleyerek okur.
pub(crate) fn dosya_oku(yol: &Path) -> Result<Vec<u8>, String> {
    let boyut = std::fs::metadata(yol)
        .map_err(|e| format!("dosya okunamadı: {e}"))?
        .len();
    if boyut > EN_BUYUK_DOSYA {
        return Err("Dosya çok büyük (200 MB'tan büyük).".into());
    }
    std::fs::read(yol).map_err(|e| format!("dosya okunamadı: {e}"))
}

/// HTML'deki paragraf ve başlık sayısı.
pub(crate) fn paragraf_say(html: &str) -> usize {
    html.matches("</p>").count() + html.matches("</h").count()
}

/// Dosyayı metin tanıma kullanmadan aktarır. PDF'in taranmış sayfaları `taranmis_sayfa`
/// ile bildirilir; sayfaların tümü taranmışsa boş sonuç döner (hata değil): arayüz o
/// zaman metin tanımayı önerir.
pub fn ice_aktar(yol: &Path) -> Result<IceAktarilan, String> {
    let uzanti = uzanti(yol);
    if GORUNTU_UZANTILARI.contains(&uzanti.as_str()) {
        return Err("Görüntü dosyaları metin tanıma ile içe aktarılır.".into());
    }
    let veri = Arc::new(dosya_oku(yol)?);
    let mut taranmis_sayfa = 0;
    let (html, not) = match uzanti.as_str() {
        "docx" => (docx_html(&veri)?, None),
        "icml" => (crate::icml_oku::icml_html(&veri)?, None),
        "pdf" => {
            let sayfalar = pdf_oku(&veri)?;
            taranmis_sayfa = sayfalar.iter().filter(|s| s.taranmis).count();
            let mut not = String::from(PDF_NOTU);
            if taranmis_sayfa > 0 && taranmis_sayfa < sayfalar.len() {
                not.push_str(&format!(
                    " {taranmis_sayfa} sayfada metin yok (taranmış olabilir); bu sayfalar metin tanıma ile okunabilir."
                ));
            }
            // Tümü taranmışsa kısa metin katmanı (tarayıcı damgası, sayfa numarası) alınmaz.
            let html = if taranmis_sayfa == sayfalar.len() {
                String::new()
            } else {
                pdf_html(&sayfalar)
            };
            (html, Some(not))
        }
        "txt" | "md" | "markdown" | "text" => (duz_metin_html(&tiresiz(&metin_coz(&veri))), None),
        "doc" => return Err("Eski Word biçimi (.doc) desteklenmiyor; dosyayı Word'de .docx olarak kaydedip yeniden deneyin.".into()),
        _ => return Err("Bu dosya türü desteklenmiyor; Word (.docx), InDesign (.icml), PDF, düz metin (.txt) ya da görüntü seçin.".into()),
    };
    let paragraf = paragraf_say(&html);
    if paragraf == 0 {
        if taranmis_sayfa > 0 {
            // Tümüyle taranmış PDF: metin tanıma gerekir.
            return Ok(IceAktarilan {
                html: String::new(),
                ad: belge_adi(yol),
                paragraf: 0,
                not: Some("Bu PDF'te okunabilir metin yok; taranmış bir görüntü olabilir. Metin tanıma ile okunabilir.".into()),
                taranmis_sayfa,
                duzeltme: 0,
            });
        }
        return Err("Dosyada metin bulunamadı.".into());
    }
    Ok(IceAktarilan {
        html,
        ad: belge_adi(yol),
        paragraf,
        not,
        taranmis_sayfa,
        duzeltme: 0,
    })
}

pub(crate) const PDF_NOTU: &str =
    "PDF'te paragraf ve satır bölmeleri tahminîdir; biçimlendirme alınmaz. Metni gözden geçirin.";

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

pub(crate) fn paragraflari_html(paragraflar: impl IntoIterator<Item = String>) -> String {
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

pub(crate) const PDF_PAROLALI: &str = "PDF parolalı; önce parolasını kaldırıp yeniden deneyin.";

/// PDF'in bir sayfası.
pub(crate) struct PdfSayfasi {
    /// Sayfanın kendi metni (boş ya da çok kısa olabilir)
    pub metin: String,
    /// Metni yok denecek kadar az ve üzerinde görüntü ya da çizim var: metin tanıma gerekir.
    pub taranmis: bool,
}

/// PDF'in sayfaları. Metni çıkarılamayan (parolalı değil) ama açılabilen PDF'in sayfaları
/// taranmış sayılır.
pub(crate) fn pdf_oku(veri: &Arc<Vec<u8>>) -> Result<Vec<PdfSayfasi>, String> {
    let (mut metinler, hata) = match pdf_sayfalari(veri) {
        Ok(m) => (m, None),
        Err(e) if e == PDF_PAROLALI => return Err(e),
        Err(e) => (Vec::new(), Some(e)),
    };
    let cikarilan = metinler.len();
    match pdf_sayfa_sayisi(veri) {
        // Metin çıkarıcı hata verdiği ilk sayfada durur; kalan sayfalar metinsiz sayılır.
        Ok(n) if n > cikarilan => metinler.resize(n, String::new()),
        Err(e) if cikarilan == 0 => {
            return Err(match hata {
                Some(h) if e != PDF_PAROLALI => h,
                _ => e,
            })
        }
        _ => {}
    }
    if metinler.is_empty() {
        return Err(hata.unwrap_or_else(|| "PDF'te sayfa bulunamadı.".into()));
    }
    let bakilacak: Vec<(usize, usize)> = metinler[..cikarilan]
        .iter()
        .enumerate()
        .filter(|(_, m)| metinsiz(m))
        .map(|(i, m)| (i, bosluk_disi(m)))
        .collect();
    let mut taranmis = vec![false; metinler.len()];
    taranmis[cikarilan..].fill(true);
    for (i, t) in taranmis_sayfalar(veri, &bakilacak) {
        taranmis[i] = t;
    }
    // Hiç metin yok, taranmış sayfa da seçilemedi: hepsi tanınmaya değer.
    if !taranmis.contains(&true) && !metinler.iter().any(|m| m.contains(char::is_alphabetic)) {
        taranmis.fill(true);
    }
    Ok(metinler
        .into_iter()
        .zip(taranmis)
        .map(|(metin, taranmis)| PdfSayfasi { metin, taranmis })
        .collect())
}

/// PDF'in sayfa sayfa metni (metinsiz sayfa boş ya da çok kısa olur).
fn pdf_sayfalari(veri: &[u8]) -> Result<Vec<String>, String> {
    // Bozuk PDF'lerde çözümleyici panikleyebilir; uygulamayı düşürmesin.
    let sonuc = std::panic::catch_unwind(|| pdf_extract::extract_text_from_mem_by_pages(veri));
    match sonuc {
        Ok(Ok(s)) => Ok(s),
        Ok(Err(e)) => {
            let e = e.to_string();
            Err(
                if e.to_lowercase().contains("encrypt") || e.contains("password") {
                    PDF_PAROLALI.into()
                } else {
                    format!("PDF okunamadı: {e}")
                },
            )
        }
        Err(_) => Err("PDF okunamadı (dosya bozuk ya da desteklenmeyen bir yapıda).".into()),
    }
}

/// Boşluk dışı karakter sayısı.
pub(crate) fn bosluk_disi(metin: &str) -> usize {
    metin.chars().filter(|c| !c.is_whitespace()).count()
}

/// Sayfada (boşluk dışı) yeterli metin yok; görüntü ya da çizim de varsa taranmıştır.
fn metinsiz(sayfa: &str) -> bool {
    bosluk_disi(sayfa) < METINSIZ_SAYFA_SINIRI
}

/// Sayfaların satırları (sayfa sonları boş satırdır) paragraflara toplanır. Kısa metinli
/// sayfalar (bölüm adı, "Son") da alınır.
fn pdf_html(sayfalar: &[PdfSayfasi]) -> String {
    let satirlar: Vec<String> = sayfalar
        .iter()
        .flat_map(|s| {
            s.metin
                .lines()
                .map(str::to_owned)
                .chain(std::iter::once(String::new()))
        })
        .collect();
    paragraflari_html(satir_paragraflari(&satirlar, false))
}

/// Sayfanın paragraflarını belgeye ekler. Önceki sayfanın son paragrafı cümle ortasında
/// bittiyse ve yeni sayfa konuşmayla başlamıyorsa ikisi tek paragraftır (sayfa sonunda
/// bölünmüş paragraf; tireyle bölünmüş kelime de birleştirilir). Birleşme olduysa yeni
/// sayfa metninin önceki paragrafta başladığı yeri (bayt) döner.
pub(crate) fn sayfa_ekle(paragraflar: &mut Vec<String>, yeni: Vec<String>) -> Option<usize> {
    let mut yeni = yeni.into_iter();
    let ilk = yeni.next()?;
    let mut yer = None;
    match paragraflar.last_mut() {
        Some(son) if !cumle_sonu(son) && !konusma_basi(&ilk, son) => {
            if son.ends_with('-')
                && son.chars().rev().nth(1).is_some_and(char::is_alphabetic)
                && ilk.chars().next().is_some_and(char::is_lowercase)
            {
                if tire_atilsin(&son[..son.len() - 1], &ilk) {
                    son.pop();
                }
            } else {
                son.push(' ');
            }
            yer = Some(son.len());
            son.push_str(&ilk);
        }
        _ => paragraflar.push(ilk),
    }
    paragraflar.extend(yeni);
    yer
}

/// Satır konuşmayla mı başlıyor: uzun tire, "- " ya da önceki cümle bitmişken hemen
/// ardından büyük harf ya da tırnak gelen kısa tire ("-Nereye?"; "-tahta geçer" değil).
fn konusma_basi(satir: &str, onceki: &str) -> bool {
    satir.starts_with(['—', '–'])
        || satir.starts_with("- ")
        || (satir.strip_prefix('-').is_some_and(|k| {
            k.starts_with(|c: char| c.is_uppercase() || matches!(c, '"' | '“' | '«'))
        }) && cumle_sonu(onceki))
}

/// Yalnızca sayfa numarası olan satır: "45", "— 45 —", "- 45 -".
fn sayfa_numarasi(satir: &str) -> bool {
    const TIRELER: [char; 3] = ['—', '–', '-'];
    let sayi = match satir
        .strip_prefix(TIRELER)
        .and_then(|k| k.strip_suffix(TIRELER))
    {
        Some(k) => k.trim_matches(|c: char| c.is_whitespace() || TIRELER.contains(&c)),
        None => satir,
    };
    (1..=4).contains(&sayi.len()) && sayi.chars().all(|c| c.is_ascii_digit())
}

fn cumle_sonu(s: &str) -> bool {
    s.trim_end()
        .ends_with(['.', '!', '?', '…', ':', '"', '”', '»', ')'])
}

/// Satır sonunda tireyle bölünmüş sözcüğün tiresi atılsın mı: birleşik biçim tanınıyorsa
/// ya da ilk parça tek başına geçersizse evet; yoksa ("İsmail-" + "i") tire korunur.
fn tire_atilsin(ilk: &str, ikinci: &str) -> bool {
    let harf = |c: char| c.is_alphabetic() || crate::dil::kesme_mi(c);
    let parca = &ilk[ilk
        .char_indices()
        .rev()
        .find(|&(_, c)| !harf(c))
        .map_or(0, |(i, c)| i + c.len_utf8())..];
    let devam: String = ikinci.chars().take_while(|&c| harf(c)).collect();
    if parca.is_empty() || devam.is_empty() {
        return true;
    }
    // Hecelemede ünsüz sonraki ünlüyle alt satıra geçer; tek başına kalan ünlü tamlama
    // ekidir ("Aşk-/ı Memnu").
    if matches!(devam.as_str(), "ı" | "i" | "u" | "ü")
        && !parca.ends_with(|c| "aeıioöuüâîû".contains(c))
    {
        return false;
    }
    use crate::ocr::{gecerli, gecerli_ya_da_duzeltilebilir};
    gecerli_ya_da_duzeltilebilir(&format!("{parca}{devam}")) || !gecerli(parca)
}

/// Satırları paragraflara toplar: boş satır paragraf biter; nokta ile biten ve sayfa
/// genişliğinden belirgin kısa satır paragrafı bitirir; tire ile başlayan satır (konuşma) yeni
/// paragraf açar; satır sonunda bölünmüş kelimeler birleştirilir; yalnızca sayı olan satırlar
/// (sayfa numarası) atılır. `ocr` açıksa (metin tanıma çıktısı) cümle bitiminden sonra
/// tırnakla başlayan satır da yeni paragraf açar; cümle ortasındaki boş satır (sütun ya da
/// açık kitapta sayfa geçişi), ardından küçük harf geliyorsa paragrafı bitirmez.
pub(crate) fn satir_paragraflari(satirlar: &[String], ocr: bool) -> Vec<String> {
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
    let mut bos_satir = false;
    let bitir = |p: &mut String, paragraflar: &mut Vec<String>| {
        if !p.trim().is_empty() {
            paragraflar.push(std::mem::take(p));
        }
        p.clear();
    };
    for satir in satirlar {
        let s = satir.trim();
        if s.is_empty() {
            bos_satir = true;
            continue;
        }
        if sayfa_numarasi(s) {
            continue;
        }
        let surer = ocr && !cumle_sonu(&p) && s.starts_with(char::is_lowercase);
        if (std::mem::take(&mut bos_satir) && !surer)
            || konusma_basi(s, &p)
            || (ocr && s.starts_with(['"', '“', '«']) && cumle_sonu(&p))
        {
            bitir(&mut p, &mut paragraflar);
        }
        if p.is_empty() {
            p.push_str(s);
        } else if p.ends_with('-')
            && p.chars().rev().nth(1).is_some_and(char::is_alphabetic)
            && s.chars().next().is_some_and(char::is_lowercase)
        {
            // Satır sonunda bölünmüş kelime: tire yalnızca kelimenin parçasıysa korunur.
            if tire_atilsin(&p[..p.len() - 1], s) {
                p.pop();
            }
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

/// `styles.xml`: biçem kimliği → paragraf biçemi (başlık düzeyi 1–6 ya da alıntı).
#[derive(Clone, Copy, PartialEq)]
enum Bicem {
    Baslik(u8),
    Alinti,
}

fn paragraf_bicemleri(xml: &[u8]) -> HashMap<String, Bicem> {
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
                    let bicem = match ad.as_str() {
                        "title" => Some(Bicem::Baslik(1)),
                        "subtitle" => Some(Bicem::Baslik(2)),
                        "quote" | "intense quote" => Some(Bicem::Alinti),
                        _ => ad.strip_prefix("heading ").map(|d| {
                            Bicem::Baslik(d.trim().parse::<u8>().unwrap_or(2).clamp(1, 6))
                        }),
                    };
                    if let Some(b) = bicem {
                        bicemler.insert(k.clone(), b);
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

/// Karakter biçimi. `dil` doluysa söz yabancı dildedir (italik ayrıca yazılmaz).
#[derive(Default, Clone, PartialEq)]
pub(crate) struct Bicim {
    pub kalin: bool,
    pub italik: bool,
    pub alti: bool,
    pub ustu: bool,
    pub ust_simge: bool,
    pub alt_simge: bool,
    pub dil: Option<String>,
}

impl Bicim {
    fn ac(&self, html: &mut String) {
        if let Some(dil) = &self.dil {
            html.push_str("<span class=\"yabanci\" lang=\"");
            html.push_str(&kacis(dil));
            html.push_str("\">");
        }
        if self.kalin {
            html.push_str("<strong>");
        }
        if self.italik && self.dil.is_none() {
            html.push_str("<em>");
        }
        if self.alti {
            html.push_str("<u>");
        }
        if self.ustu {
            html.push_str("<s>");
        }
        if self.ust_simge {
            html.push_str("<sup>");
        } else if self.alt_simge {
            html.push_str("<sub>");
        }
    }
    fn kapat(&self, html: &mut String) {
        if self.ust_simge {
            html.push_str("</sup>");
        } else if self.alt_simge {
            html.push_str("</sub>");
        }
        if self.ustu {
            html.push_str("</s>");
        }
        if self.alti {
            html.push_str("</u>");
        }
        if self.italik && self.dil.is_none() {
            html.push_str("</em>");
        }
        if self.kalin {
            html.push_str("</strong>");
        }
        if self.dil.is_some() {
            html.push_str("</span>");
        }
    }
}

/// Yabancı sözün dil kodu: "en-US" → "en"; Türkçe ve tanınmayan değerler `None`.
pub(crate) fn dil_kodu(deger: &str) -> Option<String> {
    let kod = deger.split(['-', '_']).next().unwrap_or("").to_lowercase();
    let gecerli = (2..=3).contains(&kod.len()) && kod.chars().all(|c| c.is_ascii_lowercase());
    (gecerli && kod != "tr").then_some(kod)
}

pub(crate) enum Icerik {
    Metin(String),
    SatirSonu,
    Dipnot(String),
}

#[derive(Default)]
pub(crate) struct Paragraf {
    /// Başlık düzeyi (1–6); `None` gövde paragrafıdır.
    pub duzey: Option<u8>,
    /// "center", "right" ya da "justify".
    pub hiza: Option<&'static str>,
    pub alinti: bool,
    pub parcalar: Vec<(Bicim, Icerik)>,
}

impl Paragraf {
    fn bos(&self) -> bool {
        self.parcalar.iter().all(|(_, i)| match i {
            Icerik::Metin(m) => m.trim().is_empty(),
            Icerik::SatirSonu => true,
            Icerik::Dipnot(_) => false,
        })
    }

    fn yaz(&self, html: &mut String) {
        let etiket = match self.duzey {
            Some(d) => ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(d.clamp(1, 6)) - 1],
            None => "p",
        };
        html.push('<');
        html.push_str(etiket);
        if let Some(hiza) = self.hiza {
            html.push_str(" style=\"text-align: ");
            html.push_str(hiza);
            html.push('"');
        }
        html.push('>');
        // Aynı biçimdeki ardışık parçalar tek etikette birleşir; başlıkta kalın, italik gibi
        // biçimler yazılmaz (yabancı söz işareti kalır).
        let mut onceki = Bicim::default();
        for (b, icerik) in &self.parcalar {
            let b = if etiket == "p" {
                b.clone()
            } else {
                Bicim {
                    dil: b.dil.clone(),
                    ..Bicim::default()
                }
            };
            if let Icerik::Dipnot(metin) = icerik {
                onceki.kapat(html);
                onceki = Bicim::default();
                html.push_str("<span data-dipnot role=\"doc-footnote\" class=\"dipnot\">");
                html.push_str(&kacis(metin.trim()));
                html.push_str("</span>");
                continue;
            }
            if b != onceki {
                onceki.kapat(html);
                b.ac(html);
                onceki = b;
            }
            match icerik {
                Icerik::Metin(m) => html.push_str(&kacis(m)),
                Icerik::SatirSonu => html.push_str("<br>"),
                Icerik::Dipnot(_) => {}
            }
        }
        onceki.kapat(html);
        html.push_str("</");
        html.push_str(etiket);
        html.push('>');
    }
}

/// Paragrafları düzenleyicinin HTML'ine çevirir; boş paragraflar atlanır, art arda gelen
/// alıntı paragrafları tek `<blockquote>` içinde toplanır.
pub(crate) fn paragraflar_html(paragraflar: &[Paragraf]) -> String {
    let mut html = String::new();
    let mut alintida = false;
    for p in paragraflar.iter().filter(|p| !p.bos()) {
        let alinti = p.alinti && p.duzey.is_none();
        if alinti != alintida {
            html.push_str(if alinti {
                "<blockquote>"
            } else {
                "</blockquote>"
            });
            alintida = alinti;
        }
        p.yaz(&mut html);
    }
    if alintida {
        html.push_str("</blockquote>");
    }
    html
}

/// `&amp;` gibi başvuruların karakteri.
pub(crate) fn basvuru_karakteri(r: &quick_xml::events::BytesRef) -> Option<char> {
    if r.is_char_ref() {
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
    }
}

/// Yazılırken eklenen yumuşak tireler (heceleme) metne alınmaz.
pub(crate) fn tiresiz(metin: &str) -> String {
    metin.chars().filter(|&c| c != '\u{AD}').collect()
}

/// `word/footnotes.xml`: dipnot kimliği → metin. Ayırıcı dipnotlar alınmaz.
fn dipnot_metinleri(xml: &[u8]) -> HashMap<String, String> {
    let mut dipnotlar = HashMap::new();
    let mut okuyucu = Reader::from_reader(xml);
    let mut tampon = Vec::new();
    let mut gecerli: Option<(String, String)> = None;
    let mut metinde = false;
    loop {
        match okuyucu.read_event_into(&mut tampon) {
            Ok(Event::Start(e)) => match e.name().as_ref() {
                "w:footnote" => {
                    gecerli = match (ozellik(&e, "w:type"), ozellik(&e, "w:id")) {
                        (None, Some(kimlik)) => Some((kimlik, String::new())),
                        (Some(tur), Some(kimlik)) if tur == "normal" => {
                            Some((kimlik, String::new()))
                        }
                        _ => None,
                    };
                }
                "w:p" => {
                    if let Some((_, metin)) = gecerli.as_mut() {
                        if !metin.is_empty() {
                            metin.push(' ');
                        }
                    }
                }
                "w:t" => metinde = true,
                _ => {}
            },
            Ok(Event::Empty(e)) if matches!(e.name().as_ref(), "w:tab" | "w:br") => {
                if let Some((_, metin)) = gecerli.as_mut() {
                    metin.push(' ');
                }
            }
            Ok(Event::End(e)) => match e.name().as_ref() {
                "w:footnote" => {
                    if let Some((kimlik, metin)) = gecerli.take() {
                        let metin = tiresiz(&metin)
                            .split_whitespace()
                            .collect::<Vec<_>>()
                            .join(" ");
                        dipnotlar.insert(kimlik, metin);
                    }
                }
                "w:t" => metinde = false,
                _ => {}
            },
            Ok(Event::Text(t)) if metinde => {
                if let Some((_, metin)) = gecerli.as_mut() {
                    metin.push_str(t.as_ref());
                }
            }
            Ok(Event::GeneralRef(r)) if metinde => {
                if let (Some((_, metin)), Some(ch)) = (gecerli.as_mut(), basvuru_karakteri(&r)) {
                    metin.push(ch);
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        tampon.clear();
    }
    dipnotlar
}

fn docx_html(veri: &[u8]) -> Result<String, String> {
    let mut arsiv = zip::ZipArchive::new(std::io::Cursor::new(veri))
        .map_err(|_| "Word dosyası açılamadı (bozuk ya da .docx değil).".to_owned())?;
    let belge = zip_oku(&mut arsiv, "word/document.xml")
        .ok_or("Word dosyasında belge bölümü bulunamadı.")?;
    let bicemler = zip_oku(&mut arsiv, "word/styles.xml")
        .map(|x| paragraf_bicemleri(&x))
        .unwrap_or_default();
    let dipnotlar = zip_oku(&mut arsiv, "word/footnotes.xml")
        .map(|x| dipnot_metinleri(&x))
        .unwrap_or_default();

    let mut okuyucu = Reader::from_reader(belge.as_slice());
    let mut tampon = Vec::new();
    let mut paragraflar: Vec<Paragraf> = Vec::new();
    let mut p: Option<Paragraf> = None;
    let mut bicim = Bicim::default();
    // Yabancı söz, Katip'in yazdığı gibi tanınır: italik + yazım denetimi kapalı (w:noProof).
    // Yalnızca w:lang'a bakılmaz; Word belgelerinde her çalışmada dil bilgisi bulunabilir.
    let mut denetimsiz = false;
    let mut dil: Option<String> = None;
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
                        if let (Some(p), Some(b)) = (
                            p.as_mut(),
                            ozellik(e, "w:val").and_then(|k| bicemler.get(&k).copied()),
                        ) {
                            match b {
                                // Paragrafın kendi anahat düzeyi biçeminkinden önce gelir.
                                Bicem::Baslik(d) => p.duzey = p.duzey.or(Some(d)),
                                Bicem::Alinti => p.alinti = true,
                            }
                        }
                    }
                    "w:outlineLvl" => {
                        if let (Some(p), Some(d)) = (
                            p.as_mut(),
                            ozellik(e, "w:val").and_then(|v| v.parse::<u8>().ok()),
                        ) {
                            if d < 9 {
                                p.duzey = Some((d + 1).min(6));
                            }
                        }
                    }
                    "w:jc" => {
                        if let Some(p) = p.as_mut() {
                            p.hiza = match ozellik(e, "w:val").as_deref() {
                                Some("center") => Some("center"),
                                Some("right" | "end") => Some("right"),
                                Some("both" | "distribute") => Some("justify"),
                                _ => None,
                            };
                        }
                    }
                    "w:r" if !bos => {
                        bicim = Bicim::default();
                        denetimsiz = false;
                        dil = None;
                    }
                    "w:rPr" if !bos => rpr = true,
                    "w:b" if rpr => bicim.kalin = acik_mi(e),
                    "w:i" if rpr => bicim.italik = acik_mi(e),
                    "w:u" if rpr => bicim.alti = acik_mi(e),
                    "w:strike" | "w:dstrike" if rpr => bicim.ustu = acik_mi(e),
                    "w:vertAlign" if rpr => {
                        let deger = ozellik(e, "w:val");
                        bicim.ust_simge = deger.as_deref() == Some("superscript");
                        bicim.alt_simge = deger.as_deref() == Some("subscript");
                    }
                    "w:noProof" if rpr => denetimsiz = acik_mi(e),
                    "w:lang" if rpr => {
                        dil = ozellik(e, "w:val")
                            .or_else(|| ozellik(e, "w:bidi"))
                            .and_then(|d| dil_kodu(&d));
                    }
                    "w:t" if !bos => metinde = true,
                    "w:tab" if !rpr => {
                        if let Some(p) = p.as_mut() {
                            p.parcalar.push((bicim.clone(), Icerik::Metin(" ".into())));
                        }
                    }
                    "w:br" | "w:cr" => {
                        if let Some(p) = p.as_mut() {
                            p.parcalar.push((bicim.clone(), Icerik::SatirSonu));
                        }
                    }
                    "w:footnoteReference" if silinmis == 0 => {
                        if let (Some(p), Some(metin)) = (
                            p.as_mut(),
                            ozellik(e, "w:id").and_then(|k| dipnotlar.get(&k)),
                        ) {
                            if !metin.is_empty() {
                                p.parcalar
                                    .push((Bicim::default(), Icerik::Dipnot(metin.clone())));
                            }
                        }
                    }
                    "w:del" if !bos => silinmis += 1,
                    _ => {}
                }
            }
            Event::End(ref e) => match e.name().as_ref() {
                "w:p" => {
                    if let Some(bitti) = p.take() {
                        paragraflar.push(bitti);
                    }
                }
                "w:rPr" => {
                    rpr = false;
                    if denetimsiz && bicim.italik {
                        bicim.dil = Some(dil.take().unwrap_or_else(|| "und".into()));
                    }
                }
                "w:t" => metinde = false,
                "w:del" => silinmis = silinmis.saturating_sub(1),
                _ => {}
            },
            Event::Text(ref t) if metinde && silinmis == 0 => {
                if let Some(p) = p.as_mut() {
                    p.parcalar
                        .push((bicim.clone(), Icerik::Metin(tiresiz(t.as_ref()))));
                }
            }
            Event::GeneralRef(ref r) if metinde && silinmis == 0 => {
                if let (Some(p), Some(ch)) = (p.as_mut(), basvuru_karakteri(r)) {
                    p.parcalar
                        .push((bicim.clone(), Icerik::Metin(ch.to_string())));
                }
            }
            Event::Eof => break,
            _ => {}
        }
        tampon.clear();
    }
    Ok(paragraflar_html(&paragraflar))
}

/// Sınamalar için: her sayfası tek bir gri tonlamalı JPEG görüntü olan (metinsiz, taranmış
/// gibi) PDF. `sayfalar`: (JPEG verisi, genişlik, yükseklik); sayfa 300 DPI'lık boyuttadır.
#[cfg(test)]
pub(crate) fn goruntulu_pdf(sayfalar: &[(&[u8], u32, u32)]) -> Vec<u8> {
    let mut pdf: Vec<u8> = b"%PDF-1.4\n".to_vec();
    let mut yerler = Vec::new();
    let n = sayfalar.len();
    // Nesneler: 1 katalog, 2 sayfa ağacı, her sayfa için (sayfa, içerik, görüntü).
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 3 + i * 3)).collect();
    let mut nesne = |pdf: &mut Vec<u8>, govde: &[u8]| {
        yerler.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", yerler.len()).as_bytes());
        pdf.extend_from_slice(govde);
        pdf.extend_from_slice(b"\nendobj\n");
    };
    nesne(&mut pdf, b"<< /Type /Catalog /Pages 2 0 R >>");
    nesne(
        &mut pdf,
        format!("<< /Type /Pages /Kids [{}] /Count {n} >>", kids.join(" ")).as_bytes(),
    );
    for (i, &(jpeg, g, y)) in sayfalar.iter().enumerate() {
        let (sg, sy) = (g as f32 * 72.0 / 300.0, y as f32 * 72.0 / 300.0);
        let (icerik, resim) = (4 + i * 3, 5 + i * 3);
        nesne(
            &mut pdf,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {sg} {sy}] /Resources << /XObject << /I {resim} 0 R >> >> /Contents {icerik} 0 R >>"
            )
            .as_bytes(),
        );
        let akis = format!("q {sg} 0 0 {sy} 0 0 cm /I Do Q");
        nesne(
            &mut pdf,
            format!("<< /Length {} >>\nstream\n{akis}\nendstream", akis.len()).as_bytes(),
        );
        let mut govde = format!(
            "<< /Type /XObject /Subtype /Image /Width {g} /Height {y} /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
            jpeg.len()
        )
        .into_bytes();
        govde.extend_from_slice(jpeg);
        govde.extend_from_slice(b"\nendstream");
        nesne(&mut pdf, &govde);
    }
    let xref = pdf.len();
    pdf.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", yerler.len() + 1).as_bytes(),
    );
    for y in &yerler {
        pdf.extend_from_slice(format!("{y:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            yerler.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

/// Sınamalar için: her sayfasında (gömülü olmayan Helvetica ile) verilen ASCII metin olan PDF.
#[cfg(test)]
pub(crate) fn metinli_pdf(sayfalar: &[&str]) -> Vec<u8> {
    let kids: Vec<String> = (0..sayfalar.len())
        .map(|i| format!("{} 0 R", 4 + i * 2))
        .collect();
    let mut nesneler = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            sayfalar.len()
        ),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_owned(),
    ];
    for (i, metin) in sayfalar.iter().enumerate() {
        nesneler.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F 3 0 R >> >> /Contents {} 0 R >>",
            5 + i * 2
        ));
        let akis = if metin.is_empty() {
            String::new()
        } else {
            format!("BT /F 12 Tf 72 700 Td ({metin}) Tj ET")
        };
        nesneler.push(format!(
            "<< /Length {} >>\nstream\n{akis}\nendstream",
            akis.len()
        ));
    }
    let mut pdf = String::from("%PDF-1.4\n");
    let mut xref = format!("xref\n0 {}\n0000000000 65535 f \n", nesneler.len() + 1);
    for (i, n) in nesneler.iter().enumerate() {
        xref += &format!("{:010} 00000 n \n", pdf.len());
        pdf += &format!("{} 0 obj\n{n}\nendobj\n", i + 1);
    }
    let yer = pdf.len();
    pdf += &format!(
        "{xref}trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{yer}\n%%EOF\n",
        nesneler.len() + 1
    );
    pdf.into_bytes()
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
        let p = satir_paragraflari(&satirlar, false);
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

    fn beyaz_jpeg() -> Vec<u8> {
        let mut jpeg = Vec::new();
        image::GrayImage::from_pixel(300, 400, image::Luma([255]))
            .write_to(
                &mut std::io::Cursor::new(&mut jpeg),
                image::ImageFormat::Jpeg,
            )
            .unwrap();
        jpeg
    }

    /// Tümüyle taranmış PDF artık hata değil: boş sonuç, bütün sayfalar taranmış.
    #[test]
    fn metinsiz_pdf_bos_doner() {
        let tmp = tempfile::tempdir().unwrap();
        let yol = tmp.path().join("Taranmış.pdf");
        let jpeg = beyaz_jpeg();
        std::fs::write(&yol, goruntulu_pdf(&[(jpeg.as_slice(), 300, 400); 3])).unwrap();
        let s = ice_aktar(&yol).unwrap();
        assert_eq!(s.html, "");
        assert_eq!((s.paragraf, s.taranmis_sayfa, s.duzeltme), (0, 3, 0));
        assert_eq!(s.ad, "Taranmış");
        assert!(s.not.unwrap().contains("Metin tanıma"));
    }

    #[test]
    fn goruntu_dosyasi_metin_tanimaya_yonlendirilir() {
        let tmp = tempfile::tempdir().unwrap();
        for ad in [
            "a.png", "b.JPG", "c.jpeg", "d.tif", "e.tiff", "f.bmp", "g.webp",
        ] {
            let yol = tmp.path().join(ad);
            std::fs::write(&yol, b"x").unwrap();
            assert_eq!(
                ice_aktar(&yol).unwrap_err(),
                "Görüntü dosyaları metin tanıma ile içe aktarılır."
            );
        }
    }

    /// Kısa metinli ve boş sayfalar taranmış sayılmaz; kısa metin (bölüm adı) kaybolmaz.
    #[test]
    fn kisa_metinli_sayfalar_alinir() {
        let tmp = tempfile::tempdir().unwrap();
        let yol = tmp.path().join("Kısa.pdf");
        let uzun = "Buyuk kubbeli serin salon bugun daha sakin daha golgeliydi.";
        let yaz = |sayfalar: &[&str]| std::fs::write(&yol, metinli_pdf(sayfalar)).unwrap();
        yaz(&["Birinci Kitap", uzun, "", "Son"]);
        let s = ice_aktar(&yol).unwrap();
        assert_eq!(
            s.html,
            format!("<p>Birinci Kitap</p><p>{uzun}</p><p>Son</p>")
        );
        assert_eq!((s.paragraf, s.taranmis_sayfa), (3, 0));
        yaz(&["Merhaba."]);
        assert_eq!(ice_aktar(&yol).unwrap().html, "<p>Merhaba.</p>");
        // Hiçbir şey bulunamadıysa bütün sayfalar tanınabilir.
        yaz(&["", ""]);
        let s = ice_aktar(&yol).unwrap();
        assert_eq!((s.paragraf, s.taranmis_sayfa), (0, 2));
    }

    #[test]
    fn sayfasiz_pdf_hata_verir() {
        let tmp = tempfile::tempdir().unwrap();
        let yol = tmp.path().join("Boş.pdf");
        std::fs::write(&yol, goruntulu_pdf(&[])).unwrap();
        assert!(ice_aktar(&yol).is_err());
    }

    /// Metin çıkarıcının okuyamadığı (MediaBox'sız) PDF metin tanımaya yönlendirilir.
    #[test]
    fn metni_cikarilamayan_pdf_taranmis_sayilir() {
        let tmp = tempfile::tempdir().unwrap();
        let yol = tmp.path().join("Bozuk.pdf");
        let jpeg = beyaz_jpeg();
        let mut pdf = goruntulu_pdf(&[(jpeg.as_slice(), 300, 400); 2]);
        for i in 0..pdf.len() {
            if pdf[i..].starts_with(b"/MediaBox") {
                pdf[i..i + 9].copy_from_slice(b"/MediaBax");
            }
        }
        assert!(pdf_sayfalari(&pdf).map_or(true, |m| m.is_empty()));
        std::fs::write(&yol, pdf).unwrap();
        let s = ice_aktar(&yol).unwrap();
        assert_eq!((s.paragraf, s.taranmis_sayfa), (0, 2));
    }

    #[test]
    fn kisa_tireli_konusma_ve_sayfa_numarasi() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let p = satir_paragraflari(
            &s(&[
                "-Nereye gidiyorsun böyle, diye sordu annesi ona pencereden bakarak.",
                "-Eve gidiyorum anne, dedi; artık bu işin sonuna geldik ve merak",
                "-tahta parçasını gösterdi- ediyorum ben de senin kadar onu.",
                "-Peki, dedi annesi.",
            ]),
            true,
        );
        assert_eq!(p.len(), 3, "{p:#?}");
        assert!(p[1].contains("merak -tahta"));
        for no in ["— 45 —", "- 45 -", "-45-", "45"] {
            let p = satir_paragraflari(&s(&["Yavaşça yürüdü", no, "ve köye vardı."]), true);
            assert_eq!(p, ["Yavaşça yürüdü ve köye vardı."]);
        }
        assert!(!sayfa_numarasi("— 45"));
        assert!(!sayfa_numarasi("— —"));
    }

    #[test]
    fn metin_tanimada_cumle_ortasindaki_bos_satir() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let satirlar = s(&[
            "Bunları kitap-",
            "",
            "larımızdan aldık.",
            "",
            "Sonra çıktık.",
        ]);
        assert_eq!(
            satir_paragraflari(&satirlar, true),
            ["Bunları kitaplarımızdan aldık.", "Sonra çıktık."]
        );
        assert_eq!(satir_paragraflari(&satirlar, false).len(), 3);
    }

    #[test]
    fn tamlama_tiresi_korunur() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        for (a, b, c) in [
            ("Aşk-", "ı Memnu", "Aşk-ı Memnu"),
            ("Kanun-", "i Esasî", "Kanun-i Esasî"),
        ] {
            assert_eq!(satir_paragraflari(&s(&[a, b]), true), [c]);
        }
    }

    #[test]
    fn metinsiz_sayfa_siniri() {
        assert!(metinsiz(""));
        assert!(metinsiz("  12 \n\n 13  "));
        assert!(metinsiz("ç ğ ı ö ş ü Ç Ğ İ Ö Ş Ü 1 2 3 4 5 6 7"));
        assert!(!metinsiz("Büyük kubbeli serin Dîvan"));
    }

    #[test]
    fn tireleme_akana_ile() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        // Birleşik biçim tanınıyor: tire atılır.
        let p = satir_paragraflari(&s(&["Bunları kitap-", "larımızdan aldık."]), true);
        assert_eq!(p, ["Bunları kitaplarımızdan aldık."]);
        // İlk parça da birleşik biçim de tanınmıyor: tire atılır.
        let p = satir_paragraflari(&s(&["bir qzxw-", "vbnm daha"]), true);
        assert_eq!(p, ["bir qzxwvbnm daha"]);
        // İlk parça tek başına geçerli, birleşik biçim tanınmıyor: tire korunur.
        let p = satir_paragraflari(
            &s(&["bir anda gören İsmail-", "i Safevî'ye gönderilecekti!"]),
            true,
        );
        assert_eq!(p, ["bir anda gören İsmail-i Safevî'ye gönderilecekti!"]);
        // Metin tanımada tırnakla başlayan satır, cümle bittiyse yeni paragraftır.
        let satirlar = s(&[
            "Sadrazam bu adamı hiç tanımıyordu, bir süre düşündü ve sordu:",
            "\"Kim gidecek?\" dedi, sonra kalkıp pencerenin önüne yürüdü ve",
            "dışarıya baktı; aklına yedi sene sonra gelecek olan takdirin",
            "\"Yavuz\" namındaki yaman sillesi geldi, uzun uzun düşündü.",
        ]);
        let p = satir_paragraflari(&satirlar, true);
        assert_eq!(p.len(), 2, "{p:#?}");
        assert!(p[1].starts_with("\"Kim gidecek?\"") && p[1].contains("takdirin \"Yavuz\""));
        // PDF metninde tırnak paragraf açmaz.
        assert_eq!(satir_paragraflari(&satirlar, false).len(), 1);
    }

    #[test]
    fn sayfa_sonunda_bolunen_paragraf() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let mut p = s(&["Birinci.", "Geçtiği yerlerde büyük babası"]);
        sayfa_ekle(&mut p, s(&["Cüneyd'in intikamını aldı.", "İkinci."]));
        assert_eq!(
            p,
            s(&[
                "Birinci.",
                "Geçtiği yerlerde büyük babası Cüneyd'in intikamını aldı.",
                "İkinci."
            ])
        );
        sayfa_ekle(&mut p, s(&["— Evet!"]));
        sayfa_ekle(&mut p, s(&["Yeni paragraf."]));
        assert_eq!(p.len(), 5);
        let mut p = s(&["Bunları kitap-"]);
        sayfa_ekle(&mut p, s(&["larımızdan aldık."]));
        assert_eq!(p, s(&["Bunları kitaplarımızdan aldık."]));
        let mut p = Vec::new();
        sayfa_ekle(&mut p, Vec::new());
        sayfa_ekle(&mut p, s(&["a"]));
        assert_eq!(p, s(&["a"]));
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
