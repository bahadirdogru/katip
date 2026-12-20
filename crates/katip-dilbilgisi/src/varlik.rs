//! Kişi, yer ve kurum adlarının tanınması (adlandırılmış varlık tanıma) ve
//! kitap boyunca birleştirilmiş bir ad dizini. Model: akdeniz27/bert-base-
//! turkish-cased-ner (MIT, BERTurk tabanlı; haber metniyle eğitilmiş, F1 0,96).
//!
//! Model kelime kelime tahmin yapar; edebî metinde tek tek tahminler
//! şaşabildiği için dizin kitap geneline bakarak derlenir: aynı ad için
//! türler oylanır, modelin kaçırdığı geçişler (aynı adın büyük harfle başka bir
//! yerde geçmesi) eklenir, birbirine çok benzeyen yazımlar işaretlenir.

use std::collections::HashMap;
use std::path::Path;

use crate::model::Etiketleyici;
use crate::parcala::Parcalayici;
use crate::siniflama::{en_olasi, kelime_olasiliklari, tr_kucuk, Konum};
use crate::{cumle_biter, kelimeler, ModelDosyasi, Utf16};

/// akdeniz27/bert-base-turkish-cased-ner (MIT); sürümü sabitlenmiştir.
pub const VARLIK_MODELI: ModelDosyasi = ModelDosyasi {
    ad: "bert-base-turkish-cased-ner.safetensors",
    url: "https://huggingface.co/akdeniz27/bert-base-turkish-cased-ner/resolve/99995f7d2be4b3a28c74f0d36ee97f8c04ee0571/model.safetensors",
    boyut: 440_156_076,
    sha256: "be2bc35fe98f7ff09534c58487ac1b526e040f23b644013a3e67f85f062c3711",
};

/// Etiketler: 0 O, 1 B-PER, 2 I-PER, 3 B-ORG, 4 I-ORG, 5 B-LOC, 6 I-LOC.
const SINIF: usize = 7;
const PENCERE: usize = 96;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VarlikTuru {
    Kisi,
    Kurum,
    Yer,
}

impl VarlikTuru {
    fn etiketten(s: usize) -> Option<(Self, bool)> {
        match s {
            1 => Some((Self::Kisi, true)),
            2 => Some((Self::Kisi, false)),
            3 => Some((Self::Kurum, true)),
            4 => Some((Self::Kurum, false)),
            5 => Some((Self::Yer, true)),
            6 => Some((Self::Yer, false)),
            _ => None,
        }
    }

    pub fn ad(self) -> &'static str {
        match self {
            Self::Kisi => "kisi",
            Self::Kurum => "kurum",
            Self::Yer => "yer",
        }
    }
}

/// Metinde bir ad geçişi.
#[derive(Debug, Clone, PartialEq)]
pub struct Varlik {
    /// Metindeki yeri, UTF-16 birimi olarak (ekleriyle: "Ali'nin").
    pub bas: usize,
    pub son: usize,
    /// Eksiz ad ("Ali", "Ahmet Paşa").
    pub ad: String,
    pub tur: VarlikTuru,
    pub guven: f32,
}

pub struct Varlikci {
    parcalayici: Parcalayici,
    model: Etiketleyici,
}

impl Varlikci {
    pub fn yukle(dosya: &Path) -> Result<Self, String> {
        Ok(Self {
            parcalayici: Parcalayici::new(),
            model: Etiketleyici::yukle(dosya, SINIF)
                .map_err(|e| format!("ad tanıma modeli açılamadı: {e}"))?,
        })
    }

