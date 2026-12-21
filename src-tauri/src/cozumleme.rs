//! Kitap çözümlemesi için indirilebilir küçük modeller: kişi/yer tanıma (ad
//! dizini ve konuşma atfı), noktalama önerisi ve duygu tonu. Çıkarım
//! `katip-dilbilgisi` kitaplığındadır; burada model yaşam döngüsü, paragraf
//! önbelleği ve kitap geneli birleştirme vardır.
//!
//! Paragraf sonuçları metnin özetiyle önbelleğe alınır: kitap yeniden
//! tarandığında yalnızca değişen paragraflar modele gider.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash as _, Hasher as _};
use std::path::Path;
use std::sync::Mutex;

use katip_dilbilgisi::{
    Duygucu, ModelDosyasi, NoktalamaTuru, Noktalayici, Varlik, VarlikTuru, Varlikci, DUYGU_MODELI,
    NOKTALAMA_MODELI, VARLIK_MODELI,
};
use serde::Serialize;

use crate::dilbilgisi::{DilBilgisiBulgusu, YerelModel, YerelModelTuru};

impl YerelModelTuru for Varlikci {
    const DOSYA: &'static ModelDosyasi = &VARLIK_MODELI;
    const EKSIK: &'static str = "Kişi ve yer tanıma modeli kurulu değil; Ayarlar'dan indirin.";
    fn yukle(dosya: &Path) -> Result<Self, String> {
        Varlikci::yukle(dosya)
    }
}

impl YerelModelTuru for Noktalayici {
    const DOSYA: &'static ModelDosyasi = &NOKTALAMA_MODELI;
    const EKSIK: &'static str = "Noktalama modeli kurulu değil; Ayarlar'dan indirin.";
    fn yukle(dosya: &Path) -> Result<Self, String> {
        Noktalayici::yukle(dosya)
    }
}

impl YerelModelTuru for Duygucu {
    const DOSYA: &'static ModelDosyasi = &DUYGU_MODELI;
    const EKSIK: &'static str = "Duygu modeli kurulu değil; Ayarlar'dan indirin.";
    fn yukle(dosya: &Path) -> Result<Self, String> {
        Duygucu::yukle(dosya)
    }
}

pub type Noktalama = YerelModel<Noktalayici>;

/// Önbellekte en çok bu kadar paragraf tutulur (aşılınca boşaltılır).
const ONBELLEK_SINIRI: usize = 100_000;

fn ozet(metin: &str) -> u64 {
    let mut h = DefaultHasher::new();
    metin.hash(&mut h);
    h.finish()
}

/// Paragraf özetiyle sonuç önbelleği.
struct Onbellek<V>(Mutex<HashMap<u64, V>>);

impl<V: Clone> Onbellek<V> {
    fn new() -> Self {
        Self(Mutex::new(HashMap::new()))
    }

    fn al(&self, anahtar: u64) -> Option<V> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&anahtar)
            .cloned()
    }

    fn koy(&self, anahtar: u64, deger: V) {
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if m.len() >= ONBELLEK_SINIRI {
            m.clear();
        }
        m.insert(anahtar, deger);
    }

    fn temizle(&self) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

// ---------------------------------------------------------------------------
// Ad dizini ve konuşma atfı
// ---------------------------------------------------------------------------

pub struct Adlar {
    pub model: YerelModel<Varlikci>,
    onbellek: Onbellek<Vec<Varlik>>,
}

impl AsRef<YerelModel<Varlikci>> for Adlar {
    fn as_ref(&self) -> &YerelModel<Varlikci> {
        &self.model
    }
}

