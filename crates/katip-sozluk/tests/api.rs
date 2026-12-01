//! Okuma API'sinin, gerçek yazıcı koduyla geçici dizinde kurulan küçük bir
//! veritabanı üzerinde sınanması.

use katip_sozluk::{Birlestirici, Cinsiyet, Eslesme, Hata, IliskiTipi, Kaynak, Ornek, Ozet, OzelAdTuru, SozTipi, Sozluk, Tur};

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

fn kur() -> (tempfile::TempDir, Sozluk, Ozet) {
    let dizin = tempfile::tempdir().unwrap();
    let yol = dizin.path().join("sozluk.db");
    let mut b = Birlestirici::yeni();
    b.kaynak_dosyasi(Kaynak::Kenet, Some("2026-01-02"), "abc123");

    // Tanımlar: düşük öncelikli kaynak önce eklenir; sıra yine de önceliğe göre olmalı.
    b.tanim_ekle(Kaynak::Vikisozluk, "göz", Tur::Ad, "görme organı.", &s(&["Gözü iki numara miyop."]), &s(&["organlar"]));
    b.tanim_ekle(Kaynak::Vikisozluk, "göz", Tur::Ad, "Çekmece", &[], &[]);
    b.tanim_ekle(Kaynak::Kenet, "göz", Tur::Ad, "Görme organı", &[], &[]);
    b.tanim_ekle(Kaynak::Kenet, "göz", Tur::Ad, "Bakış, görüş", &s(&["Gözleri çok keskindi."]), &[]);
    b.tanim_ekle(Kaynak::Kenet, "güzel", Tur::Sifat, "Göze ve kulağa hoş gelen", &[], &[]);
    b.tanim_ekle(Kaynak::Vikisozluk, "güzel", Tur::Sifat, "göze ve kulağa hoş gelen, hayranlık uyandıran", &[], &[]);
    b.tanim_ekle(Kaynak::Vikisozluk, "güzel", Tur::Ad, "hoşa giden kadın veya kız", &[], &[]);
    b.tanim_ekle(Kaynak::Kenet, "göz atmak", Tur::Eylem, "Kısa bir süre bakıvermek", &[], &[]);
    b.tanim_ekle(Kaynak::Kenet, "gözlük", Tur::Ad, "Görme kusurlarını düzeltmeye yarayan camlı araç", &[], &[]);
    b.tanim_ekle(Kaynak::Kenet, "kar", Tur::Ad, "Beyaz ve hafif billurlar biçiminde yağan su buharı", &[], &[]);
    b.tanim_ekle(Kaynak::Kenet, "kâr", Tur::Ad, "Kazanç", &[], &[]);
    b.tanim_ekle(Kaynak::Kenet, "kâğıt", Tur::Ad, "Yazı yazmaya yarayan ince yaprak", &[], &[]);
    b.tanim_ekle(Kaynak::Kenet, "ışık", Tur::Ad, "Cisimleri görmeyi sağlayan enerji", &[], &[]);
    b.tanim_ekle(Kaynak::Vikisozluk, "Ankara", Tur::OzelAd, "Türkiye'nin başkenti", &[], &[]);
    b.tanim_ekle(Kaynak::Kenet, "hızlı", Tur::Sifat, "Çabuk, seri", &[], &[]);
    b.tanim_ekle(Kaynak::Kenet, "iyi", Tur::Sifat, "İstenilen nitelikleri taşıyan", &[], &[]);
    b.tanim_ekle(Kaynak::Kenet, "olmak", Tur::Eylem, "Meydana gelmek", &[], &[]);
    // Aynı KeNet kümesinin üyeleri aynı tanımı paylaşır; Vikisözlük'teki ortak metinler paylaşım sayılmaz.
    b.tanim_ekle(Kaynak::Kenet, "seri", Tur::Sifat, "Çabuk, seri", &[], &[]);
    b.tanim_ekle(Kaynak::Kenet, "kötü", Tur::Sifat, "İstenilen nitelikte olmayan", &[], &[]);
    b.tanim_ekle(Kaynak::Vikisozluk, "Kaya", Tur::OzelAd, "Bir soyadı", &[], &[]);
    b.tanim_ekle(Kaynak::Vikisozluk, "Demir", Tur::OzelAd, "Bir soyadı", &[], &[]);
    // Tanımsız, aksansız yazılmış ilişki ucu madde başına taşınır.
    b.iliski_ekle(Kaynak::EsAnlam, IliskiTipi::ZitAnlam, "iyi", "kotu");
    b.iliski_ekle(Kaynak::EsAnlam, IliskiTipi::EsAnlam, "guzel", "hoş");
    // Reddedilmesi gerekenler
    assert!(!b.tanim_ekle(Kaynak::Kenet, "boş", Tur::Ad, " . ", &[], &[]));
    assert!(!b.tanim_ekle(Kaynak::Kenet, "(özel isim)", Tur::Ad, "Bir yer tutucu", &[], &[]));

    // İlişkiler: ters yön ve farklı kaynak aynı çifte birleşir.
    b.iliski_ekle(Kaynak::Kenet, IliskiTipi::EsAnlam, "hızlı", "çabuk");
    b.iliski_ekle(Kaynak::EsAnlam, IliskiTipi::EsAnlam, "Çabuk", "HIZLI");
    b.iliski_ekle(Kaynak::EsAnlam, IliskiTipi::EsAnlam, "hızlı", "süratli");
    b.iliski_ekle(Kaynak::Kenet, IliskiTipi::ZitAnlam, "iyi", "kötü");
    b.iliski_ekle(Kaynak::Vikisozluk, IliskiTipi::ZitAnlam, "kötü", "iyi");
    // Çelişki: yüksek öncelikli kaynak "zıt" derken düşük öncelikli "eş" diyor.
    b.iliski_ekle(Kaynak::EsAnlam, IliskiTipi::EsAnlam, "iyi", "kötü");
    assert!(!b.iliski_ekle(Kaynak::EsAnlam, IliskiTipi::EsAnlam, "iyi", "İYİ"));
    assert!(!b.iliski_ekle(Kaynak::EsAnlam, IliskiTipi::EsAnlam, "milyon", "1.000.000"));

    // Deyimler ve atasözleri: noktalama/büyük harf farkı birleşir.
    b.soz_ekle(Kaynak::Vikisozluk, SozTipi::Atasozu, "damlaya damlaya göl olur", Some("Azar azar biriken şeyler çoğalır."), None);
    b.soz_ekle(Kaynak::AtasozuDeyim, SozTipi::Atasozu, "Damlaya damlaya göl olur.", Some("Küçük birikimler zamanla büyük bir değere ulaşır."), None);
    b.soz_ekle(Kaynak::Vikisozluk, SozTipi::Deyim, "göz boyamak", Some("gösterişle aldatmak"), Some("Göz boyamaktan başka bir şey yapmıyor."));
    b.soz_ekle(Kaynak::AtasozuDeyim, SozTipi::Deyim, "Göz boyamak", Some("Gösterişle aldatmak."), None);
    b.soz_ekle(Kaynak::Vikisozluk, SozTipi::Deyim, "gözden düşmek", Some("değerini yitirmek"), None);
    b.soz_ekle(Kaynak::Vikisozluk, SozTipi::Deyim, "gözlüğünü takmak", Some("dikkatle bakmak"), None);
    b.soz_ekle(Kaynak::Vikisozluk, SozTipi::Atasozu, "Göz görmeyince gönül katlanır", None, None);
    assert!(!b.soz_ekle(Kaynak::Vikisozluk, SozTipi::Deyim, "köprü", None, None));

    b.cekim_ekle("gözler", "göz");
    b.cekim_ekle("gözden", "göz");
    b.cekim_ekle("bilinmeyenler", "bilinmeyen");

    b.siklik_ekle(Kaynak::Derlemtr, "iyi", 40, 900_000);
    b.siklik_ekle(Kaynak::FrequencyWords, "iyi", 12, 1_500_000);
    b.siklik_ekle(Kaynak::FrequencyWords, "göz", 800, 20_000);
    b.siklik_ekle(Kaynak::FrequencyWords, "gözlük", 9000, 900);
    b.siklik_ekle(Kaynak::Derlemtr, "olur", 55, 700_000);

    b.etkisiz_ekle(Kaynak::Trstop, "olur");
    b.etkisiz_ekle(Kaynak::Trstop, "ve");
    b.etkisiz_ekle(Kaynak::Trstop, "Ve");

    b.yanlis_ekle(Kaynak::StarlangYanlis, "herkez", "herkes", None);
    b.yanlis_ekle(Kaynak::StarlangYanlis, "yanlız", "yalnızca", None);
    b.yanlis_ekle(Kaynak::Katip, "yanlız", "yalnız", Some("\"yalın\" kökünden gelir."));
    // Geçerli bir madde başı ya da çekimli biçim otomatik listeden yanlış sayılamaz.
    b.yanlis_ekle(Kaynak::StarlangYanlis, "kar", "kâr", None);
    b.yanlis_ekle(Kaynak::StarlangYanlis, "gözler", "gözlər", None);

    // Yeni kayıt türleri: türsüz tanım, yazarlı örnek, köken, birleşik, yazım, özel ad, bulmaca, tipsiz söz.
    b.tanim_ekle_ayrintili(Kaynak::WordDataCsv, "acube", Some(Tur::Ad), "Tuhaf kimse", &[Ornek::yeni("Acubelerin diline düştü.", Some("P. Safa"))], &[]);
    b.kelime_bilgisi_ekle(Kaynak::WordDataCsv, "acube", Some("Arapça uʿcūbe"), Some("acu:be"));
    b.tanim_ekle_ayrintili(Kaynak::TurkceSozlukSql, "acube", None, "tuhaf kimse.", &[], &[]);
    b.tanim_ekle_ayrintili(Kaynak::TurkceSozlukSql, "acube", None, "Şaşılacak şey", &[], &[]);
    b.tanim_ekle_ayrintili(Kaynak::TurkceSozlukSql, "güzel", None, "Biçimli", &[], &[]);
    b.birlesik_ekle(Kaynak::WordDataCsv, "göz", "gözyaşı");
    b.yazim_ekle(Kaynak::ImlaKilavuzu, "abacılık", Some("-ğı"));
    b.yazim_ekle(Kaynak::KelimeListesi, "abacılık", None);
    b.yazim_ekle(Kaynak::ImlaKilavuzu, "kâğıt", None);
    b.ozel_ad_ekle(Kaynak::ErkekIsimler, "Deniz", OzelAdTuru::Kisi, Some(Cinsiyet::Erkek), None, None, None);
    b.ozel_ad_ekle(Kaynak::KadinIsimler, "Deniz", OzelAdTuru::Kisi, Some(Cinsiyet::Kadin), None, None, None);
    b.ozel_ad_ekle(Kaynak::IsimlerSozlugu, "Deniz", OzelAdTuru::Kisi, None, Some("Tür."), None, Some("Büyük su kütlesi."));
    b.ozel_ad_ekle(Kaynak::YerIsimleri, "Iğdır", OzelAdTuru::Yer, None, None, None, None);
    assert!(!b.ozel_ad_ekle(Kaynak::TumIsimler, "Devr˜m", OzelAdTuru::Kisi, None, None, None, None));
    b.bulmaca_ekle(Kaynak::BulmacaSql, "Aksak, topal", "leng");
    b.bulmaca_ekle(Kaynak::BulmacaSql, "Bir nota", "do, re");
    b.soz_ekle_tipsiz(Kaynak::WordDataCsv, None, "göz (veya gözünün) ucuyla bakmak", Some("Belli etmeden bakmak"), None);
    b.soz_ekle(Kaynak::Vikisozluk, SozTipi::Deyim, "göz ucuyla bakmak", Some("belli etmeden bakmak"), None);
    b.soz_ekle_tipsiz(Kaynak::WordDataCsv, None, "aba altında er yatar", Some("Giyim kuşam kişiliğe ölçü olamaz"), None);
    b.soz_ekle_tipsiz(Kaynak::WordDataCsv, None, "gözü açık", None, None);

    let ozet = b.yaz(&yol).unwrap();
    let sozluk = Sozluk::ac(&yol).unwrap();
    (dizin, sozluk, ozet)
}