    /// Metindeki adlar, metindeki sırayla.
    pub fn varliklar(&self, metin: &str) -> Result<Vec<Varlik>, String> {
        let hepsi = kelimeler(metin);
        let mut out = Vec::new();
        let mut utf16 = Utf16::new(metin);
        let mut bas = 0;
        for i in 0..hepsi.len() {
            if !cumle_biter(&hepsi[i], hepsi.get(i + 1)) {
                continue;
            }
            let cumle = &hepsi[bas..=i];
            bas = i + 1;
            let tamlar: Vec<&str> = cumle.iter().map(|k| k.tam.as_str()).collect();
            let olasilik =
                kelime_olasiliklari(&self.parcalayici, &self.model, &tamlar, Konum::Ilk, PENCERE)?;
            // Kelime etiketlerinden (BIO) ad aralıkları.
            let mut acik: Option<(usize, usize, VarlikTuru, f32)> = None;
            let mut kapat = |a: Option<(usize, usize, VarlikTuru, f32)>, out: &mut Vec<Varlik>| {
                if let Some((ilk, son, tur, guven)) = a {
                    let (b, s) = (cumle[ilk].bas, cumle[son].son);
                    if s <= b {
                        return;
                    }
                    let ad = eksiz(
                        &cumle[ilk..=son]
                            .iter()
                            .map(|k| k.cekirdek.as_str())
                            .collect::<Vec<_>>()
                            .join(" "),
                    );
                    if ad.chars().any(char::is_alphabetic) {
                        out.push(Varlik {
                            bas: utf16.cevir(b),
                            son: utf16.cevir(s),
                            ad,
                            tur,
                            guven: guven / (son - ilk + 1) as f32,
                        });
                    }
                }
            };
            for (j, o) in olasilik.iter().enumerate() {
                let etiket = o.as_deref().map(en_olasi).unwrap_or((0, 1.0));
                match VarlikTuru::etiketten(etiket.0) {
                    Some((tur, basta)) => {
                        let surer = !basta
                            && acik.is_some_and(|(_, son, t, _)| t == tur && son + 1 == j)
                            // Arada noktalama olan kelimeler aynı ada ait değildir.
                            && cumle[j - 1].sonu_temiz;
                        if surer {
                            let a = acik.as_mut().expect("açık ad");
                            a.1 = j;
                            a.3 += etiket.1;
                        } else {
                            kapat(acik.take(), &mut out);
                            acik = Some((j, j, tur, etiket.1));
                        }
                    }
                    None => kapat(acik.take(), &mut out),
                }
            }
            kapat(acik.take(), &mut out);
        }
        Ok(out)
    }
}

/// Adın ekini atar: "Ali'nin" → "Ali", "Ahmet Paşa'ya" → "Ahmet Paşa".
fn eksiz(ad: &str) -> String {
    let ad = ad.trim();
    match ad.rfind('\'') {
        Some(i) if i > 0 => ad[..i].to_owned(),
        _ => ad.to_owned(),
    }
}

/// Karşılaştırma anahtarı: küçük harf, şapkasız, Türkçe harfler ASCII'ye
/// indirgenmiş ("Çelebi" ve "Celebi" aynı anahtara düşer).
fn katlanmis(ad: &str) -> String {
    tr_kucuk(ad)
        .chars()
        .map(|c| match c {
            'â' | 'á' | 'à' => 'a',
            'î' | 'ı' | 'í' => 'i',
            'û' | 'ü' | 'ú' => 'u',
            'ô' | 'ö' => 'o',
            'ç' => 'c',
            'ğ' => 'g',
            'ş' => 's',
            c => c,
        })
        .filter(|c| c.is_alphanumeric() || *c == ' ')
        .collect()
}

/// Dizindeki bir ad.
#[derive(Debug, Clone, PartialEq)]
pub struct DizinKaydi {
    pub ad: String,
    pub tur: VarlikTuru,
    /// Geçişlerin yerleri (UTF-16), metindeki sırayla.
    pub gecisler: Vec<(usize, usize)>,
    /// Modelin bu ad için ortalama güveni.
    pub guven: f32,
    /// Aynı ad olabilecek başka yazımlar ("Muhsin Celebi" / "Muhsin Çelebi") ve
    /// adın parçası ya da bütünü olan adlar ("İsmail" / "Şah İsmail").
    pub benzer_yazimlar: Vec<String>,
}

/// En düşük ortalama güven; altındaki tek geçişli adlar dizine girmez.
const TEK_GECIS_GUVENI: f32 = 0.85;