/// Bir adın bir paragraftaki geçişi (paragraf içi UTF-16 aralığı).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdGecisi {
    pub paragraf: usize,
    pub bas: usize,
    pub son: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdKaydi {
    pub ad: String,
    /// "kisi" | "yer" | "kurum"
    pub tur: &'static str,
    pub gecisler: Vec<AdGecisi>,
    pub guven: f32,
    pub benzer_yazimlar: Vec<String>,
    /// Bu kişiye atfedilen konuşma paragrafları (yalnızca kişiler).
    pub replikler: Vec<usize>,
    /// `replikler`den sırayla konuşma düzenine göre tahmin edilenler.
    pub tahmini_replikler: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdDizini {
    pub adlar: Vec<AdKaydi>,
    /// Konuşma (tireyle ya da tırnakla başlayan) paragraf sayısı.
    pub konusmalar: usize,
    /// Konuşmacısı bulunabilenler.
    pub atanan: usize,
}

impl Adlar {
    pub fn new(dizin: std::path::PathBuf) -> Self {
        Self {
            model: YerelModel::new(dizin),
            onbellek: Onbellek::new(),
        }
    }

    /// Önbellekte olmayan paragrafları modelden geçirir; işlenen sayısını döner.
    pub fn tara(&self, paragraflar: &[String]) -> Result<usize, String> {
        let eksik: Vec<&String> = paragraflar
            .iter()
            .filter(|p| self.onbellek.al(ozet(p)).is_none())
            .collect();
        if eksik.is_empty() {
            return Ok(0);
        }
        self.model.kullan(|v| {
            for p in &eksik {
                let bulunan = v.varliklar(p)?;
                self.onbellek.koy(ozet(p), bulunan);
            }
            Ok(eksik.len())
        })
    }

    pub fn sil(&self) -> Result<(), String> {
        self.onbellek.temizle();
        self.model.sil()
    }

    /// Kitap boyunca ad dizini. Önbellekte olmayan paragraflar önce taranır.
    pub fn dizin(&self, paragraflar: &[String]) -> Result<AdDizini, String> {
        self.tara(paragraflar)?;
        // Paragraflar satır sonuyla birleştirilir; geçişler bütün metne göre
        // kaydırılıp sonra paragraflara geri bölünür.
        let mut baslar = Vec::with_capacity(paragraflar.len());
        let mut hepsi = Vec::new();
        let mut yer = 0usize;
        for p in paragraflar {
            baslar.push(yer);
            for mut v in self.onbellek.al(ozet(p)).unwrap_or_default() {
                v.bas += yer;
                v.son += yer;
                hepsi.push(v);
            }
            yer += p.encode_utf16().count() + 1;
        }
        let metin = paragraflar.join("\n");
        let kayitlar = katip_dilbilgisi::dizin(&metin, &hepsi);
        let paragrafa = |bas: usize, son: usize| {
            let i = baslar.partition_point(|b| *b <= bas).saturating_sub(1);
            AdGecisi {
                paragraf: i,
                bas: bas - baslar[i],
                son: son - baslar[i],
            }
        };
        let mut adlar: Vec<AdKaydi> = kayitlar
            .into_iter()
            .map(|k| AdKaydi {
                tur: k.tur.ad(),
                gecisler: k.gecisler.iter().map(|&(b, s)| paragrafa(b, s)).collect(),
                ad: k.ad,
                guven: k.guven,
                benzer_yazimlar: k.benzer_yazimlar,
                replikler: Vec::new(),
                tahmini_replikler: 0,
            })
            .collect();
        let (konusmalar, atamalar) = konusmacilar(paragraflar, &adlar);
        let atanan = atamalar.iter().filter(|a| a.is_some()).count();
        for (p, a) in atamalar.into_iter().enumerate() {
            if let Some((i, tahmini)) = a {
                adlar[i].replikler.push(p);
                if tahmini {
                    adlar[i].tahmini_replikler += 1;
                }
            }
        }
        Ok(AdDizini {
            adlar,
            konusmalar,
            atanan,
        })
    }
}

/// Konuşma paragrafı mı? (Tireyle ya da tırnakla başlar.)
fn konusma_mi(p: &str) -> bool {
    let p = p.trim_start();
    p.starts_with(['—', '–', '"', '“', '«']) || p.starts_with("- ")
}

/// Konuşmayı bildiren fiiller: kısa olanlar tam biçimiyle, ötekiler köküyle.
const SOYLEME_TAM: &[&str] = &[
    "dedi", "dedim", "dedin", "dediler", "diye", "der", "derdi", "demiş", "derken",
];
const SOYLEME_KOK: &[&str] = &[
    "sordu",
    "söyle",
    "bağır",
    "haykır",
    "cevap",
    "karşılık",
    "mırıldan",
    "fısılda",
    "seslen",
    "yanıtla",
    "inledi",
    "kekele",
    "homurdan",
    "gürle",
];

fn soyleme_mi(kelime: &str) -> bool {
    let k = crate::dil::kucuk(kelime.trim_matches(|c: char| !c.is_alphanumeric()));
    SOYLEME_TAM.contains(&k.as_str()) || SOYLEME_KOK.iter().any(|s| k.starts_with(s))
}

/// Her paragrafın konuşmacısı: (adın dizindeki yeri, tahmin mi). Kurallar:
/// 1) Konuşma paragrafında bir söyleme fiilinin hemen ardından gelen kişi adı
///    ("— Gel, dedi Ahmet.", "— Gel, diye Ahmet bağırdı."). Fiilden önceki adlar
///    sayılmaz; çoğu zaman seslenmedir ("— Ahmet, gel! dedi.").
/// 2) Önceki paragraf iki noktayla biten bir anlatıysa, orada son geçen kişi
///    ("Ahmet sordu:" → sonraki satırın konuşmacısı Ahmet).
/// 3) Art arda konuşmalarda, önceki iki satırın konuşmacıları farklıysa sıra
///    değişir: konuşmacı iki satır öncekidir (tahmin).
fn konusmacilar(paragraflar: &[String], adlar: &[AdKaydi]) -> (usize, Vec<Option<(usize, bool)>>) {
    // Paragraf → (konum, kişi dizini) listesi.
    let mut kisiler: Vec<Vec<(usize, usize)>> = vec![Vec::new(); paragraflar.len()];
    for (i, k) in adlar.iter().enumerate() {
        if k.tur != VarlikTuru::Kisi.ad() {
            continue;
        }
        for g in &k.gecisler {
            kisiler[g.paragraf].push((g.bas, i));
        }
    }
    for v in &mut kisiler {
        v.sort_unstable();
    }
    let mut out: Vec<Option<(usize, bool)>> = vec![None; paragraflar.len()];
    let mut konusmalar = 0;
    for (p, metin) in paragraflar.iter().enumerate() {
        if !konusma_mi(metin) {
            continue;
        }
        konusmalar += 1;
        // 1) Söyleme fiilinden hemen sonra gelen ad: fiil ile ad arasında en çok
        // bir kelime olabilir ve noktalama olmamalı ("dedi, senden …" konuşmanın
        // sürdüğünü gösterir).
        let mut yer = 0usize;
        let mut kelimeler: Vec<(usize, &str)> = Vec::new();
        for parca in metin.split(char::is_whitespace) {
            if !parca.is_empty() {
                kelimeler.push((yer, parca));
            }
            yer += parca.encode_utf16().count() + 1;
        }
        let bulunan = kelimeler.iter().enumerate().find_map(|(j, (_, k))| {
            if !soyleme_mi(k) || k.ends_with(|c: char| !c.is_alphanumeric()) {
                return None;
            }
            kelimeler[j + 1..]
                .iter()
                .take(2)
                .enumerate()
                .find_map(|(n, (b, s))| {
                    let ad = kisiler[p].iter().find(|(x, _)| x == b).map(|(_, i)| *i);
                    // İlk kelime ad değilse ve noktalamayla bitiyorsa ikinciye geçilmez.
                    if ad.is_none() && n == 0 && s.ends_with(|c: char| !c.is_alphanumeric()) {
                        return Some(None);
                    }
                    ad.map(Some)
                })?
        });
        if let Some(i) = bulunan {
            out[p] = Some((i, false));
            continue;
        }
        // 2) İki noktayla biten anlatıdan sonra.
        if p > 0 && !konusma_mi(&paragraflar[p - 1]) && paragraflar[p - 1].trim_end().ends_with(':')
        {
            if let Some((_, i)) = kisiler[p - 1].last() {
                out[p] = Some((*i, false));
                continue;
            }
        }
        // 3) Sıra değişimi.
        if p >= 2 && konusma_mi(&paragraflar[p - 1]) && konusma_mi(&paragraflar[p - 2]) {
            if let (Some((a, _)), Some((b, _))) = (out[p - 1], out[p - 2]) {
                if a != b {
                    out[p] = Some((b, true));
                }
            }
        }
    }
    (konusmalar, out)
}

// ---------------------------------------------------------------------------
// Noktalama ve duygu
// ---------------------------------------------------------------------------

impl Noktalama {
    /// Her metnin (paragrafın) önerileri, dil bilgisi bulgusu biçiminde.
    pub fn denetle(&self, metinler: &[String]) -> Result<Vec<Vec<DilBilgisiBulgusu>>, String> {
        self.kullan(|n| {
            metinler
                .iter()
                .map(|metin| {
                    Ok(n.denetle(metin)?
                        .into_iter()
                        // Model "ve"den önce, şart ekinden sonra da virgül önerebilir.
                        .filter(|o| {
                            o.tur != NoktalamaTuru::Virgul
                                || !crate::dil::virgul_konmaz(metin, o.son)
                        })
                        .map(|o| DilBilgisiBulgusu {
                            bas: o.bas,
                            son: o.son,
                            asil: o.asil,
                            oneri: o.oneri,
                            aciklama: o.tur.aciklama(),
                        })
                        .collect())
                })
                .collect()
        })
    }
}

pub struct Duygu {
    pub model: YerelModel<Duygucu>,
    onbellek: Onbellek<Option<f32>>,
}

impl AsRef<YerelModel<Duygucu>> for Duygu {
    fn as_ref(&self) -> &YerelModel<Duygucu> {
        &self.model
    }
}

impl Duygu {
    pub fn new(dizin: std::path::PathBuf) -> Self {
        Self {
            model: YerelModel::new(dizin),
            onbellek: Onbellek::new(),
        }
    }

    /// Paragrafların tonu (-1 … +1); kelimesi olmayanlarda `None`.
    pub fn tara(&self, paragraflar: &[String]) -> Result<Vec<Option<f32>>, String> {
        let mut out: Vec<Option<Option<f32>>> = paragraflar
            .iter()
            .map(|p| self.onbellek.al(ozet(p)))
            .collect();
        if out.iter().any(Option::is_none) {
            self.model.kullan(|d| {
                for (p, o) in paragraflar.iter().zip(out.iter_mut()) {
                    if o.is_none() {
                        let ton = d.ton(p)?;
                        self.onbellek.koy(ozet(p), ton);
                        *o = Some(ton);
                    }
                }
                Ok(())
            })?;
        }
        Ok(out.into_iter().map(Option::flatten).collect())
    }

    pub fn sil(&self) -> Result<(), String> {
        self.onbellek.temizle();
        self.model.sil()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kayit(ad: &str, gecisler: &[(usize, usize)]) -> AdKaydi {
        AdKaydi {
            ad: ad.into(),
            tur: "kisi",
            gecisler: gecisler
                .iter()
                .map(|&(paragraf, bas)| AdGecisi {
                    paragraf,
                    bas,
                    son: bas + ad.encode_utf16().count(),
                })
                .collect(),
            guven: 1.0,
            benzer_yazimlar: Vec::new(),
            replikler: Vec::new(),
            tahmini_replikler: 0,
        }
    }

    #[test]
    fn konusmaci_kurallari() {
        let p: Vec<String> = [
            "Ahmet kapıyı açtı ve sordu:", // 0 anlatı, ':' ile biter
            "— Kim var orada?",            // 1 → Ahmet (kural 2)
            "— Benim, dedi Mehmet.",       // 2 → Mehmet (kural 1)
            "— Ne istiyorsun?",            // 3 → Ahmet (kural 3, tahmin)
            "— Ahmet, gel buraya! dedi.",  // 4 seslenme sayılmaz; sıra Mehmet’te (tahmin)
            "Mehmet sustu.",               // 5 anlatı
        ]
        .map(String::from)
        .to_vec();
        let adlar = [
            kayit("Ahmet", &[(0, 0), (4, 2)]),
            kayit("Mehmet", &[(2, 14), (5, 0)]),
        ];
        let (konusma, a) = konusmacilar(&p, &adlar);
        assert_eq!(konusma, 4);
        assert_eq!(
            a,
            [
                None,
                Some((0, false)),
                Some((1, false)),
                Some((0, true)),
                Some((1, true)),
                None
            ]
        );
    }

    #[test]
    fn suren_konusmadaki_ad_atanmaz() {
        let p: Vec<String> = [
            "— Pekâlâ, dedi, senden istediğim şu: Hüsmen'in köpeği.",
            "— Gel, diye Ahmet bağırdı.",
        ]
        .map(String::from)
        .to_vec();
        let hus = "— Pekâlâ, dedi, senden istediğim şu: "
            .encode_utf16()
            .count();
        let adlar = [
            kayit("Hüsmen", &[(0, hus)]),
            kayit("Ahmet", &[(1, "— Gel, diye ".encode_utf16().count())]),
        ];
        let (_, a) = konusmacilar(&p, &adlar);
        assert_eq!(a, [None, Some((1, false))]);
    }

    #[test]
    fn konusma_ve_fiil() {
        assert!(konusma_mi("  — Gel."));
        assert!(konusma_mi("“Gel” dedi."));
        assert!(!konusma_mi("Geldi."));
        assert!(soyleme_mi("dedi."));
        assert!(soyleme_mi("Sordu:"));
        assert!(soyleme_mi("bağırdı,"));
        assert!(!soyleme_mi("geldi"));
    }

    /// `KATIP_VARLIK_DIZINI` (modelin bulunduğu dizin) ve `KATIP_DIZIN_METNI`
    /// (satır başına bir paragraf) verilirse dizini ve konuşmacıları yazar.
    #[test]
    fn gercek_dizin() {
        let (Ok(dizin), Ok(metin)) = (
            std::env::var("KATIP_VARLIK_DIZINI"),
            std::env::var("KATIP_DIZIN_METNI"),
        ) else {
            return;
        };
        let adlar = Adlar::new(dizin.into());
        let p: Vec<String> = std::fs::read_to_string(metin)
            .unwrap()
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(String::from)
            .collect();
        let d = adlar.dizin(&p).unwrap();
        println!("konuşma {} / atanan {}", d.konusmalar, d.atanan);
        for k in &d.adlar {
            println!(
                "{:5} {:3} geçiş {:3} replik ({} tahmin) {} {:?}",
                k.tur,
                k.gecisler.len(),
                k.replikler.len(),
                k.tahmini_replikler,
                k.ad,
                k.benzer_yazimlar
            );
        }
        for (i, para) in p.iter().enumerate() {
            if konusma_mi(para) {
                let kim = d
                    .adlar
                    .iter()
                    .find(|k| k.replikler.contains(&i))
                    .map_or("?", |k| k.ad.as_str());
                println!("  [{kim}] {}", para.chars().take(70).collect::<String>());
            }
        }
        // İkinci çağrı önbellekten gelir.
        let t = std::time::Instant::now();
        adlar.dizin(&p).unwrap();
        assert!(t.elapsed() < std::time::Duration::from_secs(1));
    }
}
