//! Veritabanı şeması, sabit kodlar (kaynak, sözcük türü, ilişki tipi) ve
//! kaynakların lisans/atıf bilgileri.

use crate::metin::duzle;
use serde::{Deserialize, Serialize};

/// Şema sürümü; `meta.sema_surumu` ile karşılaştırılır.
pub const SEMA_SURUMU: u32 = 2;

/// Veri kaynakları. Sayısal değer hem birleştirme önceliğidir (küçük = yüksek
/// öncelik) hem de kayıtlardaki `kaynak` bit maskesindeki bit sırasıdır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Kaynak {
    /// Elle yazılmış `veri/yerel/*.tsv` listeleri.
    Katip = 0,
    WordDataCsv = 1,
    SozlukXml = 2,
    Kenet = 3,
    Vikisozluk = 4,
    DeyimlerSql = 5,
    AtasozuDeyim = 6,
    EsAnlam = 7,
    BulmacaSql = 8,
    TurkceSozlukSql = 9,
    AtasozleriTxt = 10,
    AtasozleriJson = 11,
    Derlemtr = 12,
    FrequencyWords = 13,
    Trstop = 14,
    StarlangYanlis = 15,
    ImlaKilavuzu = 16,
    KelimeListesi = 17,
    KelimeListesi2 = 18,
    ErkekIsimler = 19,
    KadinIsimler = 20,
    TumIsimler = 21,
    IsimlerSozlugu = 22,
    YerIsimleri = 23,
    YoreselKelimeler = 24,
    /// `veri/yerel/mythes-tr/*.tsv`: mythes-tr'den süzülmüş eş/zıt anlam çiftleri.
    MythesTr = 25,
    /// `veri/yerel/conceptnet/*.tsv`: ConceptNet'ten süzülmüş eş/zıt anlam çiftleri.
    ConceptNet = 26,
}

/// Bir kaynağın değişmeyen tanıtım, lisans ve atıf bilgisi.
#[derive(Debug, Clone, Copy)]
pub struct KaynakBilgisi {
    pub kod: &'static str,
    pub ad: &'static str,
    /// İndirme adresi; yerel dosyalar için depo içi yol.
    pub url: &'static str,
    pub lisans: &'static str,
    pub lisans_url: &'static str,
    pub atif: &'static str,
    pub notlar: &'static str,
}

const BY_SA: (&str, &str) = ("CC BY-SA 4.0", "https://creativecommons.org/licenses/by-sa/4.0/");
const MIT: (&str, &str) = ("MIT", "https://opensource.org/license/mit");
/// Proje sahibinin verdiği, lisansı belgelenmemiş yerel dosyalar.
pub const LISANS_BELIRSIZ: &str = "belirtilmemiş — proje sahibi inceleyecek";
const TDK_KOKEN: &str = "TDK Güncel Türkçe Sözlük / Yazım Kılavuzu biçiminde yerel derleme; asıl köken ve lisans belgelenmemiştir.";
const YEREL_KOKEN: &str = "Yerel derleme, köken belirtilmemiş.";

const fn b(
    kod: &'static str,
    ad: &'static str,
    url: &'static str,
    lisans: (&'static str, &'static str),
    atif: &'static str,
    notlar: &'static str,
) -> KaynakBilgisi {
    KaynakBilgisi { kod, ad, url, lisans: lisans.0, lisans_url: lisans.1, atif, notlar }
}

const fn ham(kod: &'static str, dosya: &'static str, url: &'static str, atif: &'static str, notlar: &'static str) -> KaynakBilgisi {
    KaynakBilgisi { kod, ad: dosya, url, lisans: LISANS_BELIRSIZ, lisans_url: "", atif, notlar }
}

