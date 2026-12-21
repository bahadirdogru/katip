//! Üslup çözümlemesi: cümleler, okunabilirlik, kelime çeşitliliği, edilgen
//! yüklemler, cümle ritmi, art arda aynı zamanla biten ya da aynı kelimeyle
//! başlayan cümleler, sık kullanılan bağlaç/dolgu kelimeleri ve yakın
//! tekrarlar. Konumlar arayüz için UTF-16 birimiyle verilir.

use std::collections::{HashMap, HashSet};

use akana_core::{PrimaryPos, SecondaryPos, SentenceSegmenter};
use serde::Serialize;

use super::cozumle::ayristir;
use super::etiket::{tur_adi, TUR_BILINMIYOR};
use super::{cok_uzun, kesme_mi, kucuk, motor};

/// Türkçede ortalama sessiz okuma hızı (kelime/dakika; IReST ölçümü).
const OKUMA_HIZI: f64 = 166.0;
/// Çeşitlilik bu uzunluktaki pencerelerde ölçülür; metnin uzunluğundan etkilenmez.
const CESITLILIK_PENCERESI: usize = 100;
/// Aynı kökün "yakın" sayıldığı en büyük kelime uzaklığı.
const YAKIN: usize = 25;
const EN_COK_TEKRAR: usize = 40;
const EN_COK_ZOR: usize = 10;
const EN_COK_AYNI_EK: usize = 5;
const EN_COK_UZUNLUK: usize = 300;
const EN_UZUN_ALINTI: usize = 160;
/// Art arda aynı kelimeyle başlayan en az cümle sayısı.
const EN_AZ_AYNI_BASLANGIC: usize = 3;
const EN_COK_AYNI_BASLANGIC: usize = 10;
/// Dolgu kelimesi sıklığı bundan kısa metinde ölçülmez.
const DOLGU_EN_AZ_KELIME: usize = 300;
/// Uyarı için en az geçiş; kısa metinde iki üç geçiş sıklığı şişirir.
const DOLGU_EN_AZ_GECIS: usize = 5;
/// Bağlaç ve dolgu kelimeleri ile binde sıklık eşikleri. Eşikler genel
/// kullanımın (sözlükteki yazılı derlem ve alt yazı sıklıkları: ve ≈ 31 / 13,
/// bir ≈ 36 / 30, gibi ≈ 5, ki ≈ 3, çok ≈ 6 / 8, artık ≈ 1,5, sonra ≈ 4,5 / 2,5,
/// şey ≈ 2 / 6, sanki ≈ 0,5, hemen ≈ 1) iki üç katıdır; Pembe İncili Kaftan ve
/// sekiz Ömer Seyfettin hikâyesinde yalnızca belirgin aşırılıklarda uyarır.
const DOLGU_KELIMELERI: &[(&str, f64)] = &[
    ("ve", 40.0),
    ("ki", 9.0),
    ("bir", 50.0),
    ("gibi", 15.0),
    ("çok", 15.0),
    ("artık", 5.0),
    ("sonra", 12.0),
    ("şey", 12.0),
    ("sanki", 3.0),
    ("hemen", 5.0),
];
/// Tekrarı rahatsız etmeyen, her metinde sık geçen fiiller.
const SIK_FIILLER: &[&str] = &["olmak", "etmek", "demek", "yapmak"];

/// Metinde [bas, son) aralığı, UTF-16 birimiyle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Aralik {
    pub bas: usize,
    pub son: usize,
}

/// Bayt konumlarını UTF-16 konumlarına çevirir.
pub(crate) struct Konumlar(Vec<u32>);

impl Konumlar {
    pub(crate) fn yeni(metin: &str) -> Self {
        let mut v = Vec::with_capacity(metin.len() + 1);
        let mut n = 0u32;
        for c in metin.chars() {
            v.resize(v.len() + c.len_utf8(), n);
            n += c.len_utf16() as u32;
        }
        v.push(n);
        Self(v)
    }