/// Kitap boyunca ad dizini: aynı ada ait geçişler birleştirilir, tür oylanır,
/// modelin kaçırdığı geçişler eklenir. Sık geçen ad önce gelir.
pub fn dizin(metin: &str, varliklar: &[Varlik]) -> Vec<DizinKaydi> {
    struct Toplam {
        gecisler: Vec<(usize, usize)>,
        oylar: HashMap<VarlikTuru, f32>,
        guven: f32,
        sayi: usize,
    }
    let mut adlar: HashMap<String, Toplam> = HashMap::new();
    for v in varliklar {
        let t = adlar.entry(v.ad.clone()).or_insert_with(|| Toplam {
            gecisler: Vec::new(),
            oylar: HashMap::new(),
            guven: 0.0,
            sayi: 0,
        });
        t.gecisler.push((v.bas, v.son));
        *t.oylar.entry(v.tur).or_default() += v.guven;
        t.guven += v.guven;
        t.sayi += 1;
    }
    // Modelin kaçırdığı geçişler: tek kelimelik adın büyük harfle yazıldığı
    // başka yerler ("Ali", "Ali'ye"). Cümle başı da sayılır; ad zaten tanınmış.
    let tek: HashMap<&str, ()> = adlar
        .keys()
        .filter(|a| !a.contains(' ') && a.chars().next().is_some_and(char::is_uppercase))
        .map(|a| (a.as_str(), ()))
        .collect();
    if !tek.is_empty() {
        let mut utf16 = Utf16::new(metin);
        let mut ekler: Vec<(String, (usize, usize))> = Vec::new();
        for k in kelimeler(metin) {
            let ad = eksiz(&k.cekirdek);
            if tek.contains_key(ad.as_str()) {
                ekler.push((ad, (utf16.cevir(k.bas), utf16.cevir(k.son))));
            }
        }
        for (ad, yer) in ekler {
            let t = adlar.get_mut(&ad).expect("tanınmış ad");
            if !t.gecisler.contains(&yer) {
                t.gecisler.push(yer);
            }
        }
    }
    let mut out: Vec<DizinKaydi> = adlar
        .into_iter()
        .filter(|(_, t)| t.sayi > 1 || t.guven / t.sayi as f32 >= TEK_GECIS_GUVENI)
        .map(|(ad, mut t)| {
            t.gecisler.sort_unstable();
            let tur = t
                .oylar
                .iter()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map(|(t, _)| *t)
                .unwrap_or(VarlikTuru::Kisi);
            DizinKaydi {
                ad,
                tur,
                gecisler: t.gecisler,
                guven: t.guven / t.sayi as f32,
                benzer_yazimlar: Vec::new(),
            }
        })
        .collect();
    // Benzer yazımlar: katlanmış anahtarı aynı ya da tek harf farklı (uzun adlarda).
    let anahtarlar: Vec<String> = out.iter().map(|k| katlanmis(&k.ad)).collect();
    for i in 0..out.len() {
        let mut benzer: Vec<String> = Vec::new();
        for j in 0..out.len() {
            if i == j || out[i].tur != out[j].tur {
                continue;
            }
            let (a, b) = (&anahtarlar[i], &anahtarlar[j]);
            let yakin = a == b
                || (a.chars().count() >= 5 && b.chars().count() >= 5 && bir_harf_farkli(a, b))
                || parcasi(a, b)
                || parcasi(b, a);
            if yakin {
                benzer.push(out[j].ad.clone());
            }
        }
        benzer.sort();
        out[i].benzer_yazimlar = benzer;
    }
    out.sort_by(|a, b| {
        b.gecisler
            .len()
            .cmp(&a.gecisler.len())
            .then_with(|| a.ad.cmp(&b.ad))
    });
    out
}

/// `kisa` adı `uzun` adın bütün bir kelimesi mi? ("ismail" ⊂ "sah ismail")
fn parcasi(kisa: &str, uzun: &str) -> bool {
    kisa.chars().count() >= 3 && uzun.contains(' ') && uzun.split(' ').any(|k| k == kisa)
}