const BILGILER: [KaynakBilgisi; 27] = [
    b("katip", "Katip", "veri/yerel/*.tsv", ("AGPL-3.0", "https://www.gnu.org/licenses/agpl-3.0.html"),
      "Katip projesinin kendi sözcük, deyim, atasözü ve yazım listeleri (Katip katkıcıları).",
      "Depodaki elle yazılmış veri/yerel/*.tsv dosyaları; birleştirmede en yüksek öncelik."),
    ham("word-data-csv", "word_data_all.csv", "veri/yerel/ham/word_data_all.csv.gz", TDK_KOKEN,
      "sozluk.gov.tr yanıt biçiminde sözlük dökümü: tanım, tür, örnek (yazarıyla), köken, söyleyiş, birleşikler, deyim/atasözü maddeleri."),
    ham("sozluk-xml", "sozluk.xml", "veri/yerel/ham/sozluk.xml.gz", TDK_KOKEN,
      "Daha eski bir sözlük dışa aktarımı; word_data_all.csv ile büyük ölçüde örtüşür ve ona göre tekilleştirilir."),
    b("kenet", "KeNet Türkçe WordNet", "https://raw.githubusercontent.com/StarlangSoftware/TurkishWordNet/master/kenet.xml", BY_SA,
      "KeNet Türkçe WordNet, Starlang Yazılım (Olcay Taner Yıldız ve ark.), https://github.com/StarlangSoftware/TurkishWordNet. Değiştirilerek kullanılmıştır.",
      "Depo README'si veri dosyalarının CC BY-SA 4.0 ile lisanslandığını söyler; kenet.xml başlığındaki license=\"GPL-3\" özniteliği ve depodaki LICENSE dosyası ise GPL-3.0 der. Burada README'deki veri lisansı esas alınmıştır."),
    b("vikisozluk", "Vikisözlük (Türkçe Vikisözlük)", "https://kaikki.org/trwiktionary/raw-wiktextract-data.jsonl.gz", BY_SA,
      "Vikisözlük katkıcıları, https://tr.wiktionary.org. Wiktextract (Tatu Ylonen) ile çıkarılmış kaikki.org dökümünden ve atasözü sayfalarının ham vikimetninden alınmış, değiştirilerek kullanılmıştır.",
      "kaikki.org dökümünde yalnızca lang_code == \"tr\" kayıtları; çekim tabloları ve yalnızca çekimli biçim olan sayfalar madde olarak alınmaz (biçim→kök eşlemesi olarak tutulur). Ek dosya: veri/yerel/ham/atasozleri_ham.csv (atasözü sayfalarının vikimetni)."),
    ham("deyimler-sql", "deyimler.sql", "veri/yerel/ham/deyimler.sql", YEREL_KOKEN, "Deyimler: anlam + örnek cümle (MySQL dökümü)."),
    b("atasozu-deyim", "Kreb1907/turkish-proverbs-idioms", "https://huggingface.co/datasets/Kreb1907/turkish-proverbs-idioms/resolve/main/data/train.csv",
      ("CC BY 4.0", "https://creativecommons.org/licenses/by/4.0/"),
      "Kreb1907, \"turkish-proverbs-idioms\" veri kümesi, https://huggingface.co/datasets/Kreb1907/turkish-proverbs-idioms. Değiştirilerek kullanılmıştır.",
      "Yalnızca Türkçe metin ve Türkçe anlam sütunları alınır."),
    b("es-anlam", "agmmnn/turkish-thesaurus-synonyms-antonyms", "https://huggingface.co/datasets/agmmnn/turkish-thesaurus-synonyms-antonyms/resolve/main/final_thesaurus.json", BY_SA,
      "agmmnn, \"turkish-thesaurus-synonyms-antonyms\" veri kümesi, https://huggingface.co/datasets/agmmnn/turkish-thesaurus-synonyms-antonyms. Değiştirilerek kullanılmıştır.",
      "Verinin asıl kökeni belirtilmemiştir; yalnızca tamamlayıcı eş/zıt anlam çiftleri için, düşük öncelikle kullanılır."),
    ham("bulmaca-sql", "bulmaca.sql", "veri/yerel/ham/bulmaca.sql", YEREL_KOKEN,
      "Bulmaca soruları ve yanıtları; tek sözcüklü sorularda soru↔yanıt düşük öncelikli eş anlam ilişkisi olarak da eklenir."),
    ham("turkce-sozluk-sql", "turkce_sozluk.sql", "veri/yerel/ham/turkce_sozluk.sql", YEREL_KOKEN,
      "Sözcük → ilk anlam listesi; türsüz ve düşük nitelikli olduğundan en düşük öncelikli tanım kaynağıdır ('yok' satırları atlanır)."),
    ham("atasozleri-txt", "atasozleri.txt", "veri/yerel/ham/atasozleri.txt", YEREL_KOKEN, "Atasözü metinleri (anlamsız)."),
    ham("atasozleri-json", "DATA.json", "veri/yerel/ham/DATA.json", YEREL_KOKEN, "Atasözü metinleri (anlamsız)."),
    b("derlemtr", "DerlemTR 2016 (en sık 10.000 sözcük)", "https://raw.githubusercontent.com/ahmetax/trstop/HEAD/dosyalar/derlemtr2016-10000.txt", MIT,
      "DERLEMTR, Copyright (c) 2016 Ahmet Aksoy, https://github.com/ahmetax/derlemtr (MIT Lisansı).", "Yüzey biçimlerinin sıklık sırası ve sayısı."),
    b("frequency-words", "hermitdave/FrequencyWords 2018 (tr, 50k)", "https://raw.githubusercontent.com/hermitdave/FrequencyWords/HEAD/content/2018/tr/tr_50k.txt", BY_SA,
      "Hermit Dave, FrequencyWords, https://github.com/hermitdave/FrequencyWords (içerik CC BY-SA 4.0); OpenSubtitles 2018 / OPUS derleminden üretilmiştir.",
      "Alt yazı derlemine dayalı yüzey biçimi sıklıkları."),
    b("trstop", "ahmetax/trstop (Türkçe etkisiz sözcükler)", "https://raw.githubusercontent.com/ahmetax/trstop/HEAD/dosyalar/turkce-stop-words", MIT,
      "trstop, Copyright (c) Ahmet Aksoy, https://github.com/ahmetax/trstop (MIT Lisansı).", ""),
    b("starlang-yanlis", "Starlang Dictionary: turkish_misspellings.txt", "https://raw.githubusercontent.com/StarlangSoftware/Dictionary/HEAD/src/main/resources/turkish_misspellings.txt",
      ("GPL-3.0", "https://www.gnu.org/licenses/gpl-3.0.html"),
      "Starlang Yazılım, Dictionary, https://github.com/StarlangSoftware/Dictionary (GPL-3.0). Süzülerek kullanılmıştır.",
      "Yalnızca harflerden oluşan, aksan eksikliğinden ibaret olmayan ve geçerli bir madde başıyla çakışmayan yanlış→doğru çiftleri alınır."),
    ham("imla-kilavuzu", "imla_kilavuzu.txt", "veri/yerel/ham/imla_kilavuzu.txt", TDK_KOKEN, "Yazım kılavuzu madde başları ve ek ipuçları (ör. \"abacılık,-ğı\")."),
    ham("kelimelistesi", "kelimelistesi.txt", "veri/yerel/ham/kelimelistesi.txt", TDK_KOKEN, "Madde başı listesi."),
    ham("kelime-listesi", "Kelime_Listesi.txt", "veri/yerel/ham/Kelime_Listesi.txt", TDK_KOKEN, "Madde başı listesi."),
    ham("erkek-isimler", "erkek_isimler.txt", "veri/yerel/ham/erkek_isimler.txt", YEREL_KOKEN, "Erkek kişi adları."),
    ham("kadin-isimler", "kadin_isimler.txt", "veri/yerel/ham/kadin_isimler.txt", YEREL_KOKEN, "Kadın kişi adları."),
    ham("tum-isimler", "tum_isimler.txt", "veri/yerel/ham/tum_isimler.txt", YEREL_KOKEN, "Kişi adları (cinsiyet belirtilmemiş)."),
    ham("isimler-sozlugu", "Türkçe İsimler Sözlüğü.xlsx", "veri/yerel/ham/Türkçe İsimler Sözlüğü.xlsx",
      "Kişi adları sözlüğü biçiminde yerel derleme (ad, köken, cinsiyet, söyleyiş, anlam); asıl köken ve lisans belgelenmemiştir.", "Kişi adları ve anlamları."),
    ham("yer-isimleri", "yer_isimleri.txt", "veri/yerel/ham/yer_isimleri.txt", YEREL_KOKEN, "İl, ilçe, köy ve mahalle adları (büyük harfli liste; gösterim için baş harfleri büyütülür)."),
    b("yoresel-kelimeler", "yoresel_kelimeler_seed.ts", "https://github.com/erhanmeydan/yoresel-kelimeler/blob/develop/scripts/seed-entries.ts",
      ("MIT (depo); veri kökeni ayrıca incelenmeli", "https://github.com/erhanmeydan/yoresel-kelimeler/blob/develop/LICENSE"),
      "erhanmeydan/yoresel-kelimeler (Yöresel Kelimeler Haritası), https://github.com/erhanmeydan/yoresel-kelimeler (MIT). Örnek kayıtlar değiştirilerek kullanılmıştır.",
      "Deponun örnek (seed) kayıtları: il bilgili yöresel kelime, deyim ve atasözleri. Depo README'si bu kayıtların \"TDK Yöresel Ağız Sözlüğü ve kültürel kaynaklardan\" derlendiğini söyler. Kayıtlar \"yöresel\" ve il adı etiketiyle, en düşük öncelikle eklenir. Dosya: veri/yerel/ham/yoresel_kelimeler_seed.ts"),
    b("mythes-tr", "mythes-tr (Türkçe Eşanlamlılar Sözlüğü)", "https://github.com/maidis/mythes-tr",
      ("LGPL-2.1", "https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html"),
      "mythes-tr katkıcıları, https://github.com/maidis/mythes-tr (LGPL-2.1). Süzülerek ve değiştirilerek kullanılmıştır.",
      "Süzülmüş ve elle gözden geçirilmiş eş/zıt anlam çiftleri (RESEARCH.md, bölüm 7.2–7.3); düşük öncelikle kullanılır. Yalnızca projenin Vikisözlük kökenli `viki_rels.txt` dosyasında geçen çiftler alınmıştır. Dosyalar: veri/yerel/mythes-tr/*.tsv"),
    b("conceptnet", "ConceptNet 5.7", "https://s3.amazonaws.com/conceptnet/downloads/2019/edges/conceptnet-assertions-5.7.0.csv.gz", BY_SA,
      "Bu veri ConceptNet 5'ten bilgi içerir (https://conceptnet.io, CC BY-SA 4.0): Robyn Speer, Joshua Chin, Catherine Havasi ve ConceptNet katkıcıları. Süzülerek ve değiştirilerek kullanılmıştır.",
      "Türkçe Synonym/Antonym kenarlarından süzülmüş ve elle gözden geçirilmiş çiftler (RESEARCH.md, bölüm 7.2–7.3); düşük öncelikle kullanılır. Dosyalar: veri/yerel/conceptnet/*.tsv"),
];