    pub(crate) fn aralik(&self, bas: usize, son: usize) -> Aralik {
        Aralik {
            bas: self.0[bas] as usize,
            son: self.0[son] as usize,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Okunabilirlik {
    /// Ateşman (1997) puanı, 0–100; büyük olan kolaydır.
    pub puan: f64,
    pub duzey: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct ZorCumle {
    pub aralik: Aralik,
    pub metin: String,
    pub kelime: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct AyniEk {
    /// Cümlelerin bittiği zaman ("görülen geçmiş zaman").
    pub zaman: String,
    /// Art arda gelen cümle sayısı.
    pub adet: usize,
    pub aralik: Aralik,
}

/// Art arda aynı kelimeyle başlayan cümleler.
#[derive(Debug, Clone, Serialize)]
pub struct AyniBaslangic {
    /// Küçük harfle.
    pub kelime: String,
    pub adet: usize,
    /// İlk cümlenin başından son cümlenin sonuna.
    pub aralik: Aralik,
    /// Her cümlenin ilk kelimesi.
    pub gecisler: Vec<Aralik>,
}

/// Eşiği aşan sıklıkta kullanılan bağlaç ya da dolgu kelimesi.
#[derive(Debug, Clone, Serialize)]
pub struct DolguKelime {
    pub kelime: String,
    pub adet: usize,
    /// 1000 kelimede geçiş.
    pub binde: f64,
    pub esik: f64,
    pub gecisler: Vec<Aralik>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TekrarGecisi {
    pub aralik: Aralik,
    pub metin: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct YakinTekrar {
    pub kok: String,
    pub tur: &'static str,
    pub gecisler: Vec<TekrarGecisi>,
}

/// Bir bölümün ya da metnin karşılaştırılabilir ölçüleri.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BolumOlcumu {
    pub kelime: usize,
    pub cumle: usize,
    /// Cümle başına kelime.
    pub ortalama_cumle: f64,
    pub okunabilirlik: Option<Okunabilirlik>,
    /// 100 kelimelik pencerelerde farklı kök yüzdesi; kısa metinde yok.
    pub cesitlilik: Option<f64>,
    /// Yüklemi edilgen cümlelerin yüzdesi.
    pub edilgen: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Uslup {
    pub olcum: BolumOlcumu,
    /// Tahminî okuma süresi (saniye).
    pub okuma_suresi: usize,
    pub zor_cumleler: Vec<ZorCumle>,
    pub edilgen_cumleler: Vec<ZorCumle>,
    /// Cümlelerin kelime sayıları, metindeki sırayla (ilk 300).
    pub uzunluklar: Vec<usize>,
    /// "tekdüze" | "dengeli" | "değişken"; beş cümleden az metinde yok.
    pub ritim: Option<&'static str>,
    pub ayni_ekler: Vec<AyniEk>,
    /// Art arda en az üç cümle aynı kelimeyle başlıyorsa.
    pub ayni_baslangiclar: Vec<AyniBaslangic>,
    /// Eşiği aşan bağlaç ve dolgu kelimeleri; 300 kelimeden kısa metinde boş.
    pub dolgu_kelimeler: Vec<DolguKelime>,
    pub tekrarlar: Vec<YakinTekrar>,
}

/// Kelimenin en olası çözümünün özeti.
#[derive(Debug, Clone)]
pub(super) struct Ilk {
    pub(super) kok: String,
    pub(super) tur: &'static str,
    /// Tekrarı ve çeşitliliği ölçülen türlerden mi (ad, sıfat, zarf, fiil)?
    pub(super) icerik: bool,
    pub(super) fiil: bool,
    pub(super) edilgen: bool,
    pub(super) zaman: String,
}

fn ilk_cozum(kelime: &str) -> Ilk {
    let bilinmeyen = || Ilk {
        kok: kucuk(kelime),
        tur: TUR_BILINMIYOR,
        icerik: false,
        fiil: false,
        edilgen: false,
        zaman: String::new(),
    };
    if cok_uzun(kelime) {
        return bilinmeyen();
    }
    let cozumler = motor().analyze(kelime);
    let Some(p) = cozumler.first() else {
        return bilinmeyen();
    };
    let (_, ekler) = ayristir(&p.analysis);
    let zaman: Vec<&str> = ekler
        .iter()
        .filter(|e| {
            matches!(
                e.etiket.as_str(),
                "Past" | "Narr" | "Prog1" | "Prog2" | "Aor" | "Fut" | "Neces"
            )
        })
        .map(|e| e.aciklama.as_str())
        .collect();
    // "yolculuk" yol'un tekrarı değildir: türemiş kelime kendi gövdesiyle sayılır.
    let kok = super::istatistik::turemis_govdeler(&p.analysis)
        .pop()
        .unwrap_or_else(|| p.display_lemma().to_owned());
    // Yansımadan türeyen fiillerde -n edilgen değildir ("mırıldanmak").
    let yansima = ["ldamak", "ldemek", "rdamak", "rdemek"]
        .iter()
        .any(|s| p.display_lemma().ends_with(s));
    Ilk {
        kok,
        tur: tur_adi(p.primary_pos, p.secondary_pos),
        icerik: matches!(
            p.primary_pos,
            PrimaryPos::Noun | PrimaryPos::Adj | PrimaryPos::Adv | PrimaryPos::Verb
        ) && !matches!(
            p.secondary_pos,
            SecondaryPos::ProperNoun | SecondaryPos::Abbreviation
        ),
        fiil: p.primary_pos == PrimaryPos::Verb,
        edilgen: !yansima && ekler.iter().any(|e| e.etiket == "Pass"),
        zaman: zaman.join(" + "),
    }
}

pub(super) struct Sozcuk<'a> {
    pub(super) metin: &'a str,
    pub(super) bas: usize,
    pub(super) cozum: usize,
}

pub(super) struct Cumle {
    pub(super) bas: usize,
    pub(super) son: usize,
    /// `sozcukler` içindeki aralık.
    pub(super) ilk: usize,
    pub(super) bit: usize,
    pub(super) hece: usize,
    pub(super) paragraf: usize,
}

pub(super) struct Belge<'a> {
    pub(super) metin: &'a str,
    pub(super) sozcukler: Vec<Sozcuk<'a>>,
    pub(super) cozumler: Vec<Ilk>,
    pub(super) cumleler: Vec<Cumle>,
}

fn unlu_mu(c: char) -> bool {
    "aâeıiîoöuûüAÂEIİÎOÖUÛÜ".contains(c)
}

/// Cümle sonu noktalaması olmayan kısa satır: başlık ya da liste ögesi.
pub(super) fn baslik_gibi(satir: &str, kelime: usize) -> bool {
    kelime <= 8
        && !satir
            .trim_end()
            .ends_with(['.', '!', '?', '…', ':', '"', '”', '»'])
}

pub(super) fn incele(metin: &str) -> Belge<'_> {
    let mut b = Belge {
        metin,
        sozcukler: Vec::new(),
        cozumler: Vec::new(),
        cumleler: Vec::new(),
    };
    let mut basliklar = Vec::new();
    let mut sira: HashMap<&str, usize> = HashMap::new();
    let mut satir_basi = 0;
    for (paragraf, satir) in metin.split('\n').enumerate() {
        for c in SentenceSegmenter::segment(satir) {
            let ilk = b.sozcukler.len();
            let mut hece = 0;
            for kelime in super::sayim::kelimeler(c.text) {
                let cozum = *sira.entry(kelime).or_insert_with(|| {
                    let duz: String = kelime
                        .chars()
                        .map(|c| if kesme_mi(c) { '\'' } else { c })
                        .collect();
                    b.cozumler.push(ilk_cozum(&duz));
                    b.cozumler.len() - 1
                });
                hece += kelime.chars().filter(|&c| unlu_mu(c)).count().max(1);
                b.sozcukler.push(Sozcuk {
                    metin: kelime,
                    bas: kelime.as_ptr() as usize - metin.as_ptr() as usize,
                    cozum,
                });
            }
            let bit = b.sozcukler.len();
            if bit == ilk {
                continue;
            }
            let bas = satir_basi + c.start;
            let cumle = Cumle {
                bas,
                son: bas + c.text.trim_end().len(),
                ilk,
                bit,
                hece,
                paragraf,
            };
            if baslik_gibi(satir, bit - ilk) {
                basliklar.push(cumle);
            } else {
                b.cumleler.push(cumle);
            }
        }
        satir_basi += satir.len() + 1;
    }
    // Hiç noktalama yoksa (ör. tek satırlık not) satırlar cümle sayılır.
    if b.cumleler.is_empty() {
        b.cumleler = basliklar;
    }
    b
}

fn atesman(hece: usize, kelime: usize, cumle: usize) -> f64 {
    198.825 - 40.175 * (hece as f64 / kelime as f64) - 2.610 * (kelime as f64 / cumle as f64)
}

fn duzey(puan: f64) -> &'static str {
    match puan {
        p if p >= 90.0 => "çok kolay",
        p if p >= 70.0 => "kolay",
        p if p >= 50.0 => "orta",
        p if p >= 30.0 => "zor",
        _ => "çok zor",
    }
}

pub(super) fn yuvarla(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

impl Belge<'_> {
    fn cozum(&self, i: usize) -> &Ilk {
        &self.cozumler[self.sozcukler[i].cozum]
    }

    fn yuklemi_edilgen(&self, c: &Cumle) -> bool {
        let y = self.cozum(c.bit - 1);
        y.fiil && y.edilgen
    }

    /// Kayan pencerelerde farklı kök yüzdesinin ortalaması (MATTR).
    fn cesitlilik(&self) -> Option<f64> {
        let n = self.sozcukler.len();
        if n < CESITLILIK_PENCERESI {
            return None;
        }
        let mut adet: HashMap<&str, usize> = HashMap::new();
        let mut toplam = 0usize;
        for i in 0..n {
            *adet.entry(&self.cozum(i).kok).or_default() += 1;
            if i + 1 < CESITLILIK_PENCERESI {
                continue;
            }
            toplam += adet.len();
            let cikan = self.cozum(i + 1 - CESITLILIK_PENCERESI).kok.as_str();
            if let Some(a) = adet.get_mut(cikan) {
                *a -= 1;
                if *a == 0 {
                    adet.remove(cikan);
                }
            }
        }
        let pencere = n + 1 - CESITLILIK_PENCERESI;
        Some(yuvarla(
            toplam as f64 / (pencere * CESITLILIK_PENCERESI) as f64 * 100.0,
        ))
    }

    pub(super) fn olcum(&self) -> BolumOlcumu {
        let cumle = self.cumleler.len();
        let kelime: usize = self.cumleler.iter().map(|c| c.bit - c.ilk).sum();
        let hece: usize = self.cumleler.iter().map(|c| c.hece).sum();
        let var = cumle > 0;
        BolumOlcumu {
            kelime: self.sozcukler.len(),
            cumle,
            ortalama_cumle: if var {
                yuvarla(kelime as f64 / cumle as f64)
            } else {
                0.0
            },
            okunabilirlik: var.then(|| {
                let puan = atesman(hece, kelime, cumle).clamp(0.0, 100.0).round();
                Okunabilirlik {
                    puan,
                    duzey: duzey(puan),
                }
            }),
            cesitlilik: self.cesitlilik(),
            edilgen: var.then(|| {
                let n = self
                    .cumleler
                    .iter()
                    .filter(|c| self.yuklemi_edilgen(c))
                    .count();
                yuvarla(n as f64 / cumle as f64 * 100.0)
            }),
        }
    }

    fn alinti(&self, c: &Cumle, k: &Konumlar) -> ZorCumle {
        let tam = &self.metin[c.bas..c.son];
        let mut metin: String = tam.chars().take(EN_UZUN_ALINTI).collect();
        if metin.len() < tam.len() {
            metin.push('…');
        }
        ZorCumle {
            aralik: k.aralik(c.bas, c.son),
            metin,
            kelime: c.bit - c.ilk,
        }
    }

    fn zor_cumleler(&self, k: &Konumlar) -> Vec<ZorCumle> {
        let mut zor: Vec<(f64, &Cumle)> = self
            .cumleler
            .iter()
            .filter(|c| c.bit - c.ilk >= 8)
            .map(|c| (atesman(c.hece, c.bit - c.ilk, 1), c))
            .filter(|(p, _)| *p < 30.0)
            .collect();
        zor.sort_by(|a, b| a.0.total_cmp(&b.0));
        zor.truncate(EN_COK_ZOR);
        zor.into_iter().map(|(_, c)| self.alinti(c, k)).collect()
    }

    fn ritim(&self) -> Option<&'static str> {
        let n = self.cumleler.len();
        if n < 5 {
            return None;
        }
        let u: Vec<f64> = self
            .cumleler
            .iter()
            .map(|c| (c.bit - c.ilk) as f64)
            .collect();
        let ort = u.iter().sum::<f64>() / n as f64;
        let sapma = (u.iter().map(|x| (x - ort).powi(2)).sum::<f64>() / n as f64).sqrt();
        Some(match sapma / ort {
            d if d < 0.3 => "tekdüze",
            d if d < 0.7 => "dengeli",
            _ => "değişken",
        })
    }

    /// Aynı paragrafta art arda aynı zamanla biten cümleler. Anlatının olağan
    /// zamanı olan yalın geçmiş için daha uzun dizi aranır.
    fn ayni_ekler(&self, k: &Konumlar) -> Vec<AyniEk> {
        let mut sonuc = Vec::new();
        let mut i = 0;
        while i < self.cumleler.len() {
            let zaman = &self.cozum(self.cumleler[i].bit - 1).zaman;
            let mut j = i + 1;
            while j < self.cumleler.len()
                && self.cumleler[j].paragraf == self.cumleler[i].paragraf
                && &self.cozum(self.cumleler[j].bit - 1).zaman == zaman
            {
                j += 1;
            }
            let en_az = if zaman == "görülen geçmiş zaman" {
                6
            } else {
                4
            };
            if !zaman.is_empty() && j - i >= en_az {
                sonuc.push(AyniEk {
                    zaman: zaman.clone(),
                    adet: j - i,
                    aralik: k.aralik(self.cumleler[i].bas, self.cumleler[j - 1].son),
                });
            }
            i = j;
        }
        sonuc.sort_by_key(|a| std::cmp::Reverse(a.adet));
        sonuc.truncate(EN_COK_AYNI_EK);
        sonuc
    }

    fn sozcuk_araligi(&self, i: usize, k: &Konumlar) -> Aralik {
        let s = &self.sozcukler[i];
        k.aralik(s.bas, s.bas + s.metin.len())
    }

    /// Art arda en az üç cümlenin aynı kelimeyle başladığı diziler.
    fn ayni_baslangiclar(&self, k: &Konumlar) -> Vec<AyniBaslangic> {
        let ilkler: Vec<String> = self
            .cumleler
            .iter()
            .map(|c| kucuk(self.sozcukler[c.ilk].metin))
            .collect();
        let mut sonuc = Vec::new();
        let mut i = 0;
        while i < ilkler.len() {
            let j = i + ilkler[i..].iter().take_while(|k| **k == ilkler[i]).count();
            if j - i >= EN_AZ_AYNI_BASLANGIC {
                let dizi = &self.cumleler[i..j];
                sonuc.push(AyniBaslangic {
                    kelime: ilkler[i].clone(),
                    adet: j - i,
                    aralik: k.aralik(dizi[0].bas, dizi[dizi.len() - 1].son),
                    gecisler: dizi.iter().map(|c| self.sozcuk_araligi(c.ilk, k)).collect(),
                });
            }
            i = j;
        }
        sonuc.sort_by_key(|a| std::cmp::Reverse(a.adet));
        sonuc.truncate(EN_COK_AYNI_BASLANGIC);
        sonuc
    }

    /// Sıklığı eşiğini aşan bağlaç ve dolgu kelimeleri, sıklık/eşik oranına göre.
    fn dolgu_kelimeler(&self, k: &Konumlar) -> Vec<DolguKelime> {
        let n = self.sozcukler.len();
        if n < DOLGU_EN_AZ_KELIME {
            return Vec::new();
        }
        let mut yerler: Vec<Vec<usize>> = vec![Vec::new(); DOLGU_KELIMELERI.len()];
        for (i, s) in self.sozcukler.iter().enumerate() {
            // Dolgu kelimelerinin hepsi kısa; uzun sözcükte küçültme gereksiz.
            if s.metin.len() > 10 {
                continue;
            }
            let duz = kucuk(s.metin);
            if let Some(d) = DOLGU_KELIMELERI.iter().position(|(w, _)| *w == duz) {
                yerler[d].push(i);
            }
        }
        let mut sonuc: Vec<DolguKelime> = DOLGU_KELIMELERI
            .iter()
            .zip(yerler)
            .filter_map(|(&(kelime, esik), yer)| {
                let binde = yer.len() as f64 * 1000.0 / n as f64;
                (yer.len() >= DOLGU_EN_AZ_GECIS && binde >= esik).then(|| DolguKelime {
                    kelime: kelime.to_owned(),
                    adet: yer.len(),
                    binde: yuvarla(binde),
                    esik,
                    gecisler: yer.into_iter().map(|i| self.sozcuk_araligi(i, k)).collect(),
                })
            })
            .collect();
        sonuc.sort_by(|a, b| (b.binde / b.esik).total_cmp(&(a.binde / a.esik)));
        sonuc
    }

    /// Birkaç cümle içinde yinelenen kökler. İkilemeler (yavaş yavaş) tek geçiş sayılır.
    fn tekrarlar(&self, etkisiz: &HashSet<String>, k: &Konumlar) -> Vec<YakinTekrar> {
        let mut yerler: HashMap<&str, Vec<usize>> = HashMap::new();
        for i in 0..self.sozcukler.len() {
            let c = self.cozum(i);
            if c.icerik
                && !SIK_FIILLER.contains(&c.kok.as_str())
                && !super::istatistik::etkisiz_mi(etkisiz, &c.kok)
                && !etkisiz.contains(&kucuk(self.sozcukler[i].metin))
            {
                yerler.entry(&c.kok).or_default().push(i);
            }
        }
        let mut bulunan: Vec<(usize, Vec<usize>)> = Vec::new();
        for v in yerler.values() {
            let mut dizi: Vec<usize> = Vec::new();
            let mut onceki = usize::MAX;
            for &i in v {
                if onceki != usize::MAX && i == onceki + 1 {
                    onceki = i;
                    continue;
                }
                if onceki != usize::MAX && i - onceki > YAKIN {
                    if dizi.len() > 1 {
                        bulunan.push((dizi[0], std::mem::take(&mut dizi)));
                    }
                    dizi.clear();
                }
                dizi.push(i);
                onceki = i;
            }
            if dizi.len() > 1 {
                bulunan.push((dizi[0], dizi));
            }
        }
        bulunan.sort_by_key(|(ilk, d)| (std::cmp::Reverse(d.len()), *ilk));
        bulunan.truncate(EN_COK_TEKRAR);
        bulunan
            .into_iter()
            .map(|(ilk, dizi)| YakinTekrar {
                kok: self.cozum(ilk).kok.clone(),
                tur: self.cozum(ilk).tur,
                gecisler: dizi
                    .into_iter()
                    .map(|i| {
                        let s = &self.sozcukler[i];
                        TekrarGecisi {
                            aralik: k.aralik(s.bas, s.bas + s.metin.len()),
                            metin: s.metin.to_owned(),
                        }
                    })
                    .collect(),
            })
            .collect()
    }
}

pub(crate) fn uslup(metin: &str, etkisiz: &HashSet<String>, k: &Konumlar) -> Uslup {
    let b = incele(metin);
    Uslup {
        olcum: b.olcum(),
        okuma_suresi: (b.sozcukler.len() as f64 / OKUMA_HIZI * 60.0).round() as usize,
        zor_cumleler: b.zor_cumleler(k),
        edilgen_cumleler: b
            .cumleler
            .iter()
            .filter(|c| b.yuklemi_edilgen(c))
            .take(EN_COK_ZOR)
            .map(|c| b.alinti(c, k))
            .collect(),
        uzunluklar: b
            .cumleler
            .iter()
            .take(EN_COK_UZUNLUK)
            .map(|c| c.bit - c.ilk)
            .collect(),
        ritim: b.ritim(),
        ayni_ekler: b.ayni_ekler(k),
        ayni_baslangiclar: b.ayni_baslangiclar(k),
        dolgu_kelimeler: b.dolgu_kelimeler(k),
        tekrarlar: b.tekrarlar(etkisiz, k),
    }
}

/// Bölümlerin karşılaştırılabilir ölçüleri, verilen sırayla.
pub fn bolum_olcumleri(metinler: &[String]) -> Vec<BolumOlcumu> {
    metinler.iter().map(|m| incele(m).olcum()).collect()
}

/// `yeniler`i `kelime`nin ekleriyle çekimler ("güzeldi", hoş → "hoştu").
/// `kok`, kelimenin hangi çözümünün esas alınacağını belirler. Üretilemeyen
/// biçim için `None` döner.
pub fn uyarla(kelime: &str, kok: &str, yeniler: &[String]) -> Vec<Option<String>> {
    let kelime = super::temizle(kelime);
    if cok_uzun(&kelime) {
        return vec![None; yeniler.len()];
    }
    let cozumler = motor().analyze(&kelime);
    let Some(p) = cozumler.iter().find(|p| p.display_lemma() == kok) else {
        return vec![None; yeniler.len()];
    };
    let etiketler = p.generation_tags();
    let yalin = kucuk(&kelime) == kucuk(kok);
    yeniler
        .iter()
        .map(|yeni| {
            if yalin {
                return Some(yeni.clone());
            }
            // Birden çok sözcükte yalnızca sonuncusu çekimlenir.
            let (bas, son) = match yeni.rsplit_once(' ') {
                Some((bas, son)) => (format!("{bas} "), son),
                None => (String::new(), yeni.as_str()),
            };
            let mut e: Vec<&str> = etiketler.iter().map(String::as_str).collect();
            let uretilen = motor().generate(son, &e).or_else(|| {
                // Sıfat gibi kullanılan ad ve ad gibi kullanılan sıfat.
                let diger = match e.first().copied()? {
                    "Noun" => "Adj",
                    "Adj" => "Noun",
                    _ => return None,
                };
                e[0] = diger;
                motor().generate(son, &e)
            })?;
            Some(bas + &uretilen)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calis(metin: &str) -> Uslup {
        let etkisiz = ["ve", "bir", "bu"].map(String::from).into();
        uslup(metin, &etkisiz, &Konumlar::yeni(metin))
    }

    fn kes(metin: &str, a: Aralik) -> String {
        let u: Vec<u16> = metin.encode_utf16().collect();
        String::from_utf16(&u[a.bas..a.son]).unwrap()
    }

    #[test]
    fn bos_metin() {
        for m in ["", "\n\n", "… 😀 123"] {
            let u = calis(m);
            assert_eq!((u.olcum.kelime, u.olcum.cumle, u.okuma_suresi), (0, 0, 0));
            assert!(u.olcum.okunabilirlik.is_none() && u.ritim.is_none());
        }
    }

    #[test]
    fn cumle_ve_okunabilirlik() {
        let u = calis("Bölüm Bir\nAli eve geldi. Dr. Can da geldi!");
        assert_eq!(u.olcum.cumle, 2, "başlık cümle değil, Dr. cümle sonu değil");
        assert_eq!(u.olcum.kelime, 9);
        assert_eq!(u.olcum.okunabilirlik.unwrap().duzey, "çok kolay");
        let zor = "Uluslararasılaştırılamayan kurumsallaştırmaların değerlendirilmesindeki \
                   karşılaştırılabilirlik yetersizliklerinin giderilebilmesi amacıyla \
                   oluşturulan komisyonların çalışmalarının sonuçlandırılması beklenmektedir.";
        let u = calis(zor);
        assert_eq!(u.olcum.okunabilirlik.unwrap().duzey, "çok zor");
        assert_eq!(kes(zor, u.zor_cumleler[0].aralik), zor);
    }

    #[test]
    fn yakin_tekrar_konumlari() {
        let m = "😀 Güzel bir gündü. Bahçede güzel çiçekler vardı. Yavaş yavaş yürüdü.";
        let u = calis(m);
        assert_eq!(u.tekrarlar.len(), 1, "{:?}", u.tekrarlar);
        let t = &u.tekrarlar[0];
        assert_eq!(t.kok, "güzel");
        let g: Vec<String> = t.gecisler.iter().map(|g| kes(m, g.aralik)).collect();
        assert_eq!(g, ["Güzel", "güzel"]);
        assert!(calis("Yola çıktı. Yolculuk uzundu.").tekrarlar.is_empty());
        let uzak = format!("Güzel gündü. {} Güzel evdi.", "Ve bu bir ve. ".repeat(10));
        assert!(calis(&uzak).tekrarlar.is_empty());
    }

    #[test]
    fn edilgen_ritim_ve_ayni_ek() {
        let u = calis("Kapı açıldı. Ali içeri girdi.");
        assert_eq!(u.olcum.edilgen, Some(50.0));
        assert_eq!(u.edilgen_cumleler[0].metin, "Kapı açıldı.");
        assert_eq!(calis("Ninesi mırıldanıyordu.").olcum.edilgen, Some(0.0));
        let u = calis("Ali koşuyordu. Can bakıyordu. Ece gülüyordu. Köpek havlıyordu. Kuş uçtu.");
        assert_eq!(u.ritim, Some("tekdüze"));
        assert_eq!((u.ayni_ekler.len(), u.ayni_ekler[0].adet), (1, 4));
    }

    #[test]
    fn ayni_kelimeyle_baslayan_cumleler() {
        let m = "Şimdi gel. Ömer koştu. Ömer düştü. Ömer kalktı! Ömer'in eli kanadı. Can güldü.";
        let u = calis(m);
        assert_eq!(u.ayni_baslangiclar.len(), 1, "{:?}", u.ayni_baslangiclar);
        let a = &u.ayni_baslangiclar[0];
        assert_eq!((a.kelime.as_str(), a.adet), ("ömer", 3));
        assert_eq!(kes(m, a.aralik), "Ömer koştu. Ömer düştü. Ömer kalktı!");
        let g: Vec<String> = a.gecisler.iter().map(|g| kes(m, *g)).collect();
        assert_eq!(g, ["Ömer", "Ömer", "Ömer"]);
        // İki cümle ya da araya giren cümle dizi değildir.
        assert!(calis("Ali geldi. Ali gitti. Can kaldı. Ali döndü.")
            .ayni_baslangiclar
            .is_empty());
    }

    #[test]
    fn dolgu_kelimeleri() {
        // 300 kelime: 20 "sanki" (binde 66), 10 "ve" (binde 33 < 40).
        let mut m = "Sanki kuş uçtu ve gitti. ".repeat(10);
        m += &"Sanki ağaç büyüdü. ".repeat(10);
        m += &"Çocuk bahçede top oynadı durmadan. ".repeat(44);
        let u = calis(&m);
        assert_eq!(u.olcum.kelime, 300);
        let d: Vec<(&str, usize, f64)> = u
            .dolgu_kelimeler
            .iter()
            .map(|d| (d.kelime.as_str(), d.adet, d.binde))
            .collect();
        assert_eq!(d, [("sanki", 20, 66.7)]);
        assert_eq!(kes(&m, u.dolgu_kelimeler[0].gecisler[0]), "Sanki");
        // Kısa metinde ölçülmez.
        assert!(calis(&"Sanki kuş uçtu. ".repeat(50))
            .dolgu_kelimeler
            .is_empty());
    }

    #[test]
    fn cesitlilik_pencereli() {
        assert_eq!(calis("Ali geldi.").olcum.cesitlilik, None);
        let u = calis(&"kitap ".repeat(150));
        assert_eq!(u.olcum.cesitlilik, Some(1.0));
    }

    #[test]
    fn eklerle_uyarlar() {
        let u = |k: &str, kok: &str, y: &str| uyarla(k, kok, &[y.to_owned()])[0].clone();
        assert_eq!(u("güzeldi", "güzel", "hoş").as_deref(), Some("hoştu"));
        assert_eq!(u("evlerden", "ev", "konut").as_deref(), Some("konutlardan"));
        assert_eq!(u("ev", "ev", "konut").as_deref(), Some("konut"));
        assert_eq!(u("evlerden", "ev", "zxqw"), None);
        assert_eq!(u("evlerden", "araba", "konut"), None);
    }
}
