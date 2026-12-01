//! Birleştirici ve yazıcı: kaynaklardan gelen ham kayıtları bellekte
//! tekilleştirerek birleştirir ve tek dosyalık SQLite veritabanını yazar.
//!
//! Kayıtlar herhangi bir sırada eklenebilir; öncelik [`Kaynak`] sırasından
//! (küçük id = yüksek öncelik) gelir. Çıktı, aynı girdiler için bayt düzeyinde
//! aynıdır (tüm yazım sıraları belirlenimlidir).

use crate::metin::{belirtecler, benzerlik, buyut_ilk, duzle_anahtar, normalle, soz_anahtari, temizle};
use crate::sema::{Cinsiyet, IliskiTipi, Kaynak, OzelAdTuru, SozTipi, Tur, SEMA, SEMA_SURUMU};
use crate::Hata;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

/// Tanım/anlam tekilleştirmesinde "aynı" sayılma eşiği (Jaccard).
const BENZERLIK_ESIGI: f32 = 0.8;
/// Tanım başına saklanan en çok örnek sayısı ve örnek uzunluğu (karakter).
const ORNEK_SAYISI: usize = 2;
const ORNEK_UZUNLUGU: usize = 220;

/// Kaynak başına sayımlar (ham ya da birleşmiş).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sayim {
    pub madde: u32,
    pub tanim: u32,
    pub es_anlam: u32,
    pub zit_anlam: u32,
    pub deyim: u32,
    pub atasozu: u32,
    pub cekim: u32,
    pub siklik: u32,
    pub etkisiz: u32,
    pub yanlis: u32,
    pub yazim: u32,
    pub ozel_ad: u32,
    pub bulmaca: u32,
    pub birlesik: u32,
    pub koken: u32,
}

/// Örnek cümle; `yazar` kaynağın belirttiği alıntı sahibidir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ornek {
    pub metin: String,
    pub yazar: Option<String>,
}

impl Ornek {
    pub fn yeni(metin: impl Into<String>, yazar: Option<&str>) -> Self {
        Ornek { metin: metin.into(), yazar: yazar.map(temizle).filter(|y| !y.is_empty()) }
    }
}

/// Sınamalarda ve arayüzde yalnızca cümleyle karşılaştırma kolaylığı.
impl PartialEq<&str> for Ornek {
    fn eq(&self, diger: &&str) -> bool {
        self.metin == *diger
    }
}

/// Bir kaynağın birleştirme öncesi (ham) ve sonrası (son) katkısı.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KaynakOzeti {
    pub kod: &'static str,
    /// Bu derlemeye katıldı mı (`--haric`/`--kaynak` ile dışarıda bırakılmadı mı)?
    pub dahil: bool,
    /// Süzgeçlerden geçip birleştiriciye kabul edilen kayıtlar (tekrarlar dahil).
    pub ham: Sayim,
    /// Bitmiş veritabanında bu kaynağın bitini taşıyan kayıtlar.
    pub son: Sayim,
}

/// Birleştirme sırasında olanların dökümü.
#[derive(Debug, Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BirlesmeOzeti {
    /// Aynı maddede metni (normalleştirilince) birebir aynı çıkan tanımlar.
    pub tanim_tam_tekrar: u32,
    /// Aynı maddede metni çok benzer (Jaccard ≥ 0,8) çıkan tanımlar.
    pub tanim_benzer_tekrar: u32,
    /// Geçersiz/boş bulunduğu için reddedilen tanımlar.
    pub tanim_reddedilen: u32,
    /// Zaten var olan bir çifte yeniden eklenen ilişkiler (ters yön dahil).
    pub iliski_tekrar: u32,
    pub iliski_reddedilen: u32,
    /// Aynı çift hem eş hem zıt anlamlı görünüp düşük öncelikli olanı atılanlar.
    pub iliski_celisen: u32,
    /// Tanımsız ve aksansız yazılmış ucu, aynı katlanmış yazımlı tek madde
    /// başına taşınan ilişkiler ("kotu" → "kötü").
    pub iliski_aksansiz_tasinan: u32,
    /// Var olan bir deyim/atasözüyle birleşen kayıtlar.
    pub soz_tekrar: u32,
    pub soz_anlam_tekrar: u32,
    pub soz_reddedilen: u32,
    /// Kökü sözlükte bulunmadığı için atılan çekimli biçimler.
    pub cekim_koksuz: u32,
    /// Geçerli bir madde başı ya da çekimli biçimle çakıştığı için atılan
    /// yazım yanlışı kayıtları.
    pub yanlis_cakisan: u32,
}

/// [`Birlestirici::yaz`] sonucu.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ozet {
    pub boyut_bayt: u64,
    pub kelime: u32,
    pub anlam_metni: u32,
    pub toplam: Sayim,
    pub soz_kelime_bagi: u32,
    pub kaynaklar: Vec<KaynakOzeti>,
    pub birlesme: BirlesmeOzeti,
}

struct KelimeK {
    anahtar: String,
    /// Anahtardan farklı ilk gösterim biçimi (ör. "Ankara").
    yazim: Option<String>,
    /// Küçük harfli biçim bir tanımın madde başı olarak görüldü.
    kucuk_madde: bool,
    /// Küçük harfli biçim bir ilişkide görüldü.
    kucuk_iliski: bool,
}

struct TanimK {
    anahtar: String,
    metin: String,
    kaynak: u32,
    etiket: Vec<String>,
    ornek: Vec<Ornek>,
    ornek_kaynak: Option<Kaynak>,
    no: u32,
}

struct AnlamK {
    anahtar: String,
    metin: String,
    ornek: Option<String>,
    kaynak: u32,
    no: u32,
}

struct SozK {
    anahtar: String,
    /// Tipi açıkça bildiren en öncelikli kaynak; hiçbiri bildirmediyse `None`.
    tip: Option<(SozTipi, Kaynak)>,
    metin: String,
    metin_kaynak: Kaynak,
    kaynak: u32,
    anlamlar: Vec<AnlamK>,
}

/// (köken, söyleyiş, kaynak)
type KelimeEk = (Option<String>, Option<String>, Kaynak);

struct OzelAdK {
    ad: String,
    ad_kaynak: Kaynak,
    cinsiyet: u8,
    koken: Option<String>,
    soyleyis: Option<String>,
    anlam: Option<String>,
    kaynak: u32,
}

struct YanlisK {
    dogru: String,
    aciklama: Option<String>,
    kaynak: Kaynak,
}

/// Bellek içi birleştirici. Bkz. modül belgesi.
#[derive(Default)]
pub struct Birlestirici {
    kelimeler: Vec<KelimeK>,
    kelime_idx: HashMap<String, u32>,
    maddeler: BTreeMap<(u32, Tur), Vec<TanimK>>,
    iliskiler: HashMap<(u32, u32, IliskiTipi), u32>,
    sozler: Vec<SozK>,
    soz_idx: HashMap<String, usize>,
    cekimler: BTreeSet<(String, String)>,
    siklik: BTreeMap<String, [Option<(u32, u64)>; 2]>,
    etkisiz: BTreeMap<String, u32>,
    yanlis: BTreeMap<String, YanlisK>,
    kelime_ek: HashMap<u32, KelimeEk>,
    birlesik: HashMap<(u32, u32), u32>,
    yazim: HashMap<u32, (Option<String>, u32)>,
    ozel_adlar: BTreeMap<(u8, String), OzelAdK>,
    bulmacalar: BTreeMap<(String, String), u32>,
    dosyalar: BTreeMap<Kaynak, (Option<String>, String)>,
    ham: BTreeMap<Kaynak, Sayim>,
    ham_madde: HashSet<(Kaynak, u32, Tur)>,
    birlesme: BirlesmeOzeti,
    sayac: u32,
}