impl Kaynak {
    pub const HEPSI: [Kaynak; 27] = [
        Kaynak::Katip,
        Kaynak::WordDataCsv,
        Kaynak::SozlukXml,
        Kaynak::Kenet,
        Kaynak::Vikisozluk,
        Kaynak::DeyimlerSql,
        Kaynak::AtasozuDeyim,
        Kaynak::EsAnlam,
        Kaynak::BulmacaSql,
        Kaynak::TurkceSozlukSql,
        Kaynak::AtasozleriTxt,
        Kaynak::AtasozleriJson,
        Kaynak::Derlemtr,
        Kaynak::FrequencyWords,
        Kaynak::Trstop,
        Kaynak::StarlangYanlis,
        Kaynak::ImlaKilavuzu,
        Kaynak::KelimeListesi,
        Kaynak::KelimeListesi2,
        Kaynak::ErkekIsimler,
        Kaynak::KadinIsimler,
        Kaynak::TumIsimler,
        Kaynak::IsimlerSozlugu,
        Kaynak::YerIsimleri,
        Kaynak::YoreselKelimeler,
        Kaynak::MythesTr,
        Kaynak::ConceptNet,
    ];

    pub fn id(self) -> u8 {
        self as u8
    }

    /// Kayıtlardaki `kaynak` maskesinde bu kaynağa karşılık gelen bit.
    pub fn bit(self) -> u32 {
        1 << (self as u8)
    }

