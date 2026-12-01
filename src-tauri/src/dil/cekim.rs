//! Çekim tabloları (`dil_cekimle`): ad soylularda hâl ve iyelik, fiillerde
//! zaman/kip × kişi × olumlu/olumsuz.

use akana_core::{MorphParse, PrimaryPos, TurkishMorphology};
use serde::Serialize;

use super::etiket::tur_adi;
use super::{cok_uzun, kucuk, motor, temizle};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CekimSatiri {
    pub etiket: &'static str,
    /// Sütun sırasıyla biçimler; üretilemeyen hücre boş.
    pub hucreler: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CekimBolumu {
    pub baslik: &'static str,
    pub sutunlar: Vec<&'static str>,
    pub satirlar: Vec<CekimSatiri>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CekimTablosu {
    pub kok: String,
    pub tur: &'static str,
    pub bolumler: Vec<CekimBolumu>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sinif {
    Ad,
    Fiil,
    Cekimsiz,
}

fn sinif(pos: PrimaryPos) -> Sinif {
    match pos {
        PrimaryPos::Noun | PrimaryPos::Adj | PrimaryPos::Num | PrimaryPos::Pron => Sinif::Ad,
        PrimaryPos::Verb => Sinif::Fiil,
        _ => Sinif::Cekimsiz,
    }
}

const HALLER: [(&str, &str); 7] = [
    ("Yalın", "Nom"),
    ("Belirtme (-i)", "Acc"),
    ("Yönelme (-e)", "Dat"),
    ("Bulunma (-de)", "Loc"),
    ("Ayrılma (-den)", "Abl"),
    ("Tamlayan (-in)", "Gen"),
    ("Vasıta (-le)", "Ins"),
];

const IYELIKLER: [(&str, &str); 6] = [
    ("benim", "P1sg"),
    ("senin", "P2sg"),
    ("onun", "P3sg"),
    ("bizim", "P1pl"),
    ("sizin", "P2pl"),
    ("onların", "P3pl"),
];

/// Kişiler; 3. tekil kişi fiilde eksizdir.
const KISILER: [(&str, Option<&str>); 6] = [
    ("ben", Some("A1sg")),
    ("sen", Some("A2sg")),
    ("o", None),
    ("biz", Some("A1pl")),
    ("siz", Some("A2pl")),
    ("onlar", Some("A3pl")),
];

/// Fiil bölümleri: başlık ve üreticinin zaman/kip etiketi.
const ZAMANLAR: [(&str, &str); 9] = [
    ("Şimdiki zaman (-yor)", "Prog"),
    ("Geniş zaman", "Aor"),
    ("Görülen geçmiş zaman (-di)", "Past"),
    ("Duyulan geçmiş zaman (-miş)", "Evid"),
    ("Gelecek zaman (-ecek)", "Fut"),
    ("Dilek-şart (-se)", "Cond"),
    ("Gereklilik (-meli)", "Nec"),
    ("İstek (-e)", "Opt"),
    ("Emir", "Imp"),
];

fn uret(motor: &TurkishMorphology, kok: &str, etiketler: &[&str]) -> String {
    motor.generate(kok, etiketler).unwrap_or_default()
}

fn bos_mu(bolum: &CekimBolumu) -> bool {
    bolum
        .satirlar
        .iter()
        .all(|s| s.hucreler.iter().all(String::is_empty))
}

/// Çözümlerden çekimlenecek olanı seçer: `tur` verildiyse o türdekiler,
/// kelimenin kendisi sözlük biçimiyse o, yoksa en olası çözüm.
fn cozum_sec<'a>(
    kelime: &str,
    tur: Option<&str>,
    cozumler: &'a [MorphParse],
) -> Result<&'a MorphParse, String> {
    let kucuk_kelime = kucuk(kelime);
    let kendisi = |p: &&MorphParse| kucuk(p.display_lemma()) == kucuk_kelime;
    if let Some(tur) = tur {
        let uygun: Vec<&MorphParse> = cozumler
            .iter()
            .filter(|p| {
                tur_adi(p.primary_pos, p.secondary_pos) == tur
                    || (tur == "Ad" && sinif(p.primary_pos) == Sinif::Ad)
                    || (tur == "Fiil" && sinif(p.primary_pos) == Sinif::Fiil)
            })
            .collect();
        return uygun
            .iter()
            .copied()
            .find(kendisi)
            .or_else(|| uygun.first().copied())
            .ok_or_else(|| format!("“{kelime}” için “{tur}” türünde bir çözüm bulunamadı."));
    }
    let secilen = cozumler
        .iter()
        .find(kendisi)
        .or_else(|| cozumler.first())
        .ok_or_else(|| bulunamadi(kelime))?;
    if sinif(secilen.primary_pos) != Sinif::Cekimsiz {
        return Ok(secilen);
    }
    // Aynı sözlük biçiminin çekimlenebilen bir türü varsa (çok: zarf → sıfat).
    cozumler
        .iter()
        .find(|p| {
            sinif(p.primary_pos) != Sinif::Cekimsiz && p.display_lemma() == secilen.display_lemma()
        })
        .ok_or_else(|| cekimsiz(secilen))
}

fn bulunamadi(kelime: &str) -> String {
    format!("“{kelime}” sözlükte bulunamadı; çekim tablosu üretilemiyor.")
}

fn cekimsiz(p: &MorphParse) -> String {
    format!(
        "“{}” çekimlenemez ({}).",
        p.display_lemma(),
        kucuk(tur_adi(p.primary_pos, p.secondary_pos))
    )
}

/// Kişi zamirlerinin (ben, sen, biz, siz) kendi kişi etiketi; ötekilerde A3sg.
fn tekil_etiketi(motor: &TurkishMorphology, p: &MorphParse) -> &'static str {
    if p.primary_pos != PrimaryPos::Pron {
        return "A3sg";
    }
    let kok = p.display_lemma();
    motor
        .analyze(kok)
        .iter()
        .filter(|a| a.primary_pos == PrimaryPos::Pron && a.display_lemma() == kok)
        .find_map(|a| {
            ["A1sg", "A2sg", "A1pl", "A2pl"]
                .into_iter()
                .find(|kisi| a.morpheme_tags.iter().any(|t| t == kisi))
        })
        .unwrap_or("A3sg")
}