/// Tam olarak bir harf eklenmiş, silinmiş ya da değiştirilmiş mi?
fn bir_harf_farkli(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (kisa, uzun) = if a.len() <= b.len() {
        (&a, &b)
    } else {
        (&b, &a)
    };
    match uzun.len() - kisa.len() {
        0 => a.iter().zip(&b).filter(|(x, y)| x != y).count() == 1,
        1 => {
            let i = kisa
                .iter()
                .zip(uzun.iter())
                .take_while(|(x, y)| x == y)
                .count();
            kisa[i..] == uzun[i + 1..]
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ek_atilir_ve_katlanir() {
        assert_eq!(eksiz("Ali'nin"), "Ali");
        assert_eq!(eksiz("Ahmet Paşa'ya"), "Ahmet Paşa");
        assert_eq!(eksiz("İstanbul"), "İstanbul");
        assert_eq!(katlanmis("Muhsin Çelebi"), katlanmis("Muhsin Celebi"));
        assert_eq!(katlanmis("İZMİR"), "izmir");
        assert!(bir_harf_farkli("mehmet", "mehmed"));
        assert!(bir_harf_farkli("ahmet", "ahmett"));
        assert!(!bir_harf_farkli("ahmet", "ahmet"));
        assert!(!bir_harf_farkli("ahmet", "mehmet"));
        assert!(parcasi("ismail", "sah ismail"));
        assert!(!parcasi("ismail", "ismail"));
        assert!(!parcasi("ali", "aliye hanim"));
    }

    /// `yuzey` metinde geçtiği biçimdir ("Ali'ye"), `ad` eksiz hâli.
    fn v(bas: usize, yuzey: &str, tur: VarlikTuru, guven: f32) -> Varlik {
        let son = bas + yuzey.encode_utf16().count();
        Varlik {
            bas,
            son,
            ad: eksiz(yuzey),
            tur,
            guven,
        }
    }

    #[test]
    fn dizin_birlestirir_oylar_ve_ekler() {
        let metin = "Ali geldi. Ali'ye baktım. Sonra Ali gitti. Mehmed geldi. Mehmet de.";
        let vs = [
            v(0, "Ali", VarlikTuru::Kisi, 0.99),
            v(11, "Ali'ye", VarlikTuru::Yer, 0.6),
            v(43, "Mehmed", VarlikTuru::Kisi, 0.95),
            v(57, "Mehmet", VarlikTuru::Kisi, 0.95),
        ];
        let d = dizin(metin, &vs);
        let ali = d.iter().find(|k| k.ad == "Ali").unwrap();
        assert_eq!(ali.tur, VarlikTuru::Kisi);
        // "Sonra Ali gitti" modelce kaçırılmış ama dizine eklendi.
        assert_eq!(ali.gecisler.len(), 3);
        assert_eq!(&d[0].ad, "Ali");
        let mehmed = d.iter().find(|k| k.ad == "Mehmed").unwrap();
        assert_eq!(mehmed.benzer_yazimlar, ["Mehmet"]);
    }

    #[test]
    fn dusuk_guvenli_tek_gecis_dizine_girmez() {
        let d = dizin("Kapı açıldı.", &[v(0, "Kapı", VarlikTuru::Kisi, 0.5)]);
        assert!(d.is_empty());
    }

    #[test]
    fn gercek_model() {
        let Ok(yol) = std::env::var("KATIP_VARLIK_MODEL") else {
            return;
        };
        let v = Varlikci::yukle(Path::new(&yol)).unwrap();
        let metin = "Ahmet Paşa dün İstanbul'dan Ankara'ya geldi. Türkiye Büyük Millet Meclisi'nde konuştu.";
        let bulunan = v.varliklar(metin).unwrap();
        let ozet: Vec<(&str, VarlikTuru)> =
            bulunan.iter().map(|x| (x.ad.as_str(), x.tur)).collect();
        assert!(ozet.contains(&("Ahmet", VarlikTuru::Kisi)), "{ozet:?}");
        assert!(ozet.contains(&("İstanbul", VarlikTuru::Yer)), "{ozet:?}");
        assert!(ozet.contains(&("Ankara", VarlikTuru::Yer)), "{ozet:?}");
        // Aralık UTF-16 birimidir ve eki kapsar.
        let u: Vec<u16> = metin.encode_utf16().collect();
        let ist = bulunan.iter().find(|x| x.ad == "İstanbul").unwrap();
        assert_eq!(
            String::from_utf16(&u[ist.bas..ist.son]).unwrap(),
            "İstanbul'dan"
        );
    }
}