    pub fn kod(self) -> &'static str {
        self.bilgi().kod
    }

    pub fn koddan(kod: &str) -> Option<Kaynak> {
        Self::HEPSI.into_iter().find(|k| k.kod() == kod)
    }

    pub fn bilgi(self) -> KaynakBilgisi {
        BILGILER[self as usize]
    }

    /// Lisansı belgelenmemiş, proje sahibince verilmiş yerel dosya mı?
    pub fn lisansi_belirsiz(self) -> bool {
        self.bilgi().lisans == LISANS_BELIRSIZ
    }
}

/// Bir bit maskesini öncelik sırasına göre kaynak listesine açar.
pub fn maskeden(maske: u32) -> Vec<Kaynak> {
    Kaynak::HEPSI.into_iter().filter(|k| maske & k.bit() != 0).collect()
}

/// Sözcük türü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[repr(u8)]
pub enum Tur {
    Ad = 1,
    Eylem = 2,
    Sifat = 3,
    Zarf = 4,
    Zamir = 5,
    Edat = 6,
    Baglac = 7,
    Unlem = 8,
    OzelAd = 9,
    Kisaltma = 10,
    Sayi = 11,
    Ifade = 12,
    /// Türü bilinmeyen (kaynakta belirtilmemiş).
    Diger = 13,
}

