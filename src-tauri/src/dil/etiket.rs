//! Çözümleyici etiketlerinin Türkçe karşılıkları: sözcük türü adları ve
//! ek açıklamaları (standart dil bilgisi terimleriyle).

use akana_core::{PrimaryPos, SecondaryPos};

pub(crate) const TUR_BILINMIYOR: &str = "Bilinmiyor";

/// Sözcük türünün Türkçe adı (kökün sözlükteki türü).
pub(crate) fn tur_adi(pos: PrimaryPos, ikincil: SecondaryPos) -> &'static str {
    match (pos, ikincil) {
        (PrimaryPos::Noun, SecondaryPos::ProperNoun) => "Özel ad",
        (PrimaryPos::Noun, SecondaryPos::Abbreviation) => "Kısaltma",
        (PrimaryPos::Noun, _) => "Ad",
        (PrimaryPos::Verb, _) => "Fiil",
        (PrimaryPos::Adj, _) => "Sıfat",
        (PrimaryPos::Adv, _) => "Zarf",
        (PrimaryPos::Pron, _) => "Zamir",
        (PrimaryPos::Num, _) => "Sayı",
        (PrimaryPos::Conj, _) => "Bağlaç",
        (PrimaryPos::Postp, _) => "Edat",
        (PrimaryPos::Interj, _) => "Ünlem",
        (PrimaryPos::Det, _) => "Belirteç",
        (PrimaryPos::Q, _) => "Soru eki",
        (PrimaryPos::Dup, _) => "İkileme",
        (PrimaryPos::Punc, _) => "Noktalama",
        (PrimaryPos::Unknown, _) => TUR_BILINMIYOR,
    }
}

/// Ekin geldiği gövdenin o andaki durumu; aynı etiket ada ve fiile gelince
/// farklı adlandırılır (A3pl: "çoğul" / "3. çoğul kişi").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Baglam {
    /// Ad soylu gövde (ad, sıfat, zamir, sayı…).
    Ad,
    /// Fiil gövdesi, henüz zaman/kip eki almamış.
    Fiil,
    /// Ad soylu sözcüğe gelen ek-fiil (güzel-di, ev-de-yim).
    EkFiil,
    /// Zaman/kip eki almış fiil; sonraki zaman eki birleşik zaman kurar.
    Birlesik,
}