fn en_oncelikli(maske: u32) -> u32 {
    maske.trailing_zeros()
}

fn gecerli_madde(anahtar: &str) -> bool {
    !anahtar.is_empty()
        && anahtar.chars().count() <= 60
        && anahtar.split(' ').count() <= 5
        && anahtar.chars().any(char::is_alphabetic)
        && anahtar.chars().all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '\'' | '.'))
}

fn gecerli_iliski_kelimesi(anahtar: &str) -> bool {
    gecerli_madde(anahtar)
        && anahtar.chars().count() <= 40
        && anahtar.split(' ').count() <= 3
        && !anahtar.chars().any(|c| c.is_numeric() || c == '.')
}

/// Tanım/anlam metnini gösterime hazırlar: boşluk temizliği, sondaki
/// iki nokta/virgül, tek cümleyse sondaki nokta, baş harf büyütme.
fn tanim_bicimle(metin: &str) -> String {
    let t = temizle(metin);
    let mut t = t.trim_matches(|c: char| c.is_whitespace() || matches!(c, ':' | ';' | ',')).to_string();
    if t.ends_with('.') && !t.ends_with("..") && !t[..t.len() - 1].contains(". ") {
        t.pop();
    }
    buyut_ilk(t.trim())
}

/// Ayraç içindeki seçenekleri atar: "göz (veya gözünün) ucuyla" → "göz ucuyla".
fn ayracsiz(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut derinlik = 0u32;
    for c in s.chars() {
        match c {
            '(' => derinlik += 1,
            ')' => derinlik = derinlik.saturating_sub(1),
            _ if derinlik == 0 => o.push(c),
            _ => {}
        }
    }
    o
}

fn ornekleri_hazirla(ornekler: &[Ornek]) -> Vec<Ornek> {
    let mut o: Vec<Ornek> = Vec::new();
    for e in ornekler {
        let t = Ornek { metin: temizle(&e.metin).replace('\t', " "), yazar: e.yazar.clone() };
        let n = t.metin.chars().count();
        if (3..=ORNEK_UZUNLUGU).contains(&n) && !o.iter().any(|x| x.metin == t.metin) {
            o.push(t);
            if o.len() == ORNEK_SAYISI {
                break;
            }
        }
    }
    o
}

impl Birlestirici {
    pub fn yeni() -> Self {
        Self::default()
    }

    fn ham(&mut self, k: Kaynak) -> &mut Sayim {
        self.ham.entry(k).or_default()
    }

    /// Kaynak dosyasının indirilme tarihini ve SHA-256 özetini kaydeder.
    pub fn kaynak_dosyasi(&mut self, k: Kaynak, tarih: Option<&str>, sha256: &str) {
        self.dosyalar.insert(k, (tarih.map(str::to_string), sha256.to_string()));
    }

    fn kelime_id(&mut self, yazim: &str, madde_basi: bool) -> Option<u32> {
        let anahtar = normalle(yazim);
        let gecerli = if madde_basi { gecerli_madde(&anahtar) } else { gecerli_iliski_kelimesi(&anahtar) };
        let temiz = temizle(yazim);
        // Ayraçlı yer tutucular ("(özel isim)") ve biçimleme kalıntıları madde olamaz.
        if !gecerli || temiz.contains(|c: char| "()[]{}<>|=_#*/\\:;\"".contains(c)) {
            return None;
        }
        let goster = temiz.trim_matches(|c: char| !c.is_alphanumeric());
        let ayni = goster == anahtar;
        let id = match self.kelime_idx.get(&anahtar) {
            Some(&id) => id,
            None => {
                let id = self.kelimeler.len() as u32;
                self.kelimeler.push(KelimeK { anahtar: anahtar.clone(), yazim: None, kucuk_madde: false, kucuk_iliski: false });
                self.kelime_idx.insert(anahtar, id);
                id
            }
        };
        let k = &mut self.kelimeler[id as usize];
        if ayni {
            k.kucuk_madde |= madde_basi;
            k.kucuk_iliski |= !madde_basi;
        } else if k.yazim.is_none() {
            k.yazim = Some(goster.to_string());
        }
        Some(id)
    }

    /// Bir maddeye (kelime + tür) tanım ekler. Tanım, aynı maddede metni aynı
    /// ya da çok benzer bir tanım varsa onunla birleşir. Kabul edilirse `true`.
    pub fn tanim_ekle(
        &mut self,
        k: Kaynak,
        kelime: &str,
        tur: Tur,
        metin: &str,
        ornekler: &[String],
        etiketler: &[String],
    ) -> bool {
        let ornekler: Vec<Ornek> = ornekler.iter().map(|o| Ornek::yeni(o.as_str(), None)).collect();
        self.tanim_ekle_ayrintili(k, kelime, Some(tur), metin, &ornekler, etiketler)
    }

    /// Türü bilinmeyen bir tanım için maddeyi seçer: aynı/benzer tanımı zaten
    /// taşıyan tür; yoksa sözcüğün tek türü; o da yoksa [`Tur::Diger`].
    fn tursuz_icin_tur(&self, id: u32, anahtar: &str) -> Tur {
        let turler: Vec<Tur> = self.maddeler.range((id, Tur::Ad)..=(id, Tur::Diger)).map(|((_, t), _)| *t).collect();
        for t in &turler {
            let ayni = |x: &TanimK| x.anahtar == anahtar || benzerlik(&x.anahtar, anahtar) >= BENZERLIK_ESIGI;
            if self.maddeler[&(id, *t)].iter().any(ayni) {
                return *t;
            }
        }
        match turler.as_slice() {
            [tek] => *tek,
            _ => Tur::Diger,
        }
    }