impl Tur {
    pub const HEPSI: [Tur; 13] = [
        Tur::Ad,
        Tur::Eylem,
        Tur::Sifat,
        Tur::Zarf,
        Tur::Zamir,
        Tur::Edat,
        Tur::Baglac,
        Tur::Unlem,
        Tur::OzelAd,
        Tur::Kisaltma,
        Tur::Sayi,
        Tur::Ifade,
        Tur::Diger,
    ];

    pub fn koddan(kod: i64) -> Tur {
        Self::HEPSI.into_iter().find(|t| *t as i64 == kod).unwrap_or(Tur::Diger)
    }

    /// Arayüzde gösterilecek Türkçe ad.
    pub fn ad(self) -> &'static str {
        match self {
            Tur::Ad => "ad",
            Tur::Eylem => "eylem",
            Tur::Sifat => "sıfat",
            Tur::Zarf => "zarf",
            Tur::Zamir => "zamir",
            Tur::Edat => "edat",
            Tur::Baglac => "bağlaç",
            Tur::Unlem => "ünlem",
            Tur::OzelAd => "özel ad",
            Tur::Kisaltma => "kısaltma",
            Tur::Sayi => "sayı",
            Tur::Ifade => "ifade",
            Tur::Diger => "diğer",
        }
    }

    /// Serbest yazılmış bir tür adını (ör. "isim", "Ön ad", "fiil", "n") çözer.
    pub fn coz(s: &str) -> Option<Tur> {
        Some(match duzle(s).as_str() {
            "ad" | "isim" | "n" | "noun" => Tur::Ad,
            "eylem" | "fiil" | "v" | "verb" | "yardimci fiil" => Tur::Eylem,
            "sifat" | "on ad" | "onad" | "a" | "adj" => Tur::Sifat,
            "zarf" | "belirtec" | "r" | "adv" => Tur::Zarf,
            "zamir" | "adil" | "pron" => Tur::Zamir,
            "edat" | "ilgec" | "p" => Tur::Edat,
            "baglac" | "c" | "conj" => Tur::Baglac,
            "unlem" | "i" | "intj" => Tur::Unlem,
            "ozel ad" | "ozel isim" | "name" => Tur::OzelAd,
            "kisaltma" | "abbrev" => Tur::Kisaltma,
            "sayi" | "sayi adi" | "num" => Tur::Sayi,
            "ifade" | "phrase" => Tur::Ifade,
            "diger" => Tur::Diger,
            _ => return None,
        })
    }
}

/// Sözcükler arası ilişki tipi. İkisi de simetriktir; çift bir kez saklanır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[repr(u8)]
pub enum IliskiTipi {
    EsAnlam = 1,
    ZitAnlam = 2,
}