#[test]
fn ara_tanimlari_birlestirir_ve_siralar() {
    let (_d, sz, ozet) = kur();
    let g = sz.ara("göz").unwrap().unwrap();
    assert_eq!(g.kelime, "göz");
    assert_eq!(g.eslesme, Eslesme::Tam);
    assert_eq!(g.siklik_sirasi, Some(800));
    assert_eq!(g.turler.len(), 1);
    let t = &g.turler[0];
    assert_eq!(t.tur, Tur::Ad);
    assert_eq!(t.tur_adi, "ad");
    // 4 kayıt → 3 tanım; KeNet'inkiler önce, numaralar ardışık.
    let metinler: Vec<&str> = t.tanimlar.iter().map(|x| x.metin.as_str()).collect();
    assert_eq!(metinler, ["Görme organı", "Bakış, görüş", "Çekmece"]);
    assert_eq!(t.tanimlar.iter().map(|x| x.no).collect::<Vec<_>>(), [1, 2, 3]);
    // Birleşen tanım iki kaynağı da taşır; örnek ve etiket düşük öncelikliden devralınır.
    assert_eq!(t.tanimlar[0].kaynaklar, ["kenet", "vikisozluk"]);
    assert_eq!(t.tanimlar[0].ornekler, ["Gözü iki numara miyop."]);
    assert_eq!(t.tanimlar[0].ornek_kaynagi.as_deref(), Some("vikisozluk"));
    assert_eq!(t.tanimlar[0].etiketler, ["organlar"]);
    assert_eq!(t.tanimlar[2].kaynaklar, ["vikisozluk"]);
    assert_eq!(ozet.birlesme.tanim_tam_tekrar, 2);

    // Deyimler ve atasözleri: çekimli biçimler ("gözden") bağlanır, "gözlüğünü" bağlanmaz.
    let deyimler: Vec<&str> = g.deyimler.iter().map(|d| d.metin.as_str()).collect();
    assert_eq!(deyimler, ["göz boyamak", "gözden düşmek", "göz (veya gözünün) ucuyla bakmak", "gözü açık"]);
    assert_eq!(g.deyim_sayisi, 4);
    // Ayraçlı seçenek anahtara girmez: iki kaynağın kaydı birleşir, metin yüksek önceliklininkidir.
    assert_eq!(g.deyimler[2].kaynaklar, ["word-data-csv", "vikisozluk"]);
    assert_eq!(g.deyimler[2].anlamlar.len(), 1);
    assert_eq!(g.atasozleri.len(), 1);
    assert_eq!(g.atasozleri[0].metin, "Göz görmeyince gönül katlanır.");
    assert_eq!(g.birlesikler, ["göz atmak", "gözyaşı"]);
    assert!(g.benzer_yazilanlar.is_empty());

    let gozluk = sz.ara("gözlük").unwrap().unwrap();
    assert_eq!(gozluk.deyimler.len(), 1);
    assert_eq!(gozluk.deyimler[0].metin, "gözlüğünü takmak");
}

