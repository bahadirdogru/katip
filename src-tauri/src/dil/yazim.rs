//! Yazım kararı: bir kelime doğru yazılmış mı?
//!
//! Karar çözümleyiciye (akana-core, Zemberek kök sözlüğü ve biçim dizimi) dayanır: kelime
//! ölçünlü bir çözüm alıyorsa doğrudur. Böylece düzeltme işaretli yazımlar ("hikâye", "hâlâ"),
//! kısaltmalar ("TDK", "vb."), özel adlar ve sözlükte tek tek bulunmayan çekimli biçimler
//! ("çevrimiçi", "önbelleğini") işaretlenmez; derlemden gelen yanlış biçimler ("buyuk",
//! "konuşdu") kabul edilmez.
//!
//! Çözümleyicinin kök sözlüğü bazı yaygın yanlışları da kök olarak içerir ("birgün",
//! "fasülye"). Bunlar aşağıdaki listeyle ayıklanır (köke göre; çekimli biçimleri de yakalar).
//! Listeye yalnızca yazım kılavuzunda tek doğrusu olan yanlışlar girer; sözlüklerde ayrı madde
//! olarak da geçen eski ya da ikili yazımlar ("makina", "meyva", "ızdırap") yanlış sayılmaz.
//!
//! Arayüzdeki hunspell sözlüğü yalnızca öneri üretir ve arka uç yokken yedek denetleyicidir.

use katip_sozluk::Sozluk;

use super::{cok_uzun, deasciify, kucuk, motor};

/// Çözümleyicinin tanıdığı yaygın yanlışlar: (çözümleyicinin verdiği kök, yanlış gövde,
/// doğru gövde, doğrusu). Kelime, kökü listedeyse ve yanlış gövdeyle başlıyorsa yanlıştır;
/// gövde çifti çekimli biçimi düzeltir ("farkettim" → "fark ettim"). Çözümleyici kimi
/// yanlışı doğru köke bağlar ("tesbit" → "tespit"); orada kök doğru yazımdır.
const BILINEN_YANLISLAR: &[(&str, &str, &str, &str)] = &[
    ("birgün", "birgün", "bir gün", "bir gün"),
    ("heryer", "heryer", "her yer", "her yer"),
    ("farketmek", "farket", "fark et", "fark etmek"),
    ("terketmek", "terket", "terk et", "terk etmek"),
    ("hoşgelmek", "hoşgel", "hoş gel", "hoş gelmek"),
    ("hoşçakal", "hoşçakal", "hoşça kal", "hoşça kal"),
    ("birarada", "birarada", "bir arada", "bir arada"),
    ("birara", "birara", "bir ara", "bir ara"),
    ("yanısıra", "yanısıra", "yanı sıra", "yanı sıra"),
    ("başbaşa", "başbaşa", "baş başa", "baş başa"),
    ("arkaplan", "arkaplan", "arka plan", "arka plan"),
    ("ilkönce", "ilkönce", "ilk önce", "ilk önce"),
    ("yanyana", "yanyana", "yan yana", "yan yana"),
    ("içiçe", "içiçe", "iç içe", "iç içe"),
    ("peşpeşe", "peşpeşe", "peş peşe", "peş peşe"),
    ("ardarda", "ardarda", "art arda", "art arda"),
    ("elele", "elele", "el ele", "el ele"),
    ("arasıra", "arasıra", "ara sıra", "ara sıra"),
    ("üstüste", "üstüste", "üst üste", "üst üste"),
    ("herbiri", "herbiri", "her biri", "her biri"),
    ("fasülye", "fasülye", "fasulye", "fasulye"),
    ("mahçup", "mahçu", "mahcu", "mahcup"),
    ("pardesü", "pardesü", "pardösü", "pardösü"),
    ("sezeryan", "sezeryan", "sezaryen", "sezaryen"),
    ("tespit", "tesbit", "tespit", "tespit"),
    ("laboratuar", "laboratuar", "laboratuvar", "laboratuvar"),
    ("çukulata", "çukulata", "çikolata", "çikolata"),
    ("maydonoz", "maydonoz", "maydanoz", "maydanoz"),
    ("kapşon", "kapşon", "kapüşon", "kapüşon"),
    ("entellektüel", "entellektüel", "entelektüel", "entelektüel"),
    ("kollektif", "kollektif", "kolektif", "kolektif"),
    ("mozayik", "mozayi", "mozai", "mozaik"),
];