/// Kalıp söz tipi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[repr(u8)]
pub enum SozTipi {
    Deyim = 1,
    Atasozu = 2,
}

impl SozTipi {
    pub fn koddan(kod: i64) -> SozTipi {
        if kod == 2 {
            SozTipi::Atasozu
        } else {
            SozTipi::Deyim
        }
    }

    pub fn coz(s: &str) -> Option<SozTipi> {
        match duzle(s).as_str() {
            "deyim" | "idiom" => Some(SozTipi::Deyim),
            "atasozu" | "proverb" => Some(SozTipi::Atasozu),
            _ => None,
        }
    }
}

/// Özel ad türü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[repr(u8)]
pub enum OzelAdTuru {
    Kisi = 1,
    Yer = 2,
}

/// Kişi adının cinsiyeti (bit alanı: erkek | kadın = üniseks).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[repr(u8)]
pub enum Cinsiyet {
    Erkek = 1,
    Kadin = 2,
    Uniseks = 3,
}

impl Cinsiyet {
    pub fn koddan(kod: i64) -> Option<Cinsiyet> {
        match kod {
            1 => Some(Cinsiyet::Erkek),
            2 => Some(Cinsiyet::Kadin),
            3 => Some(Cinsiyet::Uniseks),
            _ => None,
        }
    }
}

/// Veritabanı şeması. Tüm anahtarlar tam sayıdır; metin yalnızca bir kez
/// saklanır (tanım metinleri `anlam` tablosunda paylaşılır).
pub const SEMA: &str = r#"
-- Anahtar/değer üst verisi (sema_surumu, lisans notu...).
CREATE TABLE meta(
  anahtar TEXT PRIMARY KEY,
  deger   TEXT NOT NULL
) WITHOUT ROWID;

-- Kaynaklar. id = öncelik = kaynak maskesindeki bit sırası (maske & (1<<id)).
CREATE TABLE kaynak(
  id         INTEGER PRIMARY KEY,
  kod        TEXT NOT NULL,
  ad         TEXT NOT NULL,
  url        TEXT NOT NULL,
  lisans     TEXT NOT NULL,
  lisans_url TEXT NOT NULL,
  atif       TEXT NOT NULL,
  notlar     TEXT NOT NULL,
  tarih      TEXT,              -- indirilme tarihi (YYYY-AA-GG); yerel dosyada NULL
  sha256     TEXT,              -- kaynak dosyanın özeti
  dahil      INTEGER NOT NULL,  -- bu derlemeye katıldı mı (0/1)
  madde      INTEGER NOT NULL DEFAULT 0,  -- katkıda bulunduğu (kelime, tür) sayısı
  tanim      INTEGER NOT NULL DEFAULT 0,
  es_anlam   INTEGER NOT NULL DEFAULT 0,  -- çift sayısı
  zit_anlam  INTEGER NOT NULL DEFAULT 0,
  deyim      INTEGER NOT NULL DEFAULT 0,
  atasozu    INTEGER NOT NULL DEFAULT 0,
  cekim      INTEGER NOT NULL DEFAULT 0,
  siklik     INTEGER NOT NULL DEFAULT 0,
  etkisiz    INTEGER NOT NULL DEFAULT 0,
  yanlis     INTEGER NOT NULL DEFAULT 0,
  yazim      INTEGER NOT NULL DEFAULT 0,
  ozel_ad    INTEGER NOT NULL DEFAULT 0,
  bulmaca    INTEGER NOT NULL DEFAULT 0,
  birlesik   INTEGER NOT NULL DEFAULT 0,
  koken      INTEGER NOT NULL DEFAULT 0
);

-- Sözcükler: madde başları, yazım listesi sözcükleri ve ilişki uçları.
-- anahtar = Türkçe normalleştirilmiş biçim (tekil), duz = ASCII'ye katlanmış
-- arama anahtarı, yazim = anahtardan farklıysa gösterim biçimi (ör. "Ankara"),
-- sira = birleşik sıklık sırası, bayrak: 1 = tanımı var, 2 = yazım listesinde.
CREATE TABLE kelime(
  id      INTEGER PRIMARY KEY,
  anahtar TEXT NOT NULL,
  duz     TEXT NOT NULL,
  yazim   TEXT,
  sira    INTEGER,
  bayrak  INTEGER NOT NULL
);
CREATE INDEX kelime_duz ON kelime(duz);

