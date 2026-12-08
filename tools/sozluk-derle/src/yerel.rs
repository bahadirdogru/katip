//! Yerel kaynak ("Katip", AGPL-3.0): `veri/yerel/*.tsv`.
//!
//! Biçim: UTF-8, sekmeyle ayrılmış; `#` ile başlayan ve boş satırlar yok
//! sayılır; ilk veri satırı sütun adlarıdır. Eksik son sütunlar boş kabul
//! edilir. Olmayan dosya atlanır.
//!
//! | dosya              | sütunlar                      |
//! |--------------------|-------------------------------|
//! | `sozluk.tsv`       | kelime, tur, tanim, ornek     |
//! | `es_anlam.tsv`     | kelime, es_anlamli            |
//! | `zit_anlam.tsv`    | kelime, zit_anlamli           |
//! | `deyimler.tsv`     | deyim, anlam, ornek           |
//! | `atasozleri.tsv`   | atasozu, anlam                |
//! | `yanlis_dogru.tsv` | yanlis, dogru, aciklama       |
//!
//! Üçüncü taraf kaynaklardan süzülmüş listeler aynı biçimde kendi klasöründedir
//! (`yerel/mythes-tr/`, `yerel/conceptnet/`) ve kendi kaynağıyla etiketlenir.
//!
//! `es_anlamli` / `zit_anlamli` hücresinde `;` ile birden çok sözcük verilebilir.

use crate::indir::onaltilik;
use katip_sozluk::{Birlestirici, IliskiTipi, Kaynak, SozTipi, Tur};
use sha2::{Digest, Sha256};
use std::path::Path;

pub const DOSYALAR: [(&str, &[&str]); 6] = [
    ("sozluk.tsv", &["kelime", "tur", "tanim", "ornek"]),
    ("es_anlam.tsv", &["kelime", "es_anlamli"]),
    ("zit_anlam.tsv", &["kelime", "zit_anlamli"]),
    ("deyimler.tsv", &["deyim", "anlam", "ornek"]),
    ("atasozleri.tsv", &["atasozu", "anlam"]),
    ("yanlis_dogru.tsv", &["yanlis", "dogru", "aciklama"]),
];

/// Bir TSV metnini ayrıştırır; her satır `sutunlar.len()` hücreye tamamlanır.
/// Dönen çiftin ilk öğesi dosyadaki satır numarasıdır.
pub fn tsv_ayristir(ad: &str, icerik: &str, sutunlar: &[&str]) -> Result<Vec<(usize, Vec<String>)>, String> {
    let mut satirlar = Vec::new();
    let mut baslik_goruldu = false;
    for (i, satir) in icerik.trim_start_matches('\u{feff}').lines().enumerate() {
        let no = i + 1;
        if satir.trim().is_empty() || satir.trim_start().starts_with('#') {
            continue;
        }
        let hucreler: Vec<String> = satir.split('\t').map(|h| h.trim().to_string()).collect();
        if !baslik_goruldu {
            if hucreler != sutunlar {
                return Err(format!("{ad}:{no}: başlık satırı '{}' olmalı", sutunlar.join("<sekme>")));
            }
            baslik_goruldu = true;
            continue;
        }
        if hucreler.len() > sutunlar.len() {
            return Err(format!("{ad}:{no}: {} sütun bekleniyordu, {} bulundu", sutunlar.len(), hucreler.len()));
        }
        if hucreler[0].is_empty() {
            return Err(format!("{ad}:{no}: ilk sütun ({}) boş olamaz", sutunlar[0]));
        }
        let mut h = hucreler;
        h.resize(sutunlar.len(), String::new());
        satirlar.push((no, h));
    }
    Ok(satirlar)
}

fn dolu(s: &str) -> Option<&str> {
    (!s.is_empty()).then_some(s)
}