/// Başka bir kökün çekimi olarak çözülen, ama neredeyse hep yanlış yazım olan biçimler
/// ("şuan": "şua" kökünün çekimi gibi çözülür).
const YANLIS_BICIMLER: &[(&str, &str)] = &[("şuan", "şu an"), ("şuanda", "şu anda")];

type BilinenYanlis = (&'static str, &'static str, &'static str, &'static str);

/// Kökü `kok` olan ve `kucuk_hali` diye yazılmış kelime bilinen bir yanlış mı?
fn bilinen_yanlis(kok: &str, kucuk_hali: &str) -> Option<&'static BilinenYanlis> {
    BILINEN_YANLISLAR
        .iter()
        .find(|k| k.0 == kok && kucuk_hali.starts_with(k.1))
}

/// Kelime çözümleyiciye göre doğru yazılmış mı (sözlük veritabanına bakmadan)?
pub fn gecerli(kelime: &str) -> bool {
    if cok_uzun(kelime) {
        return false;
    }
    let cozumler = motor().analyze_standard(kelime);
    if cozumler.is_empty() {
        return false;
    }
    let kucuk_hali = kucuk(kelime);
    if YANLIS_BICIMLER.iter().any(|(y, _)| *y == kucuk_hali) {
        return false;
    }
    !cozumler
        .iter()
        .all(|c| bilinen_yanlis(&c.lemma, &kucuk_hali).is_some())
}

/// Yazım kararı. Çözümleyicinin tanımadığı büyük harfli kelime için sözlük veritabanının
/// özel ad tablosuna da bakılır (verilmişse).
///
/// Veritabanındaki yanlış yazım tablosu karara girmez: içinde doğru kelimeler de vardır
/// ("dışişleri", "kamelya"); o tablo yalnızca sağ tık menüsünde öneri verir.
pub fn karar(kelime: &str, sozluk: Option<&Sozluk>) -> bool {
    gecerli(kelime) || sozluk.is_some_and(|s| ozel_ad_tabloda(kelime, s))
}

/// Kelime büyük harfle başlıyor ve özel ad tablosunda aynı yazımla geçiyor mu? Tablo
/// aksansız anahtarla arar ("Guzel" → "Güzel"); yalnızca yazımı aynı olan sayılır.
pub fn ozel_ad_tabloda(kelime: &str, sozluk: &Sozluk) -> bool {
    let kucuk_hali = kucuk(kelime);
    kelime.chars().next().is_some_and(char::is_uppercase)
        && sozluk
            .ozel_ad(kelime)
            .map(|v| v.iter().any(|o| kucuk(&o.ad) == kucuk_hali))
            .unwrap_or(false)
}

