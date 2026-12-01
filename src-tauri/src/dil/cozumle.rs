//! Tek kelimenin biçimbilimsel çözümlemesi (`dil_cozumle`).

use akana_core::MorphParse;
use serde::Serialize;

use super::etiket::{aciklama, tur_adi, zaman_kip_mi, Baglam};
use super::{cok_uzun, hecele, kucuk, motor, temizle};

/// Dönülen en çok çözüm sayısı.
const EN_COK_COZUM: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EkBilgisi {
    /// Ekin yüzey biçimi; yüzeyde karşılığı olmayan ek için boş.
    pub bicim: String,
    /// Çözümleyici etiketi ("A3pl", "P1pl", "Abl").
    pub etiket: String,
    /// Türkçe açıklama; bilinmeyen etiket için etiketin kendisi.
    pub aciklama: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KelimeCozumu {
    pub kok: String,
    pub tur: &'static str,
    pub ekler: Vec<EkBilgisi>,
    pub gosterim: String,
    pub puan: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KelimeAnalizi {
    pub kelime: String,
    pub bilinen: bool,
    pub cozumler: Vec<KelimeCozumu>,
    pub tahmini_kok: Option<String>,
    pub heceler: Vec<String>,
}

fn baglam_of(pos: &str, sifir_turetme: bool) -> Baglam {
    match pos {
        "Verb" if sifir_turetme => Baglam::EkFiil,
        "Verb" => Baglam::Fiil,
        "Ques" => Baglam::EkFiil,
        _ => Baglam::Ad,
    }
}

/// Yüzeyde karşılığı yoksa gösterilmeyen etiketler: salt tür etiketi, örtük
/// tekil/yalın/iyeliksiz ve eksiz tür değişimi.
fn ortuk_mu(etiket: &str, baglam: Baglam) -> bool {
    match etiket {
        "A3sg" | "Pnon" | "Nom" | "Zero" | "Root" => true,
        // Zamirin kendi kişisi (ben: A1sg) ek değildir.
        "A1sg" | "A2sg" | "A1pl" | "A2pl" | "A3pl" => baglam == Baglam::Ad,
        _ => false,
    }
}

/// `analysis` alanını ("[kitap:Noun] kitab:Noun+lar:A3pl+ımız:P1pl+dan:Abl")
/// gövde yüzeyi ve eklere ayırır. Türetme ekleri (`|çü:Agt→Noun`) korunur.
pub(crate) fn ayristir(analysis: &str) -> (String, Vec<EkBilgisi>) {
    let govde_ve_ekler = analysis
        .split_once("] ")
        .map_or(analysis, |(_, kalan)| kalan);
    let mut parcalar = govde_ve_ekler.split(['+', '|']);
    let ilk = parcalar.next().unwrap_or_default();
    let (govde, kok_turu) = ilk.rsplit_once(':').unwrap_or((ilk, ""));
    let mut baglam = baglam_of(kok_turu, false);
    let mut ekler = Vec::new();
    for parca in parcalar {
        let (ek, yeni_tur) = match parca.split_once('→') {
            Some((ek, tur)) => (ek, Some(tur)),
            None => (parca, None),
        };
        let (bicim, etiket) = ek.rsplit_once(':').unwrap_or(("", ek));
        if etiket.is_empty() {
            continue;
        }
        if !(bicim.is_empty() && ortuk_mu(etiket, baglam)) {
            ekler.push(EkBilgisi {
                bicim: bicim.to_owned(),
                etiket: etiket.to_owned(),
                aciklama: aciklama(etiket, baglam),
            });
        }
        if let Some(tur) = yeni_tur {
            baglam = baglam_of(tur, etiket == "Zero");
        } else if baglam == Baglam::Fiil && zaman_kip_mi(etiket) {
            baglam = Baglam::Birlesik;
        }
    }
    (govde.to_owned(), ekler)
}

pub(crate) fn cozum(p: &MorphParse) -> KelimeCozumu {
    let kok = p.display_lemma().to_owned();
    let (govde, ekler) = ayristir(&p.analysis);
    // Çözümleyici gövdeyi küçük harfli ve düzeltme işaretsiz verir; sözlük
    // biçimiyle aynıysa onu göster (istanbul → İstanbul).
    let govde = if kucuk(&kok) == govde || govde.is_empty() {
        kok.clone()
    } else {
        govde
    };
    let mut gosterim = govde;
    for ek in ekler.iter().filter(|ek| !ek.bicim.is_empty()) {
        gosterim.push_str(" + ");
        gosterim.push_str(&ek.bicim);
    }
    let puan = (f64::from(p.score).clamp(0.0, 1.0) * 1000.0).round() / 1000.0;
    KelimeCozumu {
        kok,
        tur: tur_adi(p.primary_pos, p.secondary_pos),
        ekler,
        gosterim,
        puan,
    }
}

/// Tek kelimeyi çözümler; çekimli biçim verilebilir.
pub fn cozumle(kelime: &str) -> KelimeAnalizi {
    let kelime = temizle(kelime);
    let heceler = hecele(&kelime);
    if kelime.is_empty() || cok_uzun(&kelime) {
        return KelimeAnalizi {
            kelime,
            bilinen: false,
            cozumler: Vec::new(),
            tahmini_kok: None,
            heceler,
        };
    }
    let motor = motor();
    let mut cozumler: Vec<KelimeCozumu> = Vec::new();
    for p in motor.analyze(&kelime) {
        let c = cozum(&p);
        let ayni = |o: &KelimeCozumu| o.kok == c.kok && o.tur == c.tur && o.ekler == c.ekler;
        if !cozumler.iter().any(ayni) {
            cozumler.push(c);
            if cozumler.len() == EN_COK_COZUM {
                break;
            }
        }
    }
    let bilinen = !cozumler.is_empty();
    let tahmini_kok = if bilinen {
        None
    } else {
        motor.backoff_stem(&kelime)
    };
    KelimeAnalizi {
        kelime,
        bilinen,
        cozumler,
        tahmini_kok,
        heceler,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ekler(c: &KelimeCozumu) -> Vec<(&str, &str, &str)> {
        c.ekler
            .iter()
            .map(|e| (e.bicim.as_str(), e.etiket.as_str(), e.aciklama.as_str()))
            .collect()
    }

    fn ilk(kelime: &str) -> KelimeCozumu {
        let a = cozumle(kelime);
        assert!(a.bilinen, "{kelime} bilinmeli");
        a.cozumler[0].clone()
    }

    #[test]
    fn kitaplarimizdan() {
        let a = cozumle("kitaplarımızdan");
        assert!(a.bilinen);
        assert_eq!(a.kelime, "kitaplarımızdan");
        assert_eq!(a.tahmini_kok, None);
        assert_eq!(a.heceler, ["ki", "tap", "la", "rı", "mız", "dan"]);
        let c = &a.cozumler[0];
        assert_eq!((c.kok.as_str(), c.tur), ("kitap", "Ad"));
        assert_eq!(
            ekler(c),
            [
                ("lar", "A3pl", "çoğul"),
                ("ımız", "P1pl", "1. çoğul iyelik"),
                ("dan", "Abl", "ayrılma hâli"),
            ]
        );
        assert_eq!(c.gosterim, "kitap + lar + ımız + dan");
        assert!(c.puan > 0.0 && c.puan <= 1.0);
    }

    #[test]
    fn kokler_sozluk_bicimiyle() {
        let c = ilk("gidiyor");
        assert_eq!((c.kok.as_str(), c.tur), ("gitmek", "Fiil"));
        assert_eq!(ekler(&c), [("iyor", "Prog1", "şimdiki zaman (-yor)")]);
        assert_eq!(c.gosterim, "gid + iyor");

        let c = ilk("burnu");
        assert_eq!((c.kok.as_str(), c.tur), ("burun", "Ad"));
        assert_eq!(ekler(&c), [("u", "P3sg", "3. tekil iyelik")]);
        assert_eq!(c.gosterim, "burn + u");

        let c = ilk("İstanbul'dan");
        assert_eq!((c.kok.as_str(), c.tur), ("İstanbul", "Özel ad"));
        assert_eq!(ekler(&c), [("dan", "Abl", "ayrılma hâli")]);
        assert_eq!(c.gosterim, "İstanbul + dan");

        assert_eq!(ilk("diyor").kok, "demek");
        assert_eq!(ilk("ağzı").kok, "ağız");
        assert_eq!(ilk("çocuğun").kok, "çocuk");
    }

    #[test]
    fn noktalama_ve_tipografik_kesme() {
        let a = cozumle("  “Ankara’nın”, ");
        assert_eq!(a.kelime, "Ankara'nın");
        assert_eq!(a.cozumler[0].kok, "Ankara");
        assert_eq!(
            ekler(&a.cozumler[0]),
            [("nın", "Gen", "tamlayan (ilgi) hâli")]
        );
    }

    #[test]
    fn turetme_ekleri_gorunur() {
        let c = ilk("gözlükçülerimizden");
        assert_eq!(c.kok, "gözlük");
        assert_eq!(
            ekler(&c),
            [
                ("çü", "Agt", "isimden isim yapım eki (-ci)"),
                ("ler", "A3pl", "çoğul"),
                ("imiz", "P1pl", "1. çoğul iyelik"),
                ("den", "Abl", "ayrılma hâli"),
            ]
        );

        let c = ilk("güzelleştirmek");
        assert_eq!((c.kok.as_str(), c.tur), ("güzel", "Sıfat"));
        assert_eq!(
            ekler(&c),
            [
                ("leş", "Become", "isimden fiil yapım eki (-leş)"),
                ("tir", "Caus", "ettirgen"),
                ("mek", "Inf1", "mastar (-mek)"),
            ]
        );

        let c = ilk("yapabileceklerimiz");
        assert_eq!(c.kok, "yapmak");
        assert_eq!(
            ekler(&c),
            [
                ("abil", "Able", "yeterlik"),
                ("ecek", "FutPart", "sıfat-fiil (-ecek)"),
                ("ler", "A3pl", "çoğul"),
                ("imiz", "P1pl", "1. çoğul iyelik"),
            ]
        );
    }

    #[test]
    fn fiil_ve_ek_fiil_baglami() {
        assert_eq!(
            ekler(&ilk("görüştüler")),
            [
                ("tü", "Past", "görülen geçmiş zaman"),
                ("ler", "A3pl", "3. çoğul kişi"),
            ]
        );
        assert_eq!(
            ekler(&ilk("güzeldi")),
            [("di", "Past", "ek-fiilin görülen geçmiş zamanı")]
        );
        assert_eq!(
            ekler(&ilk("evdeyim")),
            [
                ("de", "Loc", "bulunma hâli"),
                ("", "Pres", "ek-fiilin geniş zamanı"),
                ("yim", "A1sg", "1. tekil kişi"),
            ]
        );
        assert_eq!(ilk("evdeyim").gosterim, "ev + de + yim");
        assert_eq!(
            ekler(&ilk("gelemedi")),
            [
                ("eme", "Unable", "olumsuz yeterlik"),
                ("di", "Past", "görülen geçmiş zaman"),
            ]
        );
        let c = ilk("geliyordu");
        assert_eq!(
            ekler(&c).last().copied(),
            Some(("du", "Past", "hikâye birleşik zamanı (-di)"))
        );
        // Zamirin kendi kişisi ek sayılmaz.
        assert_eq!(ekler(&ilk("bana")), [("a", "Dat", "yönelme hâli")]);
    }

    #[test]
    fn gelin_birden_cok_koke_cozulur() {
        let a = cozumle("gelin");
        let mut kokler: Vec<&str> = a.cozumler.iter().map(|c| c.kok.as_str()).collect();
        assert_eq!(kokler[0], "gelin");
        kokler.sort_unstable();
        kokler.dedup();
        assert!(kokler.len() >= 2, "{kokler:?}");
        assert!(kokler.contains(&"gelmek"));
        // Puanlar azalan sırada.
        assert!(a.cozumler.windows(2).all(|w| w[0].puan >= w[1].puan));
    }

    #[test]
    fn ayni_cozum_yinelenmez_ve_sinirlidir() {
        for kelime in ["evlerinde", "hakkı", "yüzü", "gelin", "yazar", "koyun"] {
            let a = cozumle(kelime);
            assert!(a.cozumler.len() <= EN_COK_COZUM);
            for (i, x) in a.cozumler.iter().enumerate() {
                for y in &a.cozumler[i + 1..] {
                    assert!(
                        !(x.kok == y.kok && x.tur == y.tur && x.ekler == y.ekler),
                        "{kelime}: yinelenen çözüm {x:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn bilinmeyen_kelime() {
        let a = cozumle("zorbantalar");
        assert!(!a.bilinen);
        assert!(a.cozumler.is_empty());
        assert_eq!(a.tahmini_kok.as_deref(), Some("zorbanta"));
        assert_eq!(a.heceler, ["zor", "ban", "ta", "lar"]);

        let a = cozumle("mertikledim");
        assert!(!a.bilinen);

        let a = cozumle("");
        assert!(!a.bilinen && a.heceler.is_empty() && a.tahmini_kok.is_none());
    }

    #[test]
    fn sinamalardaki_her_etiketin_aciklamasi_var() {
        let kelimeler = [
            "kitaplarımızdan",
            "evlerinde",
            "gözlükçülerimizden",
            "kitabı",
            "gidiyor",
            "okudum",
            "güzelleştirmek",
            "yapabileceklerimiz",
            "saatler",
            "gelin",
            "yiyecek",
            "İstanbul'dan",
            "bilmiyorum",
            "görüşürüz",
            "anlaşılmaz",
            "evdeyim",
            "öğretmenim",
            "güzeldi",
            "hastaymış",
            "gelsin",
            "gelmeli",
            "gelse",
            "geleyim",
            "gelebilir",
            "gelemedi",
            "yapılmış",
            "yaptırdı",
            "koşarak",
            "gelince",
            "gidip",
            "okurken",
            "gelmeden",
            "evdeki",
            "kitapçık",
            "evli",
            "evsiz",
            "güzellik",
            "sulanmak",
            "geldiğinde",
            "okuyan",
            "yazacak",
            "gelmiş",
            "benim",
            "bunlar",
            "kendisi",
            "hızlıca",
            "mısın",
            "gelmekte",
            "yürüyüş",
            "okuma",
            "gelesi",
            "gidedur",
            "yazıver",
            "gelmeksizin",
            "geldikçe",
            "yapmaktansa",
            "gelmez",
            "iyidir",
            "öğrenciyiz",
            "değil",
            "geliyordu",
            "gelirse",
            "gelecekmiş",
            "çocukça",
            "sevindi",
            "yıkandı",
            "tarihsel",
            "yeşilimsi",
            "sulandı",
            "geleli",
            "ölesiye",
            "gelemeden",
            "bakakaldı",
        ];
        let mut gorulen = std::collections::BTreeSet::new();
        for kelime in kelimeler {
            for c in cozumle(kelime).cozumler {
                for ek in c.ekler {
                    assert!(
                        !ek.aciklama.is_empty() && ek.aciklama != ek.etiket,
                        "{kelime}: {} etiketi açıklamasız",
                        ek.etiket
                    );
                    gorulen.insert(ek.etiket);
                }
            }
        }
        assert!(gorulen.len() >= 50, "az etiket görüldü: {gorulen:?}");
    }

    #[test]
    fn json_sekli_sozlesmeyle_ayni() {
        let v = serde_json::to_value(cozumle("kitabı")).unwrap();
        let anahtarlar = |v: &serde_json::Value| {
            let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
            k.sort();
            k
        };
        assert_eq!(
            anahtarlar(&v),
            ["bilinen", "cozumler", "heceler", "kelime", "tahminiKok"]
        );
        assert!(v["tahminiKok"].is_null());
        assert_eq!(
            anahtarlar(&v["cozumler"][0]),
            ["ekler", "gosterim", "kok", "puan", "tur"]
        );
        assert_eq!(
            anahtarlar(&v["cozumler"][0]["ekler"][0]),
            ["aciklama", "bicim", "etiket"]
        );
    }
}