    /// [`Self::tanim_ekle`]'nin ayrıntılı biçimi: tür bilinmiyorsa `None`,
    /// örnekler yazarlarıyla verilebilir.
    pub fn tanim_ekle_ayrintili(
        &mut self,
        k: Kaynak,
        kelime: &str,
        tur: Option<Tur>,
        metin: &str,
        ornekler: &[Ornek],
        etiketler: &[String],
    ) -> bool {
        let metin = tanim_bicimle(metin);
        let anahtar = soz_anahtari(&metin);
        let harf = anahtar.chars().filter(|c| c.is_alphabetic()).count();
        if harf < 2 || metin.chars().count() > 600 || anahtar == soz_anahtari(kelime) {
            self.birlesme.tanim_reddedilen += 1;
            return false;
        }
        let Some(id) = self.kelime_id(kelime, true) else {
            self.birlesme.tanim_reddedilen += 1;
            return false;
        };
        let tur = match tur {
            Some(t) => t,
            None => self.tursuz_icin_tur(id, &anahtar),
        };
        self.ham(k).tanim += 1;
        if self.ham_madde.insert((k, id, tur)) {
            self.ham(k).madde += 1;
        }
        let ornek = ornekleri_hazirla(ornekler);
        let etiket: Vec<String> = etiketler
            .iter()
            .map(|e| normalle(e))
            .filter(|e| !e.is_empty() && e.chars().count() <= 30)
            .fold(Vec::new(), |mut v, e| {
                if !v.contains(&e) && v.len() < 4 {
                    v.push(e);
                }
                v
            });
        self.sayac += 1;
        let no = self.sayac;
        let liste = self.maddeler.entry((id, tur)).or_default();
        let mut bulunan = liste.iter().position(|t| t.anahtar == anahtar);
        if bulunan.is_some() {
            self.birlesme.tanim_tam_tekrar += 1;
        } else {
            bulunan = liste.iter().position(|t| benzerlik(&t.anahtar, &anahtar) >= BENZERLIK_ESIGI);
            if bulunan.is_some() {
                self.birlesme.tanim_benzer_tekrar += 1;
            }
        }
        match bulunan {
            Some(i) => {
                let t = &mut liste[i];
                let yeni_ustun = (k.id() as u32) < en_oncelikli(t.kaynak);
                t.kaynak |= k.bit();
                if yeni_ustun {
                    t.metin = metin;
                    t.anahtar = anahtar;
                    t.no = no;
                }
                for e in etiket {
                    if !t.etiket.contains(&e) && t.etiket.len() < 4 {
                        t.etiket.push(e);
                    }
                }
                if !ornek.is_empty() && (t.ornek.is_empty() || yeni_ustun) {
                    t.ornek = ornek;
                    t.ornek_kaynak = Some(k);
                }
            }
            None => {
                let ornek_kaynak = (!ornek.is_empty()).then_some(k);
                liste.push(TanimK { anahtar, metin, kaynak: k.bit(), etiket, ornek, ornek_kaynak, no });
            }
        }
        true
    }

    /// İki sözcük arasına eş/zıt anlam ilişkisi ekler (yön önemsizdir).
    pub fn iliski_ekle(&mut self, k: Kaynak, tip: IliskiTipi, a: &str, b: &str) -> bool {
        let (Some(ia), Some(ib)) = (self.kelime_id(a, false), self.kelime_id(b, false)) else {
            self.birlesme.iliski_reddedilen += 1;
            return false;
        };
        if ia == ib {
            self.birlesme.iliski_reddedilen += 1;
            return false;
        }
        match tip {
            IliskiTipi::EsAnlam => self.ham(k).es_anlam += 1,
            IliskiTipi::ZitAnlam => self.ham(k).zit_anlam += 1,
        }
        let anahtar = (ia.min(ib), ia.max(ib), tip);
        match self.iliskiler.get_mut(&anahtar) {
            Some(m) => {
                *m |= k.bit();
                self.birlesme.iliski_tekrar += 1;
            }
            None => {
                self.iliskiler.insert(anahtar, k.bit());
            }
        }
        true
    }

    /// Deyim ya da atasözü ekler; anlamı bilinmiyorsa `anlam` boş bırakılabilir.
    /// Metni (noktalama ve harf büyüklüğü dışında) aynı olan kayıtlar birleşir.
    pub fn soz_ekle(&mut self, k: Kaynak, tip: SozTipi, metin: &str, anlam: Option<&str>, ornek: Option<&str>) -> bool {
        self.soz_ekle_tipsiz(k, Some(tip), metin, anlam, ornek)
    }

    /// [`Self::soz_ekle`]'nin, kaynağın deyim/atasözü ayrımı yapmadığı
    /// durumlar için biçimi (`tip = None`). Tipi bildiren en öncelikli kaynak
    /// belirleyicidir; hiçbiri bildirmezse yazım sırasında tahmin edilir.
    pub fn soz_ekle_tipsiz(
        &mut self,
        k: Kaynak,
        tip: Option<SozTipi>,
        metin: &str,
        anlam: Option<&str>,
        ornek: Option<&str>,
    ) -> bool {
        let temiz = temizle(metin);
        let temiz = temiz
            .trim_matches(|c: char| c.is_whitespace() || matches!(c, '.' | ',' | ';' | ':' | '"' | '“' | '”'))
            .to_string();
        // Ayraçlı seçenekler anahtara girmez; böylece farklı kaynaklardaki yazımlar buluşur.
        let mut anahtar = soz_anahtari(&ayracsiz(&temiz));
        if anahtar.split(' ').count() < 2 {
            anahtar = soz_anahtari(&temiz);
        }
        let n = anahtar.split(' ').count();
        if !(2..=30).contains(&n) || temiz.chars().count() > 240 {
            self.birlesme.soz_reddedilen += 1;
            return false;
        }
        match tip {
            Some(SozTipi::Atasozu) => self.ham(k).atasozu += 1,
            _ => self.ham(k).deyim += 1,
        }
        let i = match self.soz_idx.get(&anahtar) {
            Some(&i) => {
                self.birlesme.soz_tekrar += 1;
                let s = &mut self.sozler[i];
                s.kaynak |= k.bit();
                if k < s.metin_kaynak {
                    s.metin = temiz;
                    s.metin_kaynak = k;
                }
                if let Some(t) = tip {
                    if s.tip.is_none_or(|(_, tk)| k < tk) {
                        s.tip = Some((t, k));
                    }
                }
                i
            }
            None => {
                self.sozler.push(SozK {
                    anahtar: anahtar.clone(),
                    tip: tip.map(|t| (t, k)),
                    metin: temiz,
                    metin_kaynak: k,
                    kaynak: k.bit(),
                    anlamlar: Vec::new(),
                });
                self.soz_idx.insert(anahtar, self.sozler.len() - 1);
                self.sozler.len() - 1
            }
        };
        let Some(anlam) = anlam.map(tanim_bicimle) else {
            return true;
        };
        let a_anahtar = soz_anahtari(&anlam);
        if a_anahtar.chars().filter(|c| c.is_alphabetic()).count() < 4 || anlam.chars().count() > 600 {
            return true;
        }
        let ornek = ornek
            .map(temizle)
            .filter(|o| (3..=ORNEK_UZUNLUGU).contains(&o.chars().count()));
        self.sayac += 1;
        let no = self.sayac;
        let s = &mut self.sozler[i];
        let bulunan = s
            .anlamlar
            .iter()
            .position(|a| a.anahtar == a_anahtar || benzerlik(&a.anahtar, &a_anahtar) >= BENZERLIK_ESIGI);
        match bulunan {
            Some(j) => {
                self.birlesme.soz_anlam_tekrar += 1;
                let a = &mut s.anlamlar[j];
                let yeni_ustun = (k.id() as u32) < en_oncelikli(a.kaynak);
                a.kaynak |= k.bit();
                if yeni_ustun {
                    a.metin = anlam;
                    a.anahtar = a_anahtar;
                    a.no = no;
                }
                if ornek.is_some() && (a.ornek.is_none() || yeni_ustun) {
                    a.ornek = ornek;
                }
            }
            None => s.anlamlar.push(AnlamK { anahtar: a_anahtar, metin: anlam, ornek, kaynak: k.bit(), no }),
        }
        true
    }