/// Yanlış yazılmış kelime için arka ucun önerisi: bilinen yanlışın doğrusu ya da Türkçe
/// harfleri yerine konmuş biçim ("ogrenci" → "öğrenci"). Küçük harfle döner; büyük harfi
/// arayüz korur. Önerilecek bir şey yoksa `None`.
pub fn oneri(kelime: &str) -> Option<String> {
    if cok_uzun(kelime) {
        return None;
    }
    let kucuk_hali = kucuk(kelime);
    if let Some((_, dogru)) = YANLIS_BICIMLER.iter().find(|(y, _)| *y == kucuk_hali) {
        return Some((*dogru).to_string());
    }
    let cozumler = motor().analyze_standard(kelime);
    if !cozumler.is_empty() {
        let bilinen: Vec<_> = cozumler
            .iter()
            .map(|c| bilinen_yanlis(&c.lemma, &kucuk_hali))
            .collect();
        if bilinen.iter().any(Option::is_none) {
            return None;
        }
        let (_, yanlis, dogru, tam) = bilinen[0]?;
        // Çekimli biçim: gövde değiştirilir; sonuç çözümlenmiyorsa (ünlü uyumu değişen
        // "sezeryanı") yalın doğrusu önerilir.
        if let Some(ek) = kucuk_hali.strip_prefix(yanlis) {
            let aday = format!("{dogru}{ek}");
            if aday.split(' ').all(gecerli) {
                return Some(aday);
            }
        }
        return Some((*tam).to_string());
    }
    let turkce = kucuk(&deasciify(kelime));
    (turkce != kucuk_hali && gecerli(&turkce)).then_some(turkce)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dogru_yazimlar_gecerli() {
        for k in [
            "hikâye",
            "hâlâ",
            "rüzgârın",
            "kâğıt",
            "büyükannemin",
            "çevrimiçi",
            "önbelleğini",
            "evlerimizdekilerden",
            "TDK",
            "TBMM",
            "vb",
            "Zeynep",
            "Ankara",
            "Geliyorum",
            "KİTAP",
            "fasulye",
            "meyve",
        ] {
            assert!(gecerli(k), "{k} doğru sayılmalı");
        }
    }

    #[test]
    fn yanlis_yazimlar_gecersiz() {
        for k in [
            "herkez",
            "yalnış",
            "konuşdu",
            "hakında",
            "buyuk",
            "komsu",
            "ambülans",
            "metod",
            "müsade",
            "kitab",
            "Kitab",
            "geliyorumm",
            "xyzq",
            "gitdi",
            "kitapda",
        ] {
            assert!(!gecerli(k), "{k} yanlış sayılmalı");
        }
    }

    /// Listedeki her kök çözümleyicide gerçekten o kökle çözülmeli (yoksa satır ölüdür),
    /// doğrusu da geçerli olmalı.
    #[test]
    fn bilinen_yanlislar_listesi_canli() {
        for (kok, yanlis, dogru, tam) in BILINEN_YANLISLAR {
            // Yanlış yazılmış örnek: kök yanlışsa kökün kendisi, değilse yanlış gövde.
            let ornek = if kok.starts_with(yanlis) { kok } else { yanlis };
            let cozumler = motor().analyze_standard(ornek);
            assert!(
                cozumler.iter().any(|c| c.lemma == *kok),
                "{ornek}: çözümleyici {kok} kökünü vermiyor ({:?})",
                cozumler.iter().map(|c| &c.lemma).collect::<Vec<_>>()
            );
            assert!(!gecerli(ornek), "{ornek} yanlış sayılmalı");
            assert!(
                tam.starts_with(dogru),
                "{tam}: gövde {dogru} doğrunun başı değil"
            );
            for parca in tam.split(' ') {
                assert!(gecerli(parca), "{kok} → {tam}: {parca} geçerli değil");
            }
        }
        for (yanlis, dogru) in YANLIS_BICIMLER {
            assert!(!gecerli(yanlis));
            assert!(dogru.split(' ').all(gecerli), "{dogru}");
        }
    }

    #[test]
    fn bilinen_yanlisin_cekimi_de_yakalanir() {
        for k in [
            "farkettim",
            "terketti",
            "fasülyeyi",
            "Birgün",
            "şuan",
            "tesbiti",
        ] {
            assert!(!gecerli(k), "{k} yanlış sayılmalı");
        }
        // Aynı harflerle başlayan doğru kelimelere dokunulmaz.
        for k in [
            "farkında",
            "tespih",
            "tespiti",
            "meyveler",
            "terk",
            "makina",
            "Makina",
        ] {
            assert!(gecerli(k), "{k} doğru sayılmalı");
        }
    }

    #[test]
    fn oneri_verir() {
        assert_eq!(oneri("farkettim").as_deref(), Some("fark ettim"));
        assert_eq!(oneri("fasülyeyi").as_deref(), Some("fasulyeyi"));
        assert_eq!(oneri("birgün").as_deref(), Some("bir gün"));
        assert_eq!(oneri("şuan").as_deref(), Some("şu an"));
        assert_eq!(oneri("sezeryanı").as_deref(), Some("sezaryen"));
        assert_eq!(oneri("ogrenci").as_deref(), Some("öğrenci"));
        assert_eq!(oneri("Goruyorum").as_deref(), Some("görüyorum"));
        assert_eq!(oneri("cicek").as_deref(), Some("çiçek"));
        // Doğru kelimeye ve tanınmayan söze öneri yok.
        assert_eq!(oneri("kitap"), None);
        assert_eq!(oneri("xyzq"), None);
    }

    #[test]
    fn karar_sozluksuz_cozumleyiciye_bakar() {
        assert!(karar("hikâye", None));
        assert!(!karar("herkez", None));
    }
}