#[test]
fn ara_benzer_tanimlari_ve_turleri_ayirir() {
    let (_d, sz, ozet) = kur();
    let g = sz.ara("GÜZEL").unwrap().unwrap();
    assert_eq!(g.turler.iter().map(|t| t.tur).collect::<Vec<_>>(), [Tur::Ad, Tur::Sifat, Tur::Diger]);
    // "hayranlık uyandıran" eki farklı bir tanım sayılır (Jaccard < 0,8).
    assert_eq!(g.turler[1].tanimlar.len(), 2);
    assert_eq!(ozet.birlesme.tanim_benzer_tekrar, 0);
    assert_eq!(ozet.birlesme.tanim_reddedilen, 2);
}

#[test]
fn ara_aksansiz_buyuk_harfli_ve_cekimli_sorgular() {
    let (_d, sz, _) = kur();
    // Katlanmış eşleşme
    let g = sz.ara("kagit").unwrap().unwrap();
    assert_eq!((g.kelime.as_str(), g.eslesme), ("kâğıt", Eslesme::Duz));
    let g = sz.ara("goz").unwrap().unwrap();
    assert_eq!((g.kelime.as_str(), g.eslesme), ("göz", Eslesme::Duz));
    // Türkçe büyük harf: IŞIK → ışık (ASCII küçültme "isik" verirdi ama yine bulunurdu; Tam olmalı)
    let g = sz.ara("IŞIK").unwrap().unwrap();
    assert_eq!((g.kelime.as_str(), g.eslesme), ("ışık", Eslesme::Tam));
    let g = sz.ara("isik").unwrap().unwrap();
    assert_eq!((g.kelime.as_str(), g.eslesme), ("ışık", Eslesme::Duz));
    // Şapkalı/şapkasız ayrı maddeler; tam eşleşme önceliklidir.
    let kar = sz.ara("kar").unwrap().unwrap();
    assert_eq!(kar.kelime, "kar");
    assert_eq!(kar.benzer_yazilanlar, ["kâr"]);
    let kar2 = sz.ara("KÂR").unwrap().unwrap();
    assert_eq!(kar2.kelime, "kâr");
    assert_eq!(kar2.turler[0].tanimlar[0].metin, "Kazanç");
    // Özel adın gösterim biçimi korunur.
    assert_eq!(sz.ara("ankara").unwrap().unwrap().kelime, "Ankara");
    // Çekimli biçim köke yönlenir.
    let g = sz.ara("Gözler").unwrap().unwrap();
    assert_eq!((g.kelime.as_str(), g.eslesme), ("göz", Eslesme::Cekim));
    assert_eq!(sz.kokler("gözden").unwrap(), ["göz"]);
    assert!(sz.kokler("bilinmeyenler").unwrap().is_empty());
    assert!(sz.ara("yokböylebirşey").unwrap().is_none());
    assert!(sz.ara("  ").unwrap().is_none());
}