    /// Çekimli biçim → kök eşlemesi ekler (kaynak: Vikisözlük).
    pub fn cekim_ekle(&mut self, bicim: &str, kok: &str) -> bool {
        let (b, k) = (normalle(bicim), normalle(kok));
        if b == k || !gecerli_iliski_kelimesi(&b) || !gecerli_madde(&k) {
            return false;
        }
        if self.cekimler.insert((b, k)) {
            self.ham(Kaynak::Vikisozluk).cekim += 1;
        }
        true
    }

    /// Yüzey biçimi sıklığı ekler. `k`, [`Kaynak::Derlemtr`] ya da
    /// [`Kaynak::FrequencyWords`] olmalıdır.
    pub fn siklik_ekle(&mut self, k: Kaynak, kelime: &str, sira: u32, adet: u64) -> bool {
        let yuva = match k {
            Kaynak::Derlemtr => 0,
            Kaynak::FrequencyWords => 1,
            _ => return false,
        };
        let anahtar = normalle(kelime);
        if anahtar.is_empty() || !anahtar.chars().all(|c| c.is_alphabetic() || c == '\'') {
            return false;
        }
        let e = self.siklik.entry(anahtar).or_default();
        if e[yuva].is_none() {
            e[yuva] = Some((sira, adet));
            self.ham(k).siklik += 1;
        }
        true
    }

    pub fn etkisiz_ekle(&mut self, k: Kaynak, kelime: &str) -> bool {
        let anahtar = normalle(kelime);
        if anahtar.is_empty() || !anahtar.chars().all(char::is_alphabetic) {
            return false;
        }
        self.ham(k).etkisiz += 1;
        *self.etkisiz.entry(anahtar).or_default() |= k.bit();
        true
    }

    /// Yazım yanlışı → doğrusu çifti ekler; yüksek öncelikli kaynak kazanır.
    pub fn yanlis_ekle(&mut self, k: Kaynak, yanlis: &str, dogru: &str, aciklama: Option<&str>) -> bool {
        let anahtar = normalle(yanlis);
        let dogru = temizle(dogru);
        if anahtar.is_empty() || dogru.is_empty() || anahtar == normalle(&dogru) || anahtar.chars().count() > 60 {
            return false;
        }
        self.ham(k).yanlis += 1;
        let aciklama = aciklama.map(temizle).filter(|a| !a.is_empty());
        match self.yanlis.get(&anahtar) {
            Some(v) if v.kaynak <= k => {}
            _ => {
                self.yanlis.insert(anahtar, YanlisK { dogru, aciklama, kaynak: k });
            }
        }
        true
    }

    /// Madde başının kökenini ("Arapça …") ve/veya söyleyişini kaydeder.
    pub fn kelime_bilgisi_ekle(&mut self, k: Kaynak, kelime: &str, koken: Option<&str>, telaffuz: Option<&str>) -> bool {
        let koken = koken.map(temizle).filter(|x| !x.is_empty());
        let telaffuz = telaffuz.map(temizle).filter(|x| !x.is_empty());
        if koken.is_none() && telaffuz.is_none() {
            return false;
        }
        let Some(id) = self.kelime_id(kelime, true) else {
            return false;
        };
        self.ham(k).koken += 1;
        match self.kelime_ek.get(&id) {
            Some(v) if v.2 <= k => {}
            _ => {
                self.kelime_ek.insert(id, (koken, telaffuz, k));
            }
        }
        true
    }

    /// Kaynağın bir madde başı altında listelediği birleşik sözü ekler.
    pub fn birlesik_ekle(&mut self, k: Kaynak, kelime: &str, birlesik: &str) -> bool {
        let (Some(a), Some(b)) = (self.kelime_id(kelime, true), self.kelime_id(birlesik, true)) else {
            return false;
        };
        if a == b {
            return false;
        }
        self.ham(k).birlesik += 1;
        *self.birlesik.entry((a, b)).or_default() |= k.bit();
        true
    }

    /// Yazım listesine sözcük ekler; `ek` varsa ek ipucudur ("-ğı").
    pub fn yazim_ekle(&mut self, k: Kaynak, kelime: &str, ek: Option<&str>) -> bool {
        let Some(id) = self.kelime_id(kelime, true) else {
            return false;
        };
        self.ham(k).yazim += 1;
        let e = self.yazim.entry(id).or_default();
        e.1 |= k.bit();
        if e.0.is_none() {
            e.0 = ek.map(temizle).filter(|x| !x.is_empty());
        }
        true
    }

    /// Özel ad (kişi ya da yer) ekler. Aynı ad ve tür birleşir; erkek + kadın = üniseks.
    #[allow(clippy::too_many_arguments)]
    pub fn ozel_ad_ekle(
        &mut self,
        k: Kaynak,
        ad: &str,
        tur: OzelAdTuru,
        cinsiyet: Option<Cinsiyet>,
        koken: Option<&str>,
        soyleyis: Option<&str>,
        anlam: Option<&str>,
    ) -> bool {
        let ad = temizle(ad);
        let anahtar = normalle(&ad);
        if anahtar.is_empty()
            || anahtar.chars().count() > 60
            || !anahtar.chars().all(|c| c.is_alphabetic() || matches!(c, ' ' | '-' | '\''))
        {
            return false;
        }
        self.ham(k).ozel_ad += 1;
        let dolu = |s: Option<&str>| s.map(temizle).filter(|x| !x.is_empty());
        let e = self.ozel_adlar.entry((tur as u8, anahtar)).or_insert_with(|| OzelAdK {
            ad: ad.clone(),
            ad_kaynak: k,
            cinsiyet: 0,
            koken: None,
            soyleyis: None,
            anlam: None,
            kaynak: 0,
        });
        if k < e.ad_kaynak {
            e.ad = ad;
            e.ad_kaynak = k;
        }
        e.kaynak |= k.bit();
        e.cinsiyet |= cinsiyet.map_or(0, |c| c as u8);
        e.koken = e.koken.take().or(dolu(koken));
        e.soyleyis = e.soyleyis.take().or(dolu(soyleyis));
        e.anlam = e.anlam.take().or(dolu(anlam));
        true
    }

    /// Bulmaca sorusu ve yanıt(lar)ı ekler.
    pub fn bulmaca_ekle(&mut self, k: Kaynak, soru: &str, cevap: &str) -> bool {
        let (soru, cevap) = (temizle(soru), temizle(cevap));
        if soru.is_empty() || cevap.is_empty() {
            return false;
        }
        self.ham(k).bulmaca += 1;
        *self.bulmacalar.entry((soru, cevap)).or_default() |= k.bit();
        true
    }