/// Bağlamdan bağımsız açıklamalar. Anahtarlar çözümleyicinin `analysis`
/// alanındaki (Zemberek) etiketler ile akana'nın `formatted` alanında
/// kullandığı eş adlardır.
const ACIKLAMALAR: &[(&str, &str)] = &[
    // Sözcük türleri
    ("Root", "kök"),
    ("Noun", "ad"),
    ("Adj", "sıfat"),
    ("Verb", "fiil"),
    ("Pron", "zamir"),
    ("Adv", "zarf"),
    ("Conj", "bağlaç"),
    ("Punc", "noktalama"),
    ("Ques", "soru eki"),
    ("Postp", "edat"),
    ("Det", "belirteç"),
    ("Num", "sayı"),
    ("Dup", "ikileme"),
    ("Interj", "ünlem"),
    // Kişi / sayı
    ("A1sg", "1. tekil kişi"),
    ("A2sg", "2. tekil kişi"),
    ("A3sg", "3. tekil kişi"),
    ("A1pl", "1. çoğul kişi"),
    ("A2pl", "2. çoğul kişi"),
    ("A3pl", "3. çoğul kişi"),
    // İyelik
    ("Pnon", "iyelik yok"),
    ("P1sg", "1. tekil iyelik"),
    ("P2sg", "2. tekil iyelik"),
    ("P3sg", "3. tekil iyelik"),
    ("P1pl", "1. çoğul iyelik"),
    ("P2pl", "2. çoğul iyelik"),
    ("P3pl", "3. çoğul iyelik"),
    // Hâl
    ("Nom", "yalın hâl"),
    ("Acc", "belirtme hâli"),
    ("Dat", "yönelme hâli"),
    ("Loc", "bulunma hâli"),
    ("Abl", "ayrılma hâli"),
    ("Gen", "tamlayan (ilgi) hâli"),
    ("Ins", "vasıta hâli"),
    ("Equ", "eşitlik hâli (-ce)"),
    // İsimden türetme
    ("Dim", "küçültme eki (-cik)"),
    ("Ness", "isimden isim yapım eki (-lik)"),
    ("Agt", "isimden isim yapım eki (-ci)"),
    ("With", "isimden sıfat yapım eki (-li)"),
    ("Without", "isimden sıfat yapım eki (-siz)"),
    ("Related", "isimden sıfat yapım eki (-sel)"),
    ("JustLike", "benzerlik eki (-imsi)"),
    ("Rel", "ilgi eki (-ki)"),
    ("RelClitic", "ilgi eki (-ki)"),
    ("Ly", "zarf yapım eki (-ce)"),
    ("AsIf", "benzerlik eki (-ce, -cesine)"),
    ("Become", "isimden fiil yapım eki (-leş)"),
    ("BecomeVerb", "isimden fiil yapım eki (-leş)"),
    ("Acquire", "isimden fiil yapım eki (-len)"),
    ("Zero", "eksiz tür değişimi"),
    // Çatı ve fiilden fiil
    ("Pass", "edilgen"),
    ("Caus", "ettirgen"),
    ("Recip", "işteş"),
    ("Reflex", "dönüşlü"),
    ("Able", "yeterlik"),
    ("Abil", "yeterlik"),
    ("Unable", "olumsuz yeterlik"),
    ("NegAbil", "olumsuz yeterlik"),
    ("Neg", "olumsuzluk"),
    ("Hastily", "tezlik fiili (-iver)"),
    ("Repeat", "sürerlik fiili (-edur)"),
    ("Stay", "sürerlik fiili (-ekal)"),
    ("EverSince", "sürerlik fiili (-egel)"),
    ("Almost", "yaklaşma fiili (-eyaz)"),
    ("Start", "başlama fiili (-ekoy)"),
    // İsim-fiil
    ("Inf1", "mastar (-mek)"),
    ("Inf", "mastar (-mek)"),
    ("Inf2", "isim-fiil (-me)"),
    ("ActN", "isim-fiil (-me)"),
    ("Inf3", "isim-fiil (-iş)"),
    ("Manner", "isim-fiil (-iş)"),
    ("ActOf", "isim-fiil (-meklik)"),
    ("NotState", "isim-fiil (-mezlik)"),
    // Sıfat-fiil
    ("PastPart", "sıfat-fiil (-dik)"),
    ("NarrPart", "sıfat-fiil (-miş)"),
    ("FutPart", "sıfat-fiil (-ecek)"),
    ("PresPart", "sıfat-fiil (-en)"),
    ("AorPart", "sıfat-fiil (-r / -mez)"),
    ("FeelLike", "sıfat-fiil (-esi)"),
    // Zarf-fiil
    ("While", "zarf-fiil (-ken)"),
    ("When", "zarf-fiil (-ince)"),
    ("AdvInce", "zarf-fiil (-ince)"),
    ("SinceDoingSo", "zarf-fiil (-eli)"),
    ("AsLongAs", "zarf-fiil (-dikçe)"),
    ("ByDoingSo", "zarf-fiil (-erek)"),
    ("AdvErek", "zarf-fiil (-erek)"),
    ("Adamantly", "zarf-fiil (-esiye)"),
    ("AfterDoingSo", "zarf-fiil (-ip)"),
    ("AdvIp", "zarf-fiil (-ip)"),
    ("WithoutHavingDoneSo", "zarf-fiil (-meden)"),
    ("WithoutBeingAbleToHaveDoneSo", "zarf-fiil (-emeden)"),
    // Zaman ve kip
    ("Prog1", "şimdiki zaman (-yor)"),
    ("Prog2", "şimdiki zaman (-mekte)"),
    ("Prog", "şimdiki zaman"),
    ("Aor", "geniş zaman"),
    ("Past", "görülen geçmiş zaman"),
    ("Narr", "duyulan geçmiş zaman"),
    ("Evid", "duyulan geçmiş zaman"),
    ("Fut", "gelecek zaman"),
    ("Desr", "dilek-şart kipi"),
    ("Neces", "gereklilik kipi"),
    ("Nec", "gereklilik kipi"),
    ("Opt", "istek kipi"),
    ("Imp", "emir kipi"),
    // Ek-fiil
    ("Pres", "ek-fiilin geniş zamanı"),
    ("Cond", "ek-fiilin şartı (-se)"),
    ("Cop", "bildirme eki (-dir)"),
    ("CopPres1sg", "ek-fiil, 1. tekil kişi"),
    ("CopPres2sg", "ek-fiil, 2. tekil kişi"),
    ("CopPres3sg", "bildirme eki (-dir)"),
    ("CopPres1pl", "ek-fiil, 1. çoğul kişi"),
    ("CopPres2pl", "ek-fiil, 2. çoğul kişi"),
    ("CopPres3pl", "ek-fiil, 3. çoğul kişi"),
    ("CopPast", "ek-fiilin görülen geçmiş zamanı (hikâye)"),
    ("CopEvid", "ek-fiilin duyulan geçmiş zamanı (rivayet)"),
    ("CopCond", "ek-fiilin şartı (-se)"),
];