#[test]
fn es_ve_zit_anlamlilar_simetrik_ve_kaynakli() {
    let (_d, sz, ozet) = kur();
    let es = sz.es_anlamlilar("hızlı").unwrap();
    assert_eq!(es.iter().map(|i| i.kelime.as_str()).collect::<Vec<_>>(), ["çabuk", "süratli"]);
    assert_eq!(es[0].kaynaklar, ["kenet", "es-anlam"]);
    assert_eq!(es[1].kaynaklar, ["es-anlam"]);
    // Ters yönden ve aksansız sorguyla da aynı çift
    let ters = sz.es_anlamlilar("cabuk").unwrap();
    assert_eq!(ters.len(), 1);
    assert_eq!(ters[0].kelime, "hızlı");

    let zit = sz.zit_anlamlilar("iyi").unwrap();
    assert_eq!(zit.len(), 1);
    assert_eq!(zit[0].kelime, "kötü");
    // Tanımsız "kotu" ayrı bir sözcük olarak kalmaz; ilişkisi "kötü" çiftine eklenir.
    assert_eq!(zit[0].kaynaklar, ["kenet", "vikisozluk", "es-anlam"]);
    assert_eq!(sz.zit_anlamlilar("kötü").unwrap()[0].kelime, "iyi");
    assert_eq!(sz.ara("kotu").unwrap().unwrap().kelime, "kötü");
    // Çelişen düşük öncelikli "eş anlam" atılmıştır.
    assert!(sz.es_anlamlilar("iyi").unwrap().is_empty());
    assert_eq!(ozet.birlesme.iliski_celisen, 1);
    assert_eq!(ozet.birlesme.iliski_reddedilen, 2);
    assert!(sz.es_anlamlilar("yok").unwrap().is_empty());
    // "guzel" ayrı bir sözcük olarak kalmaz, "güzel" maddesine taşınır.
    assert_eq!(sz.es_anlamlilar("güzel").unwrap()[0].kelime, "hoş");
    assert_eq!(sz.es_anlamlilar("hoş").unwrap()[0].kelime, "güzel");
    assert_eq!(ozet.birlesme.iliski_aksansiz_tasinan, 2);
    // Anlam düzeyinde eş anlamlılar
    let hizli = sz.ara("hızlı").unwrap().unwrap();
    assert_eq!(hizli.turler[0].tanimlar[0].es_anlamlilar, ["seri"]);
    assert!(sz.ara("kaya").unwrap().unwrap().turler[0].tanimlar[0].es_anlamlilar.is_empty());
    // ara() aynı listeleri taşır
    assert_eq!(hizli.es_anlamlilar.len(), 2);
}