fn ad_bolumleri(motor: &TurkishMorphology, p: &MorphParse) -> Vec<CekimBolumu> {
    let kok = p.display_lemma();
    let tur = p.primary_pos.as_str();
    let sayilar = [tekil_etiketi(motor, p), "A3pl"];
    let bolum = |baslik, satirlar: &[(&'static str, &str)]| CekimBolumu {
        baslik,
        sutunlar: vec!["Tekil", "Çoğul"],
        satirlar: satirlar
            .iter()
            .map(|&(etiket, ek)| CekimSatiri {
                etiket,
                hucreler: sayilar
                    .iter()
                    .map(|sayi| uret(motor, kok, &[tur, sayi, ek]))
                    .collect(),
            })
            .collect(),
    };
    vec![
        bolum("Hâl ekleri", &HALLER),
        bolum("İyelik ekleri", &IYELIKLER),
    ]
}

/// Üreticinin "yemek" için verdiği "yesenize" (emir değil, sitem biçimi)
/// gibi 2. çoğul emir biçimlerini ayıklar.
fn emir_degil(bicim: &str) -> bool {
    bicim.ends_with("senize") || bicim.ends_with("sanıza")
}

fn fiil_bolumleri(motor: &TurkishMorphology, p: &MorphParse) -> Vec<CekimBolumu> {
    let kok = p.display_lemma();
    let cek = |on: &[&str], kisi: Option<&str>| {
        let mut etiketler = vec!["Verb"];
        etiketler.extend_from_slice(on);
        etiketler.extend(kisi);
        uret(motor, kok, &etiketler)
    };
    let mut bolumler: Vec<CekimBolumu> = ZAMANLAR
        .iter()
        .map(|&(baslik, zaman)| CekimBolumu {
            baslik,
            sutunlar: vec!["Olumlu", "Olumsuz"],
            satirlar: KISILER
                .iter()
                .map(|&(etiket, kisi)| CekimSatiri {
                    etiket,
                    hucreler: [cek(&[zaman], kisi), cek(&["Neg", zaman], kisi)]
                        .into_iter()
                        .map(|b| {
                            if zaman == "Imp" && emir_degil(&b) {
                                String::new()
                            } else {
                                b
                            }
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    bolumler.push(CekimBolumu {
        baslik: "Yeterlik (-ebil / -eme)",
        sutunlar: vec!["Olumlu", "Olumsuz"],
        satirlar: KISILER
            .iter()
            .map(|&(etiket, kisi)| {
                let mut olumsuz = cek(&["NegAbil", "Prog"], kisi);
                if olumsuz.is_empty() {
                    // Tek heceli ünlüyle biten kökler (ye-, de-): yiyemiyorum.
                    olumsuz = cek(&["Abil", "Neg", "Prog"], kisi);
                }
                CekimSatiri {
                    etiket,
                    hucreler: vec![cek(&["Abil", "Prog"], kisi), olumsuz],
                }
            })
            .collect(),
    });
    bolumler
}

/// Kelimenin köküne göre çekim tablosu üretir. Çekimli biçim verilirse önce
/// kökü bulunur; `tur` ("Ad" | "Fiil" ya da tam tür adı) çözüm seçimini daraltır.
pub fn cekimle(kelime: &str, tur: Option<&str>) -> Result<CekimTablosu, String> {
    let kelime = temizle(kelime);
    if kelime.is_empty() {
        return Err("Çekimlenecek bir kelime yazın.".to_owned());
    }
    if cok_uzun(&kelime) {
        return Err("Kelime çok uzun; çekim tablosu üretilemiyor.".to_owned());
    }
    let tur = tur.map(str::trim).filter(|t| !t.is_empty());
    let motor = motor();
    let cozumler = motor.analyze(&kelime);
    if cozumler.is_empty() {
        return Err(bulunamadi(&kelime));
    }
    let p = cozum_sec(&kelime, tur, &cozumler)?;
    let mut bolumler = match sinif(p.primary_pos) {
        Sinif::Ad => ad_bolumleri(motor, p),
        Sinif::Fiil => fiil_bolumleri(motor, p),
        Sinif::Cekimsiz => return Err(cekimsiz(p)),
    };
    bolumler.retain(|b| !bos_mu(b));
    if bolumler.is_empty() {
        return Err(cekimsiz(p));
    }
    Ok(CekimTablosu {
        kok: p.display_lemma().to_owned(),
        tur: tur_adi(p.primary_pos, p.secondary_pos),
        bolumler,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tablo(kelime: &str) -> CekimTablosu {
        cekimle(kelime, None).unwrap_or_else(|e| panic!("{kelime}: {e}"))
    }

    fn hucre<'a>(t: &'a CekimTablosu, baslik: &str, satir: &str, sutun: &str) -> &'a str {
        let bolum = t
            .bolumler
            .iter()
            .find(|b| b.baslik.starts_with(baslik))
            .unwrap_or_else(|| panic!("{baslik} bölümü yok"));
        let i = bolum
            .sutunlar
            .iter()
            .position(|s| *s == sutun)
            .unwrap_or_else(|| panic!("{sutun} sütunu yok"));
        let s = bolum
            .satirlar
            .iter()
            .find(|s| s.etiket.starts_with(satir))
            .unwrap_or_else(|| panic!("{satir} satırı yok"));
        &s.hucreler[i]
    }

    fn sutun(t: &CekimTablosu, baslik: &str, sutun: &str) -> Vec<String> {
        let bolum = t.bolumler.iter().find(|b| b.baslik == baslik).unwrap();
        let i = bolum.sutunlar.iter().position(|s| *s == sutun).unwrap();
        bolum
            .satirlar
            .iter()
            .map(|s| s.hucreler[i].clone())
            .collect()
    }

    #[test]
    fn ad_hal_ekleri() {
        let t = tablo("kitap");
        assert_eq!((t.kok.as_str(), t.tur), ("kitap", "Ad"));
        assert_eq!(
            t.bolumler.iter().map(|b| b.baslik).collect::<Vec<_>>(),
            ["Hâl ekleri", "İyelik ekleri"]
        );
        assert_eq!(t.bolumler[0].sutunlar, ["Tekil", "Çoğul"]);
        assert_eq!(
            t.bolumler[0]
                .satirlar
                .iter()
                .map(|s| s.etiket)
                .collect::<Vec<_>>(),
            [
                "Yalın",
                "Belirtme (-i)",
                "Yönelme (-e)",
                "Bulunma (-de)",
                "Ayrılma (-den)",
                "Tamlayan (-in)",
                "Vasıta (-le)"
            ]
        );
        assert_eq!(
            sutun(&t, "Hâl ekleri", "Tekil"),
            ["kitap", "kitabı", "kitaba", "kitapta", "kitaptan", "kitabın", "kitapla"]
        );
        assert_eq!(
            sutun(&t, "Hâl ekleri", "Çoğul"),
            [
                "kitaplar",
                "kitapları",
                "kitaplara",
                "kitaplarda",
                "kitaplardan",
                "kitapların",
                "kitaplarla"
            ]
        );
        assert_eq!(
            t.bolumler[1]
                .satirlar
                .iter()
                .map(|s| s.etiket)
                .collect::<Vec<_>>(),
            ["benim", "senin", "onun", "bizim", "sizin", "onların"]
        );
        assert_eq!(
            sutun(&t, "İyelik ekleri", "Tekil"),
            [
                "kitabım",
                "kitabın",
                "kitabı",
                "kitabımız",
                "kitabınız",
                "kitapları"
            ]
        );
        assert_eq!(
            sutun(&t, "İyelik ekleri", "Çoğul"),
            [
                "kitaplarım",
                "kitapların",
                "kitapları",
                "kitaplarımız",
                "kitaplarınız",
                "kitapları"
            ]
        );
    }

    #[test]
    fn ad_ses_olaylari() {
        assert_eq!(hucre(&tablo("burun"), "Hâl", "Belirtme", "Tekil"), "burnu");
        assert_eq!(hucre(&tablo("su"), "Hâl", "Belirtme", "Tekil"), "suyu");
        assert_eq!(hucre(&tablo("saat"), "Hâl", "Yalın", "Çoğul"), "saatler");
        assert_eq!(hucre(&tablo("ağaç"), "Hâl", "Yönelme", "Tekil"), "ağaca");
        assert_eq!(hucre(&tablo("hak"), "Hâl", "Belirtme", "Tekil"), "hakkı");
        assert_eq!(hucre(&tablo("renk"), "Hâl", "Yönelme", "Tekil"), "renge");
        assert_eq!(hucre(&tablo("oğul"), "İyelik", "onun", "Tekil"), "oğlu");
        assert_eq!(hucre(&tablo("gol"), "Hâl", "Belirtme", "Tekil"), "golü");
    }

    #[test]
    fn cekimli_bicimden_koke_gider() {
        let t = tablo("kitaplarımızdan");
        assert_eq!(t.kok, "kitap");
        let t = tablo("gidiyor");
        assert_eq!((t.kok.as_str(), t.tur), ("gitmek", "Fiil"));
        let t = tablo("İstanbul'dan");
        assert_eq!((t.kok.as_str(), t.tur), ("İstanbul", "Özel ad"));
        assert_eq!(hucre(&t, "Hâl", "Yönelme", "Tekil"), "İstanbul'a");
    }

    #[test]
    fn sifat_sayi_zamir() {
        let t = tablo("büyük");
        assert_eq!(t.tur, "Sıfat");
        assert_eq!(hucre(&t, "Hâl", "Belirtme", "Tekil"), "büyüğü");
        let t = cekimle("üç", None).unwrap();
        assert_eq!(hucre(&t, "Hâl", "Bulunma", "Tekil"), "üçte");
        let t = cekimle("ben", Some("Zamir")).unwrap();
        assert_eq!((t.kok.as_str(), t.tur), ("ben", "Zamir"));
        assert_eq!(hucre(&t, "Hâl", "Yönelme", "Tekil"), "bana");
        assert_eq!(hucre(&t, "Hâl", "Tamlayan", "Tekil"), "benim");
        // "çok" önce zarf çözülür; aynı kökün sıfatı çekimlenir.
        assert_eq!(tablo("çok").kok, "çok");
    }

    #[test]
    fn fiil_bolumleri_ve_satirlari() {
        let t = tablo("gitmek");
        assert_eq!((t.kok.as_str(), t.tur), ("gitmek", "Fiil"));
        assert_eq!(
            t.bolumler.iter().map(|b| b.baslik).collect::<Vec<_>>(),
            [
                "Şimdiki zaman (-yor)",
                "Geniş zaman",
                "Görülen geçmiş zaman (-di)",
                "Duyulan geçmiş zaman (-miş)",
                "Gelecek zaman (-ecek)",
                "Dilek-şart (-se)",
                "Gereklilik (-meli)",
                "İstek (-e)",
                "Emir",
                "Yeterlik (-ebil / -eme)"
            ]
        );
        for b in &t.bolumler {
            assert_eq!(b.sutunlar, ["Olumlu", "Olumsuz"]);
            assert_eq!(
                b.satirlar.iter().map(|s| s.etiket).collect::<Vec<_>>(),
                ["ben", "sen", "o", "biz", "siz", "onlar"]
            );
        }
        assert_eq!(hucre(&t, "Geniş zaman", "o", "Olumlu"), "gider");
        assert_eq!(hucre(&t, "Şimdiki zaman", "ben", "Olumlu"), "gidiyorum");
        assert_eq!(
            sutun(&t, "Geniş zaman", "Olumsuz"),
            [
                "gitmem",
                "gitmezsin",
                "gitmez",
                "gitmeyiz",
                "gitmezsiniz",
                "gitmezler"
            ]
        );
        assert_eq!(
            sutun(&t, "Görülen geçmiş zaman (-di)", "Olumlu"),
            ["gittim", "gittin", "gitti", "gittik", "gittiniz", "gittiler"]
        );
        assert_eq!(
            sutun(&t, "Duyulan geçmiş zaman (-miş)", "Olumlu"),
            [
                "gitmişim",
                "gitmişsin",
                "gitmiş",
                "gitmişiz",
                "gitmişsiniz",
                "gitmişler"
            ]
        );
        assert_eq!(
            sutun(&t, "Gelecek zaman (-ecek)", "Olumlu"),
            [
                "gideceğim",
                "gideceksin",
                "gidecek",
                "gideceğiz",
                "gideceksiniz",
                "gidecekler"
            ]
        );
    }

    #[test]
    fn fiil_kipleri() {
        let t = tablo("gelmek");
        assert_eq!(
            sutun(&t, "Dilek-şart (-se)", "Olumlu"),
            ["gelsem", "gelsen", "gelse", "gelsek", "gelseniz", "gelseler"]
        );
        assert_eq!(
            sutun(&t, "Gereklilik (-meli)", "Olumsuz"),
            [
                "gelmemeliyim",
                "gelmemelisin",
                "gelmemeli",
                "gelmemeliyiz",
                "gelmemelisiniz",
                "gelmemeliler"
            ]
        );
        assert_eq!(
            sutun(&t, "İstek (-e)", "Olumlu"),
            [
                "geleyim",
                "gelesin",
                "gele",
                "gelelim",
                "gelesiniz",
                "geleler"
            ]
        );
        assert_eq!(
            sutun(&t, "Emir", "Olumlu"),
            ["", "gel", "gelsin", "", "gelin", "gelsinler"]
        );
        assert_eq!(
            sutun(&t, "Emir", "Olumsuz"),
            ["", "gelme", "gelmesin", "", "gelmeyin", "gelmesinler"]
        );
        assert_eq!(
            sutun(&t, "Yeterlik (-ebil / -eme)", "Olumlu"),
            [
                "gelebiliyorum",
                "gelebiliyorsun",
                "gelebiliyor",
                "gelebiliyoruz",
                "gelebiliyorsunuz",
                "gelebiliyorlar"
            ]
        );
        assert_eq!(
            sutun(&t, "Yeterlik (-ebil / -eme)", "Olumsuz"),
            [
                "gelemiyorum",
                "gelemiyorsun",
                "gelemiyor",
                "gelemiyoruz",
                "gelemiyorsunuz",
                "gelemiyorlar"
            ]
        );
    }

    #[test]
    fn duzensiz_fiiller() {
        let t = tablo("yemek");
        // "yemek" hem ad hem fiildir; kelimenin kendisi sözlük biçimi olan ad seçilir.
        assert_eq!(t.tur, "Ad");
        let t = cekimle("yemek", Some("Fiil")).unwrap();
        assert_eq!((t.kok.as_str(), t.tur), ("yemek", "Fiil"));
        assert_eq!(hucre(&t, "Gelecek zaman", "biz", "Olumsuz"), "yemeyeceğiz");
        assert_eq!(hucre(&t, "Şimdiki zaman", "ben", "Olumlu"), "yiyorum");
        assert_eq!(hucre(&t, "Geniş zaman", "o", "Olumlu"), "yer");
        assert_eq!(hucre(&t, "Yeterlik", "ben", "Olumsuz"), "yiyemiyorum");
        // Üretici 2. çoğul emirde "yesenize" verir; yanlış biçim gösterilmez.
        assert_eq!(hucre(&t, "Emir", "siz", "Olumlu"), "");
        assert_eq!(hucre(&t, "Emir", "siz", "Olumsuz"), "yemeyin");

        let t = cekimle("demek", Some("Fiil")).unwrap();
        assert_eq!(hucre(&t, "Şimdiki zaman", "ben", "Olumlu"), "diyorum");
        assert_eq!(hucre(&t, "Yeterlik", "o", "Olumsuz"), "diyemiyor");

        let t = cekimle("etmek", Some("Fiil")).unwrap();
        assert_eq!(hucre(&t, "Geniş zaman", "o", "Olumlu"), "eder");
        assert_eq!(hucre(&t, "Görülen geçmiş", "ben", "Olumlu"), "ettim");

        let t = tablo("okumak");
        assert_eq!(hucre(&t, "Şimdiki zaman", "o", "Olumsuz"), "okumuyor");
        assert_eq!(hucre(&t, "Gelecek zaman", "ben", "Olumlu"), "okuyacağım");
        assert_eq!(hucre(&t, "Emir", "siz", "Olumlu"), "okuyun");
    }

    #[test]
    fn tur_secimi() {
        // "gelin": ad (gelin) ve fiil (gelmek, emir).
        assert_eq!(tablo("gelin").tur, "Ad");
        assert_eq!(cekimle("gelin", Some("Ad")).unwrap().kok, "gelin");
        assert_eq!(cekimle("gelin", Some("Fiil")).unwrap().kok, "gelmek");
        assert_eq!(cekimle("yüz", Some("Fiil")).unwrap().kok, "yüzmek");
        assert_eq!(cekimle("yüz", Some("  ")).unwrap().tur, "Ad");
        let hata = cekimle("kitap", Some("Fiil")).unwrap_err();
        assert!(hata.contains("Fiil"), "{hata}");
    }

    #[test]
    fn cekimlenemeyenler_hata_verir() {
        for kelime in [
            "ve",
            "ama",
            "için",
            "zorbantalar",
            "mertikledim",
            "",
            "  ",
            "...",
        ] {
            let sonuc = cekimle(kelime, None);
            assert!(sonuc.is_err(), "{kelime}: {sonuc:?}");
        }
        assert!(cekimle("ve", None).unwrap_err().contains("bağlaç"));
        assert!(cekimle("zorbantalar", None)
            .unwrap_err()
            .contains("sözlükte bulunamadı"));
    }

    #[test]
    fn tire_ve_duzeltme_isareti_cokmez() {
        // Üretici tireyi ve düzeltme işaretini düşürür; biçimler olduğu gibi kalır.
        let t = tablo("e-posta");
        assert_eq!(t.kok, "e-posta");
        assert_eq!(hucre(&t, "Hâl", "Yönelme", "Tekil"), "epostaya");
        let t = tablo("kâğıt");
        assert_eq!(t.kok, "kâğıt");
        assert_eq!(hucre(&t, "Hâl", "Belirtme", "Tekil"), "kağıdı");
    }

    #[test]
    fn json_sekli_sozlesmeyle_ayni() {
        let v = serde_json::to_value(tablo("kitap")).unwrap();
        let anahtarlar = |v: &serde_json::Value| {
            let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
            k.sort();
            k
        };
        assert_eq!(anahtarlar(&v), ["bolumler", "kok", "tur"]);
        assert_eq!(
            anahtarlar(&v["bolumler"][0]),
            ["baslik", "satirlar", "sutunlar"]
        );
        assert_eq!(
            anahtarlar(&v["bolumler"][0]["satirlar"][0]),
            ["etiket", "hucreler"]
        );
        assert_eq!(v["bolumler"][0]["satirlar"][1]["hucreler"][0], "kitabı");
    }
}