/// Etiketin Türkçe açıklaması; bilinmeyen etiket için etiketin kendisi.
pub(crate) fn aciklama(etiket: &str, baglam: Baglam) -> String {
    let ozel = match (etiket, baglam) {
        ("A3pl", Baglam::Ad) => Some("çoğul"),
        ("A3sg", Baglam::Ad) => Some("tekil"),
        ("Past", Baglam::EkFiil) => Some("ek-fiilin görülen geçmiş zamanı"),
        ("Narr", Baglam::EkFiil) => Some("ek-fiilin duyulan geçmiş zamanı"),
        ("Past", Baglam::Birlesik) => Some("hikâye birleşik zamanı (-di)"),
        ("Narr", Baglam::Birlesik) => Some("rivayet birleşik zamanı (-miş)"),
        ("Cond", Baglam::Birlesik) => Some("şart birleşik zamanı (-se)"),
        _ => None,
    };
    ozel.or_else(|| {
        ACIKLAMALAR
            .iter()
            .find(|(ad, _)| *ad == etiket)
            .map(|(_, aciklama)| *aciklama)
    })
    .unwrap_or(etiket)
    .to_owned()
}

/// Bu ekten sonra gelen zaman eki birleşik zaman kurar mı?
pub(crate) fn zaman_kip_mi(etiket: &str) -> bool {
    matches!(
        etiket,
        "Prog1" | "Prog2" | "Aor" | "Fut" | "Past" | "Narr" | "Desr" | "Neces" | "Opt"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use akana_core::morphology::morphotactics::Morpheme;

    pub(crate) const BAGLAMLAR: [Baglam; 4] =
        [Baglam::Ad, Baglam::Fiil, Baglam::EkFiil, Baglam::Birlesik];

    #[test]
    fn cozumleyicinin_her_etiketinin_aciklamasi_var() {
        assert!(Morpheme::ALL.len() >= 90);
        for &m in Morpheme::ALL {
            for baglam in BAGLAMLAR {
                let a = aciklama(m.id(), baglam);
                assert!(!a.is_empty() && a != m.id(), "{} açıklamasız", m.id());
            }
        }
    }

    #[test]
    fn tabloda_yinelenen_anahtar_yok() {
        let mut adlar: Vec<&str> = ACIKLAMALAR.iter().map(|(ad, _)| *ad).collect();
        adlar.sort_unstable();
        let n = adlar.len();
        adlar.dedup();
        assert_eq!(adlar.len(), n);
    }

    #[test]
    fn baglama_gore_adlandirma() {
        assert_eq!(aciklama("A3pl", Baglam::Ad), "çoğul");
        assert_eq!(aciklama("A3pl", Baglam::Fiil), "3. çoğul kişi");
        assert_eq!(aciklama("Abl", Baglam::Ad), "ayrılma hâli");
        assert_eq!(aciklama("P1pl", Baglam::Ad), "1. çoğul iyelik");
        assert_eq!(aciklama("Past", Baglam::Fiil), "görülen geçmiş zaman");
        assert_eq!(
            aciklama("Past", Baglam::Birlesik),
            "hikâye birleşik zamanı (-di)"
        );
        assert_eq!(aciklama("YeniEtiket", Baglam::Ad), "YeniEtiket");
    }

    #[test]
    fn tur_adlari() {
        assert_eq!(tur_adi(PrimaryPos::Noun, SecondaryPos::None), "Ad");
        assert_eq!(
            tur_adi(PrimaryPos::Noun, SecondaryPos::ProperNoun),
            "Özel ad"
        );
        assert_eq!(tur_adi(PrimaryPos::Verb, SecondaryPos::None), "Fiil");
        assert_eq!(tur_adi(PrimaryPos::Conj, SecondaryPos::None), "Bağlaç");
    }
}