#[test]
fn onerile_on_ek_ve_siklik_sirasi() {
    let (_d, sz, _) = kur();
    // Sıklığı bilinenler önce (göz=800, gözlük=9000), sonra kısa olanlar.
    assert_eq!(sz.onerile("goz", 10).unwrap(), ["göz", "gözlük", "göz atmak"]);
    // Yazım listesindeki tanımsız sözcükler de önerilir.
    assert_eq!(sz.onerile("abac", 10).unwrap(), ["abacılık"]);
    // Tanımı olanlar, yalnızca yazım listesinde olanlardan önce gelir.
    assert_eq!(sz.onerile("a", 10).unwrap(), ["acube", "Ankara", "abacılık"]);
    assert_eq!(sz.onerile("GÖ", 1).unwrap(), ["göz"]);
    assert_eq!(sz.onerile("ka", 10).unwrap(), ["kar", "kâr", "Kaya", "kâğıt"]);
    // Yalnızca ilişkide geçen (tanımsız) sözcükler önerilmez ama aranabilir.
    assert!(sz.onerile("sürat", 10).unwrap().is_empty());
    assert!(sz.ara("süratli").unwrap().unwrap().turler.is_empty());
    assert_eq!(sz.onerile("ank", 10).unwrap(), ["Ankara"]);
    assert!(sz.onerile("", 10).unwrap().is_empty());
    assert!(sz.onerile("zzz", 10).unwrap().is_empty());
}