/// Tek bir yerel dosyanın satırlarını birleştiriciye ekler; kabul edilen kayıt sayısını döndürür.
pub fn dosya_ekle(k: Kaynak, ad: &str, icerik: &str, b: &mut Birlestirici) -> Result<u32, String> {
    let sutunlar = DOSYALAR.iter().find(|(d, _)| *d == ad).ok_or(format!("{ad}: bilinmeyen yerel dosya"))?.1;
    let mut kabul = 0u32;
    for (no, h) in tsv_ayristir(ad, icerik, sutunlar)? {
        let ok = match ad {
            "sozluk.tsv" => {
                let tur = Tur::coz(&h[1]).ok_or(format!("{ad}:{no}: bilinmeyen tür '{}'", h[1]))?;
                let ornek: Vec<String> = dolu(&h[3]).map(str::to_string).into_iter().collect();
                b.tanim_ekle(k, &h[0], tur, &h[2], &ornek, &[])
            }
            "es_anlam.tsv" | "zit_anlam.tsv" => {
                let tip = if ad == "es_anlam.tsv" { IliskiTipi::EsAnlam } else { IliskiTipi::ZitAnlam };
                let mut hepsi = true;
                for w in h[1].split(';').map(str::trim).filter(|w| !w.is_empty()) {
                    hepsi &= b.iliski_ekle(k, tip, &h[0], w);
                }
                hepsi && !h[1].is_empty()
            }
            "deyimler.tsv" => b.soz_ekle(k, SozTipi::Deyim, &h[0], dolu(&h[1]), dolu(&h[2])),
            "atasozleri.tsv" => b.soz_ekle(k, SozTipi::Atasozu, &h[0], dolu(&h[1]), None),
            "yanlis_dogru.tsv" => b.yanlis_ekle(k, &h[0], &h[1], dolu(&h[2])),
            _ => unreachable!(),
        };
        if !ok {
            return Err(format!("{ad}:{no}: satır kabul edilmedi (boş/geçersiz değer): {}", h.join(" | ")));
        }
        kabul += 1;
    }
    Ok(kabul)
}

/// Yerel TSV kaynağının `veri/yerel/` altındaki klasörü (`""`: klasörün kendisi);
/// başka türden kaynaklar için `None`.
pub fn klasor(k: Kaynak) -> Option<&'static str> {
    match k {
        Kaynak::Katip => Some(""),
        Kaynak::MythesTr | Kaynak::ConceptNet => Some(k.kod()),
        _ => None,
    }
}