-- Madde başının kökeni ve söyleyişi.
CREATE TABLE kelime_ek(
  kelime_id INTEGER PRIMARY KEY,
  koken     TEXT,
  telaffuz  TEXT,
  kaynak    INTEGER NOT NULL
) WITHOUT ROWID;

-- Tanım metinleri (aynı metin birden çok maddede paylaşılır).
CREATE TABLE anlam(
  id    INTEGER PRIMARY KEY,
  metin TEXT NOT NULL
);

-- Tanımlar. Bir madde = (kelime_id, tur); sira = madde içi anlam numarası.
-- kaynak = bu tanımı veren tüm kaynakların maskesi; ornek = '\n' ile ayrılmış
-- örnekler (her satır "cümle" ya da "cümle<TAB>yazar"), ornek_kaynak =
-- örneklerin geldiği kaynağın id'si; etiket = ", " ile ayrılmış etiketler.
CREATE TABLE tanim(
  kelime_id    INTEGER NOT NULL,
  tur          INTEGER NOT NULL,
  sira         INTEGER NOT NULL,
  anlam_id     INTEGER NOT NULL,
  kaynak       INTEGER NOT NULL,
  etiket       TEXT,
  ornek        TEXT,
  ornek_kaynak INTEGER,
  PRIMARY KEY(kelime_id, tur, sira)
) WITHOUT ROWID;
-- Aynı tanımı paylaşan sözcükler (anlam düzeyinde eş anlamlılar) için.
CREATE INDEX tanim_anlam ON tanim(anlam_id);

-- Eş (tip=1) ve zıt (tip=2) anlam ilişkileri. Simetrik; her sırasız çift
-- a < b olacak şekilde bir kez saklanır. kaynak = kaynak maskesi.
CREATE TABLE iliski(
  a      INTEGER NOT NULL,
  tip    INTEGER NOT NULL,
  b      INTEGER NOT NULL,
  kaynak INTEGER NOT NULL,
  PRIMARY KEY(a, tip, b)
) WITHOUT ROWID;
CREATE INDEX iliski_b ON iliski(b, tip);

-- Madde başı → kaynağın açıkça listelediği birleşik sözler.
CREATE TABLE birlesik(
  kelime_id INTEGER NOT NULL,
  hedef_id  INTEGER NOT NULL,
  kaynak    INTEGER NOT NULL,
  PRIMARY KEY(kelime_id, hedef_id)
) WITHOUT ROWID;

-- Yazım listesi: sözcük ve varsa ek ipucu ("-ğı").
CREATE TABLE yazim(
  kelime_id INTEGER PRIMARY KEY,
  ek        TEXT,
  kaynak    INTEGER NOT NULL
) WITHOUT ROWID;

-- Deyimler (tip=1) ve atasözleri (tip=2).
CREATE TABLE soz(
  id     INTEGER PRIMARY KEY,
  tip    INTEGER NOT NULL,
  metin  TEXT NOT NULL,
  kaynak INTEGER NOT NULL
);
CREATE TABLE soz_anlam(
  soz_id INTEGER NOT NULL,
  sira   INTEGER NOT NULL,
  metin  TEXT NOT NULL,
  ornek  TEXT,
  kaynak INTEGER NOT NULL,
  PRIMARY KEY(soz_id, sira)
) WITHOUT ROWID;

-- Madde başı → içinde geçtiği deyim/atasözleri.
CREATE TABLE soz_kelime(
  kelime_id INTEGER NOT NULL,
  soz_id    INTEGER NOT NULL,
  PRIMARY KEY(kelime_id, soz_id)
) WITHOUT ROWID;