#[test]
fn deyim_ara_tam_metin() {
    let (_d, sz, ozet) = kur();
    let r = sz.deyim_ara("damlaya", None, 10).unwrap();
    assert_eq!(r.len(), 1);
    let a = &r[0];
    assert_eq!(a.tip, SozTipi::Atasozu);
    // Gösterim metni yüksek öncelikli kaynaktan, büyük harf ve noktayla.
    assert_eq!(a.metin, "Damlaya damlaya göl olur.");
    assert_eq!(a.kaynaklar, ["vikisozluk", "atasozu-deyim"]);
    assert_eq!(a.anlamlar.len(), 2);
    assert_eq!(a.anlamlar[0].kaynaklar, ["vikisozluk"]);

    // Katlanmış ve ön ekli arama; metinde geçenler anlamda geçenlerden önce.
    let r = sz.deyim_ara("goz", None, 10).unwrap();
    let metinler: Vec<&str> = r.iter().map(|x| x.metin.as_str()).collect();
    assert_eq!(metinler.len(), 6);
    assert!(metinler.contains(&"gözden düşmek"));
    assert!(metinler.contains(&"gözlüğünü takmak"));
    // Tip süzgeci
    let r = sz.deyim_ara("göz", Some(SozTipi::Atasozu), 10).unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].metin, "Göz görmeyince gönül katlanır.");
    assert!(r[0].anlamlar.is_empty());
    // Anlam metninde arama ve birleşmiş anlam
    let r = sz.deyim_ara("gösterişle aldatmak", Some(SozTipi::Deyim), 10).unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].metin, "göz boyamak");
    assert_eq!(r[0].anlamlar.len(), 1);
    assert_eq!(r[0].anlamlar[0].kaynaklar, ["vikisozluk", "atasozu-deyim"]);
    assert_eq!(r[0].anlamlar[0].ornek.as_deref(), Some("Göz boyamaktan başka bir şey yapmıyor."));
    // Birden çok sözcük: hepsi geçmeli
    assert_eq!(sz.deyim_ara("gol damla", None, 10).unwrap().len(), 1);
    assert!(sz.deyim_ara("göl deniz", None, 10).unwrap().is_empty());
    // FTS sözdizimi karakterleri sorguyu bozmaz
    assert!(sz.deyim_ara("\"göz*) (", None, 10).unwrap().len() >= 3);
    assert!(sz.deyim_ara("  ", None, 10).unwrap().is_empty());
    assert_eq!(sz.deyim_ara("goz", None, 2).unwrap().len(), 2);

    assert_eq!(ozet.birlesme.soz_tekrar, 3);
    assert_eq!(ozet.birlesme.soz_anlam_tekrar, 2);
    assert_eq!(ozet.birlesme.soz_reddedilen, 1);
}

#[test]
fn rastgele_atasozu_anlamli_olanlardan() {
    let (_d, sz, _) = kur();
    for _ in 0..5 {
        let a = sz.rastgele_atasozu().unwrap().unwrap();
        assert_eq!(a.tip, SozTipi::Atasozu);
        assert!(!a.anlamlar.is_empty());
    }
}

#[test]
fn siklik_etkisiz_yanlis() {
    let (_d, sz, ozet) = kur();
    let f = sz.siklik("İyi").unwrap().unwrap();
    assert_eq!(f.sira, 12);
    assert_eq!(f.derlem.unwrap().sira, 40);
    assert_eq!(f.altyazi.unwrap().adet, 1_500_000);
    let f = sz.siklik("olur").unwrap().unwrap();
    assert!(f.altyazi.is_none());
    assert!(sz.siklik("yok").unwrap().is_none());

    assert!(sz.etkisiz_mi("VE").unwrap());
    assert!(!sz.etkisiz_mi("göz").unwrap());
    assert_eq!(sz.etkisiz_kelimeler().unwrap(), ["olur", "ve"]);
    // "olur" etkisiz olduğundan atasözü "olmak" maddesine bağlanmaz.
    assert!(sz.ara("olmak").unwrap().unwrap().atasozleri.is_empty());

    let d = sz.yanlis_yazim("Herkez").unwrap().unwrap();
    assert_eq!((d.dogru.as_str(), d.kaynak.as_str()), ("herkes", "starlang-yanlis"));
    // Yerel liste otomatik listeyi ezer.
    let d = sz.yanlis_yazim("yanlız").unwrap().unwrap();
    assert_eq!((d.dogru.as_str(), d.kaynak.as_str()), ("yalnız", "katip"));
    assert!(d.aciklama.is_some());
    assert!(sz.yanlis_yazim("kar").unwrap().is_none());
    assert!(sz.yanlis_yazim("gözler").unwrap().is_none());
    assert!(sz.yanlis_yazim("göz").unwrap().is_none());
    assert_eq!(ozet.birlesme.yanlis_cakisan, 2);
}