/// `dizin` altındaki tüm yerel dosyaları `k` kaynağıyla ekler; hiç dosya yoksa hata verir. (rapor, dosyaların birleşik SHA-256'sı) döndürür.
pub fn yukle(k: Kaynak, dizin: &Path, b: &mut Birlestirici) -> Result<(String, String), String> {
    let mut ozet = Sha256::new();
    let mut parcalar = Vec::new();
    if !DOSYALAR.iter().any(|(ad, _)| dizin.join(ad).exists()) {
        return Err(format!("[{}] {} içinde liste yok", k.kod(), dizin.display()));
    }
    for (ad, _) in DOSYALAR {
        let yol = dizin.join(ad);
        if !yol.exists() {
            parcalar.push(format!("{ad}: yok"));
            continue;
        }
        let icerik = std::fs::read_to_string(&yol).map_err(|e| format!("{}: {e}", yol.display()))?;
        ozet.update(ad.as_bytes());
        ozet.update([0]);
        // Satır sonu farkları (CRLF/LF) özeti değiştirmesin.
        ozet.update(icerik.replace("\r\n", "\n").as_bytes());
        parcalar.push(format!("{ad}: {}", dosya_ekle(k, ad, &icerik, b)?));
    }
    Ok((parcalar.join(", "), onaltilik(&ozet.finalize())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use katip_sozluk::Sozluk;

    #[test]
    fn tsv_bicimi() {
        let t = "# yorum\n\nkelime\tes_anlamli\n# bir yorum daha\nhızlı\tçabuk; seri\nyalnız\n";
        let s = tsv_ayristir("es_anlam.tsv", t, &["kelime", "es_anlamli"]).unwrap();
        assert_eq!(s, vec![(5, vec!["hızlı".to_string(), "çabuk; seri".to_string()]), (6, vec!["yalnız".to_string(), String::new()])]);
        assert!(tsv_ayristir("x", "yanlis\tbaslik\n", &["kelime", "es_anlamli"]).unwrap_err().contains("x:1"));
        assert!(tsv_ayristir("x", "a\tb\n1\t2\t3\n", &["a", "b"]).unwrap_err().contains("x:2"));
        assert!(tsv_ayristir("x", "a\tb\n\t2\n", &["a", "b"]).unwrap_err().contains("boş"));
    }

    #[test]
    fn yerel_kaynak_en_yuksek_oncelik() {
        let d = tempfile::tempdir().unwrap();
        let yerel = d.path().join("yerel");
        std::fs::create_dir(&yerel).unwrap();
        std::fs::write(yerel.join("sozluk.tsv"), "kelime\ttur\ttanim\tornek\nkatip\tisim\tYazı işleriyle uğraşan kimse\tKatip tutanağı yazdı.\n").unwrap();
        std::fs::write(yerel.join("es_anlam.tsv"), "kelime\tes_anlamli\r\nkatip\tyazman; sekreter\r\n").unwrap();
        std::fs::write(yerel.join("zit_anlam.tsv"), "kelime\tzit_anlamli\niyi\tkötü\n").unwrap();
        std::fs::write(yerel.join("deyimler.tsv"), "deyim\tanlam\tornek\ngöz boyamak\tGöstermelik işlerle aldatmak\tBu rapor göz boyamaktan ibaret.\n").unwrap();
        std::fs::write(yerel.join("yanlis_dogru.tsv"), "yanlis\tdogru\taciklama\nherkez\therkes\t\n").unwrap();

        let mut b = Birlestirici::yeni();
        // Düşük öncelikli kaynaklardan aynı kayıtlar
        b.tanim_ekle(Kaynak::Kenet, "katip", Tur::Ad, "Yazı işleriyle uğraşan kimse.", &[], &[]);
        b.tanim_ekle(Kaynak::Kenet, "katip", Tur::Ad, "Sekreter", &[], &[]);
        b.soz_ekle(Kaynak::Vikisozluk, SozTipi::Deyim, "Göz boyamak", Some("gösterişle aldatmak"), None);
        b.yanlis_ekle(Kaynak::StarlangYanlis, "herkez", "herkese", None);
        let (rapor, sha) = yukle(Kaynak::Katip, &yerel, &mut b).unwrap();
        assert!(rapor.contains("sozluk.tsv: 1") && rapor.contains("atasozleri.tsv: yok"), "{rapor}");
        assert_eq!(sha.len(), 64);

        let db = d.path().join("s.db");
        b.yaz(&db).unwrap();
        let sz = Sozluk::ac(&db).unwrap();
        let g = sz.ara("katip").unwrap().unwrap();
        let t = &g.turler[0].tanimlar;
        assert_eq!(t[0].kaynaklar, ["katip", "kenet"]);
        assert_eq!(t[0].ornekler, ["Katip tutanağı yazdı."]);
        assert_eq!(t[1].kaynaklar, ["kenet"]);
        assert_eq!(g.es_anlamlilar.iter().map(|i| i.kelime.as_str()).collect::<Vec<_>>(), ["sekreter", "yazman"]);
        assert_eq!(sz.zit_anlamlilar("kötü").unwrap()[0].kaynaklar, ["katip"]);
        let d0 = &sz.deyim_ara("göz boyamak", None, 3).unwrap()[0];
        assert_eq!(d0.kaynaklar, ["katip", "vikisozluk"]);
        assert_eq!(d0.metin, "göz boyamak");
        assert_eq!(d0.anlamlar[0].kaynaklar, ["katip"]);
        assert_eq!(sz.yanlis_yazim("herkez").unwrap().unwrap().dogru, "herkes");
        assert_eq!(sz.kaynaklar()[0].sayim.tanim, 1);

        // Bilinmeyen tür ve boş değer hata verir, sessizce atlanmaz.
        let mut b = Birlestirici::yeni();
        assert!(dosya_ekle(Kaynak::Katip, "sozluk.tsv", "kelime\ttur\ttanim\tornek\nx\tbilinmez\ty\t\n", &mut b).unwrap_err().contains("bilinmeyen tür"));
        assert!(dosya_ekle(Kaynak::Katip, "es_anlam.tsv", "kelime\tes_anlamli\nx\t\n", &mut b).is_err());
    }

    #[test]
    fn ucuncu_taraf_listesi_kendi_kaynagiyla_ve_dusuk_oncelikle() {
        let d = tempfile::tempdir().unwrap();
        let dizin = d.path().join("yerel").join(klasor(Kaynak::MythesTr).unwrap());
        let mut b = Birlestirici::yeni();
        assert!(yukle(Kaynak::MythesTr, &dizin, &mut b).unwrap_err().contains("liste yok"));
        std::fs::create_dir_all(&dizin).unwrap();
        std::fs::write(dizin.join("es_anlam.tsv"), "kelime\tes_anlamli\nevlenmek\tbaşı bağlanmak\n").unwrap();
        yukle(Kaynak::MythesTr, &dizin, &mut b).unwrap();
        b.iliski_ekle(Kaynak::Kenet, IliskiTipi::EsAnlam, "evlenmek", "yuva kurmak");

        let db = d.path().join("s.db");
        b.yaz(&db).unwrap();
        let es = Sozluk::ac(&db).unwrap().es_anlamlilar("evlenmek").unwrap();
        assert_eq!(es.iter().map(|e| e.kelime.as_str()).collect::<Vec<_>>(), ["yuva kurmak", "başı bağlanmak"]);
        assert_eq!(es[1].kaynaklar, ["mythes-tr"]);
    }
}