-- Deyim/atasözü tam metin dizini. İçeriksizdir (rowid = soz.id); sütunlara
-- ASCII'ye katlanmış belirteçler yazılır, sorgular da aynı biçimde katlanır.
CREATE VIRTUAL TABLE soz_fts USING fts5(
  metin, anlam,
  content='',
  tokenize='unicode61 remove_diacritics 0',
  prefix='2 3'
);

-- Çekimli biçim → madde başı (kaynak: Vikisözlük "form-of" sayfaları).
CREATE TABLE cekim(
  bicim     TEXT NOT NULL,
  kelime_id INTEGER NOT NULL,
  PRIMARY KEY(bicim, kelime_id)
) WITHOUT ROWID;

-- Yüzey biçimi sıklıkları; iki derlem ayrı tutulur.
CREATE TABLE siklik(
  kelime       TEXT PRIMARY KEY,
  derlem_sira  INTEGER,
  derlem_adet  INTEGER,
  altyazi_sira INTEGER,
  altyazi_adet INTEGER
) WITHOUT ROWID;

-- Etkisiz (stop) sözcükler.
CREATE TABLE etkisiz(
  kelime TEXT PRIMARY KEY,
  kaynak INTEGER NOT NULL
) WITHOUT ROWID;

-- Sık yapılan yazım yanlışları.
CREATE TABLE yanlis(
  yanlis   TEXT PRIMARY KEY,
  dogru    TEXT NOT NULL,
  aciklama TEXT,
  kaynak   INTEGER NOT NULL
) WITHOUT ROWID;

-- Özel adlar: tur 1 = kişi, 2 = yer. cinsiyet: 1 erkek, 2 kadın, 3 üniseks.
CREATE TABLE ozel_ad(
  id       INTEGER PRIMARY KEY,
  ad       TEXT NOT NULL,
  duz      TEXT NOT NULL,
  tur      INTEGER NOT NULL,
  cinsiyet INTEGER,
  koken    TEXT,
  soyleyis TEXT,
  anlam    TEXT,
  kaynak   INTEGER NOT NULL
);
CREATE INDEX ozel_ad_duz ON ozel_ad(duz);

-- Bulmaca soruları. duz = soru ve yanıtların katlanmış belirteçleri
-- (başta/sonda/arada tek boşlukla), ön ek araması için.
CREATE TABLE bulmaca(
  id     INTEGER PRIMARY KEY,
  soru   TEXT NOT NULL,
  cevap  TEXT NOT NULL,
  duz    TEXT NOT NULL,
  kaynak INTEGER NOT NULL
);
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kaynak_kodlari_tekil_ve_sirali() {
        for (i, k) in Kaynak::HEPSI.into_iter().enumerate() {
            assert_eq!(k.id() as usize, i);
            assert_eq!(Kaynak::koddan(k.kod()), Some(k));
            assert!(!k.bilgi().atif.is_empty() && !k.bilgi().lisans.is_empty());
        }
        assert_eq!(maskeden(Kaynak::Kenet.bit() | Kaynak::Vikisozluk.bit()), vec![Kaynak::Kenet, Kaynak::Vikisozluk]);
        // Lisansı belgelenmemiş yerel dosyalar açık lisanslı gösterilmez.
        assert!(Kaynak::WordDataCsv.lisansi_belirsiz() && Kaynak::ImlaKilavuzu.lisansi_belirsiz());
        assert!(!Kaynak::Katip.lisansi_belirsiz() && !Kaynak::Kenet.lisansi_belirsiz());
        assert_eq!(Kaynak::HEPSI.into_iter().filter(|k| k.lisansi_belirsiz()).count(), 15);
    }

    #[test]
    fn tur_cozumleme() {
        assert_eq!(Tur::coz("İsim"), Some(Tur::Ad));
        assert_eq!(Tur::coz("Ön ad"), Some(Tur::Sifat));
        assert_eq!(Tur::coz("BELİRTEÇ"), Some(Tur::Zarf));
        assert_eq!(Tur::coz("sıfat"), Some(Tur::Sifat));
        assert_eq!(Tur::coz("xyz"), None);
        for t in Tur::HEPSI {
            assert_eq!(Tur::koddan(t as i64), t);
            assert_eq!(Tur::coz(t.ad()), Some(t));
        }
    }
}