#[test]
fn kaynaklar_istatistik_ve_json() {
    let (_d, sz, ozet) = kur();
    let k = sz.kaynaklar();
    assert_eq!(k.len(), Kaynak::HEPSI.len());
    let kod = |c: &str| k.iter().find(|x| x.kod == c).unwrap();
    assert!(kod("kenet").dahil && !kod("trstop").tarih.is_some());
    assert_eq!(kod("word-data-csv").lisans, "belirtilmemiş — proje sahibi inceleyecek");
    assert_eq!((kod("imla-kilavuzu").sayim.yazim, kod("kelimelistesi").sayim.yazim), (2, 1));
    assert_eq!((kod("bulmaca-sql").sayim.bulmaca, kod("yer-isimleri").sayim.ozel_ad, kod("word-data-csv").sayim.koken), (2, 1, 1));
    assert_eq!(k[0].kod, "katip");
    assert_eq!(k[0].lisans, "AGPL-3.0");
    let kenet = kod("kenet");
    assert_eq!(kenet.lisans, "CC BY-SA 4.0");
    assert_eq!(kenet.tarih.as_deref(), Some("2026-01-02"));
    assert_eq!(kenet.sha256.as_deref(), Some("abc123"));
    assert_eq!(kenet.sayim.es_anlam, 1);
    assert_eq!(kenet.sayim.zit_anlam, 1);
    assert_eq!(kod("vikisozluk").sayim.cekim, 2);
    assert_eq!(kod("vikisozluk").sayim.atasozu, 2);
    assert_eq!(kod("atasozu-deyim").sayim.deyim, 1);
    assert!(k.iter().all(|x| !x.atif.is_empty() && !x.lisans.is_empty()));

    let ist = sz.istatistik().unwrap();
    assert_eq!(ist.sayim.deyim, 5);
    assert_eq!(ist.sayim.atasozu, 3);
    assert_eq!(ist.sayim.es_anlam, 3);
    assert_eq!(ist.sayim.zit_anlam, 1);
    assert_eq!(ist.sayim.cekim, 2);
    assert_eq!(ist.sayim.etkisiz, 2);
    assert_eq!(ist.sayim.yanlis, 2);
    assert_eq!(ist.sayim, ozet.toplam);
    assert_eq!(ist.kelime, ozet.kelime);
    // Ham sayım tekrarları da sayar: KeNet 2 ilişki ekledi.
    let ham_kenet = ozet.kaynaklar.iter().find(|x| x.kod == "kenet").unwrap();
    assert_eq!(ham_kenet.kod, "kenet");
    assert_eq!(ham_kenet.ham.es_anlam + ham_kenet.ham.zit_anlam, 2);
    assert!(ozet.boyut_bayt > 0);

    // camelCase JSON
    let j = serde_json::to_value(sz.ara("göz").unwrap().unwrap()).unwrap();
    assert_eq!(j["eslesme"], "tam");
    assert_eq!(j["siklikSirasi"], 800);
    assert_eq!(j["turler"][0]["turAdi"], "ad");
    assert_eq!(j["turler"][0]["tur"], "ad");
    assert_eq!(j["turler"][0]["tanimlar"][0]["ornekKaynagi"], "vikisozluk");
    assert!(j["esAnlamlilar"].is_array() && j["zitAnlamlilar"].is_array());
    assert_eq!(j["deyimler"][0]["tip"], "deyim");
    assert_eq!(j["deyimSayisi"], 4);
    let j = serde_json::to_value(&ist).unwrap();
    assert!(j["esAnlam"].is_number() && j["semaSurumu"].is_number() && j["anlamMetni"].is_number());
    let j = serde_json::to_value(kod("kenet")).unwrap();
    assert_eq!(j["lisansUrl"], "https://creativecommons.org/licenses/by-sa/4.0/");
    assert!(j["sayim"]["zitAnlam"].is_number());
}

#[test]
fn yazim_belirlenimli_ve_sema_denetimi() {
    let (d1, _s1, _) = kur();
    let (d2, _s2, _) = kur();
    let a = std::fs::read(d1.path().join("sozluk.db")).unwrap();
    let b = std::fs::read(d2.path().join("sozluk.db")).unwrap();
    assert_eq!(a, b, "aynı girdiler aynı baytları üretmeli");

    // Sözlük olmayan bir SQLite dosyası reddedilir.
    let yol = d1.path().join("baska.db");
    rusqlite::Connection::open(&yol).unwrap().execute_batch("CREATE TABLE x(y);").unwrap();
    match Sozluk::ac(&yol) {
        Err(Hata::UyumsuzSema { bulunan: None, .. }) => {}
        Err(e) => panic!("beklenmeyen hata: {e}"),
        Ok(_) => panic!("uyumsuz dosya açıldı"),
    }
    assert!(Sozluk::ac(d1.path().join("yok.db")).is_err());
}