    /// Birleştirilmiş veriyi `yol` dosyasına yazar (varsa üzerine).
    pub fn yaz(mut self, yol: &Path) -> Result<Ozet, Hata> {
        if yol.exists() {
            std::fs::remove_file(yol)?;
        }
        let mut conn = Connection::open(yol)?;
        conn.execute_batch("PRAGMA page_size=4096; PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF;")?;
        conn.execute_batch(SEMA)?;
        let tx = conn.transaction()?;

        // 0) Tanımı olmayan bir ilişki ucu, aksansız yazılmış bir madde başıysa
        //    ("kotu" → "kötü") ve tek adayı varsa ona taşınır.
        let tanimli: HashSet<u32> = self.maddeler.keys().map(|(id, _)| *id).collect();
        {
            let mut duz_tanimli: HashMap<String, Vec<u32>> = HashMap::new();
            for &id in &tanimli {
                duz_tanimli.entry(duzle_anahtar(&self.kelimeler[id as usize].anahtar)).or_default().push(id);
            }
            let hedef = |id: u32| -> u32 {
                if tanimli.contains(&id) {
                    return id;
                }
                match duz_tanimli.get(&duzle_anahtar(&self.kelimeler[id as usize].anahtar)).map(Vec::as_slice) {
                    Some([tek]) => *tek,
                    _ => id,
                }
            };
            let eski = std::mem::take(&mut self.iliskiler);
            for ((a, b, tip), m) in eski {
                let (x, y) = (hedef(a), hedef(b));
                if (x, y) != (a, b) {
                    self.birlesme.iliski_aksansiz_tasinan += 1;
                }
                if x != y {
                    *self.iliskiler.entry((x.min(y), x.max(y), tip)).or_default() |= m;
                }
            }
        }

        // 1) Hem eş hem zıt görünen çiftlerde düşük öncelikli olanı at.
        let celisen: Vec<(u32, u32)> = self
            .iliskiler
            .keys()
            .filter(|(a, b, t)| *t == IliskiTipi::EsAnlam && self.iliskiler.contains_key(&(*a, *b, IliskiTipi::ZitAnlam)))
            .map(|(a, b, _)| (*a, *b))
            .collect();
        for (a, b) in celisen {
            let es = en_oncelikli(self.iliskiler[&(a, b, IliskiTipi::EsAnlam)]);
            let zit = en_oncelikli(self.iliskiler[&(a, b, IliskiTipi::ZitAnlam)]);
            if es != zit {
                let atilan = if es < zit { IliskiTipi::ZitAnlam } else { IliskiTipi::EsAnlam };
                self.iliskiler.remove(&(a, b, atilan));
                self.birlesme.iliski_celisen += 1;
            }
        }

        // 2) Kullanılan sözcükleri belirle, katlanmış anahtara göre sıralayıp
        //    kalıcı id ver.
        let mut kullanilan: HashSet<u32> = tanimli.clone();
        for (a, b, _) in self.iliskiler.keys() {
            kullanilan.insert(*a);
            kullanilan.insert(*b);
        }
        kullanilan.extend(self.yazim.keys());
        for (a, b) in self.birlesik.keys() {
            kullanilan.insert(*a);
            kullanilan.insert(*b);
        }
        let mut sirali: Vec<(String, u32)> = kullanilan
            .iter()
            .map(|&id| (duzle_anahtar(&self.kelimeler[id as usize].anahtar), id))
            .collect();
        sirali.sort_by(|x, y| {
            (&x.0, &self.kelimeler[x.1 as usize].anahtar).cmp(&(&y.0, &self.kelimeler[y.1 as usize].anahtar))
        });
        let mut yeni_id: HashMap<u32, i64> = HashMap::with_capacity(sirali.len());
        // Katlanmış anahtar → tanımı olan sözcüklerin kalıcı id'leri.
        let mut duz_madde: HashMap<String, Vec<i64>> = HashMap::new();
        let mut anahtar_madde: HashMap<&str, i64> = HashMap::new();
        {
            let mut ekle =
                tx.prepare("INSERT INTO kelime(id, anahtar, duz, yazim, sira, bayrak) VALUES(?1,?2,?3,?4,?5,?6)")?;
            for (i, (duz, eski)) in sirali.iter().enumerate() {
                let id = i as i64 + 1;
                let k = &self.kelimeler[*eski as usize];
                let sira = self.siklik.get(&k.anahtar).and_then(|s| s.iter().flatten().map(|(sira, _)| *sira).min());
                let (tanimi_var, yazimda) = (tanimli.contains(eski), self.yazim.contains_key(eski));
                // Madde başı ya da yazım listesi sözcüğünde kaynağın yazımı, yoksa ilişkidekiler belirleyicidir.
                let kucuk = k.kucuk_madde || (!tanimi_var && !yazimda && k.kucuk_iliski);
                let yazim = if kucuk { None } else { k.yazim.as_deref() };
                let bayrak = i64::from(tanimi_var) | (i64::from(yazimda) << 1);
                ekle.execute(params![id, k.anahtar, duz, yazim, sira, bayrak])?;
                yeni_id.insert(*eski, id);
                if tanimi_var {
                    duz_madde.entry(duz.clone()).or_default().push(id);
                    anahtar_madde.insert(k.anahtar.as_str(), id);
                }
            }
            let mut ekle = tx.prepare("INSERT INTO kelime_ek(kelime_id, koken, telaffuz, kaynak) VALUES(?1,?2,?3,?4)")?;
            let mut ekler: Vec<(i64, &KelimeEk)> =
                self.kelime_ek.iter().filter(|(id, _)| tanimli.contains(id)).map(|(id, v)| (yeni_id[id], v)).collect();
            ekler.sort_by_key(|(id, _)| *id);
            for (id, (koken, telaffuz, k)) in ekler {
                ekle.execute(params![id, koken, telaffuz, k.bit()])?;
            }
            let mut ekle = tx.prepare("INSERT INTO yazim(kelime_id, ek, kaynak) VALUES(?1,?2,?3)")?;
            let mut satirlar: Vec<(i64, &(Option<String>, u32))> = self.yazim.iter().map(|(id, v)| (yeni_id[id], v)).collect();
            satirlar.sort_by_key(|(id, _)| *id);
            for (id, (ek, m)) in satirlar {
                ekle.execute(params![id, ek, m])?;
            }
            let mut ekle = tx.prepare("INSERT INTO birlesik(kelime_id, hedef_id, kaynak) VALUES(?1,?2,?3)")?;
            let mut satirlar: Vec<(i64, i64, u32)> =
                self.birlesik.iter().map(|((a, b), m)| (yeni_id[a], yeni_id[b], *m)).collect();
            satirlar.sort_unstable();
            for (a, b, m) in satirlar {
                ekle.execute(params![a, b, m])?;
            }
        }

        // 3) Tanımlar (metinler `anlam` tablosunda paylaşılır).
        {
            let mut anlam_ekle = tx.prepare("INSERT INTO anlam(id, metin) VALUES(?1,?2)")?;
            let mut tanim_ekle = tx.prepare(
                "INSERT INTO tanim(kelime_id, tur, sira, anlam_id, kaynak, etiket, ornek, ornek_kaynak) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            )?;
            let mut anlam_idx: HashMap<&str, i64> = HashMap::new();
            let mut satirlar: Vec<(i64, Tur, &Vec<TanimK>)> =
                self.maddeler.iter().map(|((id, tur), l)| (yeni_id[id], *tur, l)).collect();
            satirlar.sort_by_key(|(id, tur, _)| (*id, *tur));
            for (id, tur, liste) in satirlar {
                let mut sirali: Vec<&TanimK> = liste.iter().collect();
                sirali.sort_by_key(|t| (en_oncelikli(t.kaynak), t.no));
                for (i, t) in sirali.into_iter().enumerate() {
                    let sonraki = anlam_idx.len() as i64 + 1;
                    let anlam_id = *anlam_idx.entry(t.metin.as_str()).or_insert(sonraki);
                    if anlam_id == sonraki {
                        anlam_ekle.execute(params![anlam_id, t.metin])?;
                    }
                    let etiket = (!t.etiket.is_empty()).then(|| t.etiket.join(", "));
                    let ornek = (!t.ornek.is_empty()).then(|| {
                        let satirlar: Vec<String> = t
                            .ornek
                            .iter()
                            .map(|o| match &o.yazar {
                                Some(y) => format!("{}\t{}", o.metin, y),
                                None => o.metin.clone(),
                            })
                            .collect();
                        satirlar.join("\n")
                    });
                    tanim_ekle.execute(params![
                        id,
                        tur as u8,
                        i as i64 + 1,
                        anlam_id,
                        t.kaynak,
                        etiket,
                        ornek,
                        t.ornek_kaynak.map(Kaynak::id)
                    ])?;
                }
            }
        }

        // 4) İlişkiler: sırasız çift bir kez, a < b.
        {
            let mut satirlar: Vec<(i64, u8, i64, u32)> = self
                .iliskiler
                .iter()
                .map(|((a, b, tip), m)| {
                    let (x, y) = (yeni_id[a], yeni_id[b]);
                    (x.min(y), *tip as u8, x.max(y), *m)
                })
                .collect();
            satirlar.sort_unstable();
            let mut ekle = tx.prepare("INSERT INTO iliski(a, tip, b, kaynak) VALUES(?1,?2,?3,?4)")?;
            for (a, tip, b, m) in satirlar {
                ekle.execute(params![a, tip, b, m])?;
            }
        }

        // 5) Çekimli biçimler (kökü tanımlı olanlar).
        let mut cekim_duz: HashMap<String, Vec<i64>> = HashMap::new();
        {
            let mut ekle = tx.prepare("INSERT INTO cekim(bicim, kelime_id) VALUES(?1,?2)")?;
            for (bicim, kok) in &self.cekimler {
                match anahtar_madde.get(kok.as_str()) {
                    Some(&id) => {
                        ekle.execute(params![bicim, id])?;
                        cekim_duz.entry(duzle_anahtar(bicim)).or_default().push(id);
                    }
                    None => self.birlesme.cekim_koksuz += 1,
                }
            }
        }

        // 6) Deyimler ve atasözleri + tam metin dizini + sözcük bağları.
        let etkisiz_duz: HashSet<String> = self.etkisiz.keys().map(|k| duzle_anahtar(k)).collect();
        let mut bag_sayisi = 0u32;
        {
            // Tipi hiçbir kaynak bildirmediyse: mastarla bitenler deyim, dört ve
            // daha çok sözcüklü tümceler atasözü, kalanı deyim sayılır.
            let tip_coz = |s: &SozK| -> SozTipi {
                s.tip.map(|t| t.0).unwrap_or_else(|| {
                    let son = s.anahtar.rsplit(' ').next().unwrap_or("");
                    let mastar = son.ends_with("mak") || son.ends_with("mek");
                    if !mastar && s.anahtar.split(' ').count() >= 4 {
                        SozTipi::Atasozu
                    } else {
                        SozTipi::Deyim
                    }
                })
            };
            self.sozler.sort_by(|a, b| (tip_coz(a), &a.anahtar).cmp(&(tip_coz(b), &b.anahtar)));
            let mut soz_ekle = tx.prepare("INSERT INTO soz(id, tip, metin, kaynak) VALUES(?1,?2,?3,?4)")?;
            let mut anlam_ekle =
                tx.prepare("INSERT INTO soz_anlam(soz_id, sira, metin, ornek, kaynak) VALUES(?1,?2,?3,?4,?5)")?;
            let mut fts_ekle = tx.prepare("INSERT INTO soz_fts(rowid, metin, anlam) VALUES(?1,?2,?3)")?;
            let mut bag_ekle = tx.prepare("INSERT OR IGNORE INTO soz_kelime(kelime_id, soz_id) VALUES(?1,?2)")?;
            for (i, s) in self.sozler.iter_mut().enumerate() {
                let id = i as i64 + 1;
                let tip = tip_coz(s);
                let metin = match tip {
                    SozTipi::Deyim => s.metin.clone(),
                    SozTipi::Atasozu => {
                        let mut m = buyut_ilk(&s.metin);
                        if !m.ends_with(['!', '?', '…']) {
                            m.push('.');
                        }
                        m
                    }
                };
                soz_ekle.execute(params![id, tip as u8, metin, s.kaynak])?;
                s.anlamlar.sort_by_key(|a| (en_oncelikli(a.kaynak), a.no));
                let mut anlam_belirtec: Vec<String> = Vec::new();
                for (j, a) in s.anlamlar.iter().enumerate() {
                    anlam_ekle.execute(params![id, j as i64 + 1, a.metin, a.ornek, a.kaynak])?;
                    anlam_belirtec.extend(belirtecler(&a.metin));
                }
                let belirtec = belirtecler(&s.metin);
                fts_ekle.execute(params![id, belirtec.join(" "), anlam_belirtec.join(" ")])?;
                let mut bagli: BTreeSet<i64> = BTreeSet::new();
                for t in &belirtec {
                    if !etkisiz_duz.contains(t) {
                        bagli.extend(kok_adaylari(t, &duz_madde, &cekim_duz));
                    }
                }
                for kid in bagli {
                    bag_sayisi += bag_ekle.execute(params![kid, id])? as u32;
                }
            }
        }

        // 7) Sıklık, etkisiz sözcükler, yazım yanlışları.
        {
            let mut ekle = tx.prepare(
                "INSERT INTO siklik(kelime, derlem_sira, derlem_adet, altyazi_sira, altyazi_adet) VALUES(?1,?2,?3,?4,?5)",
            )?;
            for (k, [d, a]) in &self.siklik {
                ekle.execute(params![k, d.map(|x| x.0), d.map(|x| x.1 as i64), a.map(|x| x.0), a.map(|x| x.1 as i64)])?;
            }
            let mut ekle = tx.prepare("INSERT INTO etkisiz(kelime, kaynak) VALUES(?1,?2)")?;
            for (k, m) in &self.etkisiz {
                ekle.execute(params![k, m])?;
            }
            let cekimli: HashSet<&str> = self.cekimler.iter().map(|(b, _)| b.as_str()).collect();
            let mut ekle = tx.prepare("INSERT INTO yanlis(yanlis, dogru, aciklama, kaynak) VALUES(?1,?2,?3,?4)")?;
            for (y, v) in &self.yanlis {
                // Elle girilen (Katip) ve Vikisözlük'ün açıkça "yanlış" dediği
                // kayıtlar korunur; otomatik liste geçerli sözcüklerle çakışamaz.
                if v.kaynak == Kaynak::StarlangYanlis
                    && (anahtar_madde.contains_key(y.as_str()) || cekimli.contains(y.as_str()))
                {
                    self.birlesme.yanlis_cakisan += 1;
                    continue;
                }
                ekle.execute(params![y, v.dogru, v.aciklama, v.kaynak.bit()])?;
            }
        }

        // 8) Özel adlar ve bulmaca.
        {
            let mut ekle = tx.prepare(
                "INSERT INTO ozel_ad(ad, duz, tur, cinsiyet, koken, soyleyis, anlam, kaynak) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            )?;
            let mut satirlar: Vec<(String, &(u8, String), &OzelAdK)> =
                self.ozel_adlar.iter().map(|(k, v)| (duzle_anahtar(&k.1), k, v)).collect();
            satirlar.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
            for (duz, (tur, _), v) in satirlar {
                let cinsiyet = (v.cinsiyet != 0).then_some(v.cinsiyet);
                ekle.execute(params![v.ad, duz, tur, cinsiyet, v.koken, v.soyleyis, v.anlam, v.kaynak])?;
            }
            let mut ekle = tx.prepare("INSERT INTO bulmaca(soru, cevap, duz, kaynak) VALUES(?1,?2,?3,?4)")?;
            for ((soru, cevap), m) in &self.bulmacalar {
                let duz = format!(" {} {} ", belirtecler(soru).join(" "), belirtecler(cevap).join(" "));
                ekle.execute(params![soru, cevap, duz, m])?;
            }
        }

        // 9) Kaynak tablosu (sayımlar bitmiş tablolardan hesaplanır) ve meta.
        let mut kaynaklar = Vec::new();
        {
            let mut ekle = tx.prepare(
                "INSERT INTO kaynak(id,kod,ad,url,lisans,lisans_url,atif,notlar,tarih,sha256,dahil,madde,tanim,es_anlam,zit_anlam,deyim,atasozu,cekim,siklik,etkisiz,yanlis,yazim,ozel_ad,bulmaca,birlesik,koken)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25,?26)",
            )?;
            for k in Kaynak::HEPSI {
                let bit = k.bit();
                let say = |sql: &str| -> Result<u32, rusqlite::Error> { tx.query_row(sql, [bit], |r| r.get(0)) };
                let son = Sayim {
                    madde: say("SELECT count(*) FROM (SELECT DISTINCT kelime_id, tur FROM tanim WHERE kaynak & ?1)")?,
                    tanim: say("SELECT count(*) FROM tanim WHERE kaynak & ?1")?,
                    es_anlam: say("SELECT count(*) FROM iliski WHERE tip = 1 AND kaynak & ?1")?,
                    zit_anlam: say("SELECT count(*) FROM iliski WHERE tip = 2 AND kaynak & ?1")?,
                    deyim: say("SELECT count(*) FROM soz WHERE tip = 1 AND kaynak & ?1")?,
                    atasozu: say("SELECT count(*) FROM soz WHERE tip = 2 AND kaynak & ?1")?,
                    cekim: match k {
                        Kaynak::Vikisozluk => say("SELECT count(*) FROM cekim WHERE ?1")?,
                        _ => 0,
                    },
                    siklik: match k {
                        Kaynak::Derlemtr => say("SELECT count(*) FROM siklik WHERE derlem_sira IS NOT NULL AND ?1")?,
                        Kaynak::FrequencyWords => say("SELECT count(*) FROM siklik WHERE altyazi_sira IS NOT NULL AND ?1")?,
                        _ => 0,
                    },
                    etkisiz: say("SELECT count(*) FROM etkisiz WHERE kaynak & ?1")?,
                    yanlis: say("SELECT count(*) FROM yanlis WHERE kaynak & ?1")?,
                    yazim: say("SELECT count(*) FROM yazim WHERE kaynak & ?1")?,
                    ozel_ad: say("SELECT count(*) FROM ozel_ad WHERE kaynak & ?1")?,
                    bulmaca: say("SELECT count(*) FROM bulmaca WHERE kaynak & ?1")?,
                    birlesik: say("SELECT count(*) FROM birlesik WHERE kaynak & ?1")?,
                    koken: say("SELECT count(*) FROM kelime_ek WHERE kaynak & ?1")?,
                };
                let b = k.bilgi();
                let dosya = self.dosyalar.get(&k);
                ekle.execute(params![
                    k.id(),
                    b.kod,
                    b.ad,
                    b.url,
                    b.lisans,
                    b.lisans_url,
                    b.atif,
                    b.notlar,
                    dosya.and_then(|d| d.0.as_deref()),
                    dosya.map(|d| d.1.as_str()),
                    dosya.is_some(),
                    son.madde,
                    son.tanim,
                    son.es_anlam,
                    son.zit_anlam,
                    son.deyim,
                    son.atasozu,
                    son.cekim,
                    son.siklik,
                    son.etkisiz,
                    son.yanlis,
                    son.yazim,
                    son.ozel_ad,
                    son.bulmaca,
                    son.birlesik,
                    son.koken
                ])?;
                kaynaklar.push(KaynakOzeti {
                    kod: b.kod,
                    dahil: dosya.is_some(),
                    ham: self.ham.get(&k).copied().unwrap_or_default(),
                    son,
                });
            }
            let mut meta = tx.prepare("INSERT INTO meta(anahtar, deger) VALUES(?1,?2)")?;
            meta.execute(params!["sema_surumu", SEMA_SURUMU.to_string()])?;
            meta.execute(params![
                "lisans",
                "Bu veritabanı bir derlemedir: her kayıt kaynak maskesiyle etiketlidir ve her kaynak kendi lisansını korur (bkz. kaynak tablosu). Bazı yerel kaynakların lisansı belirtilmemiştir. Katip'in kendi kayıtları ve kodu AGPL-3.0'dır."
            ])?;
            meta.execute(params!["cekim_kaynagi", Kaynak::Vikisozluk.kod()])?;
        }

        let say = |sql: &str| -> Result<u32, rusqlite::Error> { tx.query_row(sql, [], |r| r.get(0)) };
        let toplam = Sayim {
            madde: say("SELECT count(*) FROM (SELECT DISTINCT kelime_id, tur FROM tanim)")?,
            tanim: say("SELECT count(*) FROM tanim")?,
            es_anlam: say("SELECT count(*) FROM iliski WHERE tip = 1")?,
            zit_anlam: say("SELECT count(*) FROM iliski WHERE tip = 2")?,
            deyim: say("SELECT count(*) FROM soz WHERE tip = 1")?,
            atasozu: say("SELECT count(*) FROM soz WHERE tip = 2")?,
            cekim: say("SELECT count(*) FROM cekim")?,
            siklik: say("SELECT count(*) FROM siklik")?,
            etkisiz: say("SELECT count(*) FROM etkisiz")?,
            yanlis: say("SELECT count(*) FROM yanlis")?,
            yazim: say("SELECT count(*) FROM yazim")?,
            ozel_ad: say("SELECT count(*) FROM ozel_ad")?,
            bulmaca: say("SELECT count(*) FROM bulmaca")?,
            birlesik: say("SELECT count(*) FROM birlesik")?,
            koken: say("SELECT count(*) FROM kelime_ek")?,
        };
        let kelime = say("SELECT count(*) FROM kelime")?;
        let anlam_metni = say("SELECT count(*) FROM anlam")?;
        tx.commit()?;
        conn.execute_batch("INSERT INTO soz_fts(soz_fts) VALUES('optimize'); ANALYZE; VACUUM;")?;
        drop(conn);
        Ok(Ozet {
            boyut_bayt: std::fs::metadata(yol)?.len(),
            kelime,
            anlam_metni,
            toplam,
            soz_kelime_bagi: bag_sayisi,
            kaynaklar,
            birlesme: self.birlesme,
        })
    }
}

/// Ad çekim ekleri (katlanmış). Kaba bir beyaz listedir; amaç kalıp sözlerdeki
/// çekimli sözcükleri madde başına bağlamaktır, biçimbilimsel çözümleme değil.
const AD_EKLERI: &[&str] = &[
    "i", "u", "a", "e", "in", "un", "im", "um", "imiz", "umuz", "iniz", "unuz", "ini", "unu", "ina", "ine", "una",
    "une", "inda", "inde", "unda", "unde", "indan", "inden", "undan", "unden", "da", "de", "ta", "te", "dan", "den",
    "tan", "ten", "ya", "ye", "yi", "yu", "na", "ne", "ni", "nu", "nin", "nun", "si", "su", "sini", "sunu", "sina",
    "sine", "suna", "sune", "sinda", "sinde", "sunda", "sunde", "sindan", "sinden", "lar", "ler", "lari", "leri",
    "lara", "lere", "larin", "lerin", "larini", "lerini", "larina", "lerine", "larinda", "lerinde", "lardan",
    "lerden", "la", "le", "yla", "yle", "dir", "dur", "tir", "tur",
];

/// Eylem çekim ekleri (katlanmış, gövdeden sonra).
const EYLEM_EKLERI: &[&str] = &[
    "r", "ar", "er", "ir", "ur", "maz", "mez", "di", "du", "ti", "tu", "mis", "mus", "an", "en", "yan", "yen", "ip",
    "up", "yip", "yup", "ince", "unca", "yince", "yunca", "sa", "se", "sin", "sun", "a", "e", "ya", "ye", "ma", "me",
    "acak", "ecek", "yacak", "yecek", "iyor", "uyor", "arak", "erek", "yarak", "yerek", "madan", "meden", "mayan",
    "meyen", "dik", "duk", "tik", "tuk", "digi", "dugu", "tigi", "tugu", "ali", "eli", "arsa", "erse", "irsa",
    "irse", "ursa", "urse", "mazsa", "mezse", "mali", "meli", "malar", "meler",
];

/// Katlanmış bir belirtecin bağlanacağı madde başlarını bulur: önce birebir
/// madde ve bilinen çekimli biçimler; yoksa en uzun "madde + bilinen ek" ayrışımı.
fn kok_adaylari(t: &str, duz_madde: &HashMap<String, Vec<i64>>, cekim_duz: &HashMap<String, Vec<i64>>) -> Vec<i64> {
    let mut sonuc: Vec<i64> = Vec::new();
    if let Some(v) = duz_madde.get(t) {
        sonuc.extend(v);
    }
    if let Some(v) = cekim_duz.get(t) {
        sonuc.extend(v);
    }
    if !sonuc.is_empty() || !t.is_ascii() {
        return sonuc;
    }
    for kes in (2..t.len()).rev() {
        let (govde, ek) = t.split_at(kes);
        if AD_EKLERI.contains(&ek) {
            // Yumuşamış gövde: kitab-ı → kitap, ayağ-ı → ayak
            let sert = match govde.as_bytes()[govde.len() - 1] {
                b'b' => Some('p'),
                b'd' => Some('t'),
                b'g' => Some('k'),
                _ => None,
            }
            .map(|c| format!("{}{}", &govde[..govde.len() - 1], c));
            for aday in [Some(govde.to_string()), sert].into_iter().flatten() {
                if let Some(v) = duz_madde.get(&aday) {
                    sonuc.extend(v);
                }
            }
        }
        if EYLEM_EKLERI.contains(&ek) {
            // Yumuşamış eylem gövdesi: gid-er → git-mek
            let sert = govde.strip_suffix('d').map(|g| format!("{g}t"));
            for aday in [Some(govde.to_string()), sert].into_iter().flatten() {
                for mastar in ["mak", "mek"] {
                    if let Some(v) = duz_madde.get(&format!("{aday}{mastar}")) {
                        sonuc.extend(v);
                    }
                }
            }
        }
        if !sonuc.is_empty() {
            break;
        }
    }
    sonuc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kok_adaylari_ekleri_ayirir() {
        let mut m: HashMap<String, Vec<i64>> = HashMap::new();
        for (i, k) in ["goz", "gozluk", "kitap", "ayak", "olmak", "gitmek", "gozde"].iter().enumerate() {
            m.insert(k.to_string(), vec![i as i64 + 1]);
        }
        let mut c: HashMap<String, Vec<i64>> = HashMap::new();
        c.insert("gozden".into(), vec![1]);
        assert_eq!(kok_adaylari("goz", &m, &c), [1]);
        assert_eq!(kok_adaylari("gozu", &m, &c), [1]);
        // Bilinen çekim, "gözde + n" gibi yanlış ayrışımın önüne geçer.
        assert_eq!(kok_adaylari("gozden", &m, &c), [1]);
        assert_eq!(kok_adaylari("gozlugu", &m, &c), [2]);
        assert_eq!(kok_adaylari("kitabi", &m, &c), [3]);
        assert_eq!(kok_adaylari("ayagina", &m, &c), [4]);
        assert_eq!(kok_adaylari("olur", &m, &c), [5]);
        assert_eq!(kok_adaylari("gider", &m, &c), [6]);
        assert!(kok_adaylari("xyz", &m, &c).is_empty());
    }

    #[test]
    fn tanim_bicimi() {
        assert_eq!(tanim_bicimle("  görme organı. "), "Görme organı");
        assert_eq!(tanim_bicimle("ışık veren şey:"), "Işık veren şey");
        assert_eq!(tanim_bicimle("Bir. İki."), "Bir. İki.");
        assert_eq!(tanim_bicimle("vb..."), "Vb...");
    }

    #[test]
    fn madde_gecerliligi() {
        assert!(gecerli_madde("göz atmak"));
        assert!(gecerli_madde("st. kitts ve nevis"));
        assert!(!gecerli_madde("a b c d e f"));
        assert!(!gecerli_madde("(özel isim)"));
        assert!(!gecerli_madde("123"));
        assert!(gecerli_iliski_kelimesi("çabuk"));
        assert!(!gecerli_iliski_kelimesi("1.000.000"));
        assert!(!gecerli_iliski_kelimesi("aritmetik, dil bilimi"));
    }
}