#[test]
fn yerel_kaynak_turleri() {
    let (_d, sz, _) = kur();
    // Yazarlı örnek, köken, söyleyiş; türsüz tanımlar var olan maddeye yerleşir.
    let g = sz.ara("acube").unwrap().unwrap();
    assert_eq!((g.koken.as_deref(), g.telaffuz.as_deref(), g.koken_kaynagi.as_deref()), (Some("Arapça uʿcūbe"), Some("acu:be"), Some("word-data-csv")));
    assert_eq!(g.turler.len(), 1);
    let t = &g.turler[0].tanimlar;
    assert_eq!(t.len(), 2);
    assert_eq!(t[0].kaynaklar, ["word-data-csv", "turkce-sozluk-sql"]);
    assert_eq!(t[0].ornekler[0], Ornek { metin: "Acubelerin diline düştü.".into(), yazar: Some("P. Safa".into()) });
    assert_eq!(t[1].kaynaklar, ["turkce-sozluk-sql"]);
    // Birden çok türü olan sözcükte türsüz tanım "diğer" maddesine gider.
    let guzel = sz.ara("güzel").unwrap().unwrap();
    assert_eq!(guzel.turler.last().unwrap().tur, Tur::Diger);
    let j = serde_json::to_value(&g).unwrap();
    assert_eq!(j["turler"][0]["tanimlar"][0]["ornekler"][0]["yazar"], "P. Safa");

    // Yazım listesi
    let y = sz.yazim("Abacılık").unwrap().unwrap();
    assert_eq!((y.kelime.as_str(), y.ek.as_deref()), ("abacılık", Some("-ğı")));
    assert_eq!(y.kaynaklar, ["imla-kilavuzu", "kelimelistesi"]);
    assert!(sz.yazim_var_mi("kâğıt").unwrap());
    assert!(!sz.yazim_var_mi("kagit").unwrap());
    assert!(!sz.yazim_var_mi("göz").unwrap());
    assert!(sz.ara("abacılık").unwrap().unwrap().turler.is_empty());
    assert_eq!(sz.ara("kâğıt").unwrap().unwrap().yazim.unwrap().kelime, "kâğıt");

    // Özel adlar
    let d = sz.ozel_ad("deniz").unwrap();
    assert_eq!(d.len(), 1);
    assert_eq!((d[0].ad.as_str(), d[0].tur, d[0].cinsiyet), ("Deniz", OzelAdTuru::Kisi, Some(Cinsiyet::Uniseks)));
    assert_eq!(d[0].anlam.as_deref(), Some("Büyük su kütlesi."));
    assert_eq!(d[0].kaynaklar, ["erkek-isimler", "kadin-isimler", "isimler-sozlugu"]);
    let i = sz.ozel_ad("IĞDIR").unwrap();
    assert_eq!((i[0].ad.as_str(), i[0].tur, i[0].cinsiyet), ("Iğdır", OzelAdTuru::Yer, None));
    assert_eq!(sz.ozel_ad("igdir").unwrap().len(), 1);
    assert!(sz.ozel_ad("yok").unwrap().is_empty());

    // Bulmaca
    let r = sz.bulmaca_ara("aksak", 5).unwrap();
    assert_eq!((r.len(), r[0].cevap.as_str()), (1, "leng"));
    assert_eq!(sz.bulmaca_ara("LENG", 5).unwrap().len(), 1);
    assert_eq!(sz.bulmaca_ara("not", 5).unwrap()[0].soru, "Bir nota");
    assert!(sz.bulmaca_ara("ota", 5).unwrap().is_empty());
    assert!(sz.bulmaca_ara("%", 5).unwrap().is_empty());

    // Tipi bildirilmeyen sözler: uzun tümce atasözü, kısa/mastarlı olan deyim sayılır.
    let a = &sz.deyim_ara("aba altında", None, 5).unwrap()[0];
    assert_eq!((a.tip, a.metin.as_str()), (SozTipi::Atasozu, "Aba altında er yatar."));
    assert_eq!(sz.deyim_ara("gözü açık", None, 5).unwrap()[0].tip, SozTipi::Deyim);
}
