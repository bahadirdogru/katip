//! `sorgula` ve `ornekler` alt komutları: bitmiş veritabanını kitaplığın okuma
//! API'siyle sorgular (insan için düz metin ya da `--json`).

use crate::varsayilan_veri_dizini;
use katip_sozluk::{Girdi, Iliskili, Soz, SozTipi, Sozluk};
use serde::Serialize;
use std::path::PathBuf;

fn json<T: Serialize>(v: &T) -> Result<(), String> {
    println!("{}", serde_json::to_string_pretty(v).map_err(|e| e.to_string())?);
    Ok(())
}

fn kaynak_eki(k: &[String]) -> String {
    format!("[{}]", k.join(", "))
}

fn sozu_yazdir(s: &Soz) {
    let tip = match s.tip {
        SozTipi::Deyim => "deyim",
        SozTipi::Atasozu => "atasözü",
    };
    println!("  • {}  ({tip}) {}", s.metin, kaynak_eki(&s.kaynaklar));
    for a in &s.anlamlar {
        println!("      – {} {}", a.metin, kaynak_eki(&a.kaynaklar));
        if let Some(o) = &a.ornek {
            println!("        ör. {o}");
        }
    }
}

fn iliskilileri_yazdir(baslik: &str, v: &[Iliskili]) {
    if v.is_empty() {
        println!("{baslik}: —");
        return;
    }
    println!("{baslik} ({}):", v.len());
    for i in v {
        println!("  {} {}", i.kelime, kaynak_eki(&i.kaynaklar));
    }
}

fn girdiyi_yazdir(g: &Girdi) {
    println!(
        "{}  (eşleşme: {:?}, sıklık sırası: {})",
        g.kelime,
        g.eslesme,
        g.siklik_sirasi.map_or("—".to_string(), |s| s.to_string())
    );
    if g.koken.is_some() || g.telaffuz.is_some() {
        println!(
            "köken: {}  söyleyiş: {}  [{}]",
            g.koken.as_deref().unwrap_or("—"),
            g.telaffuz.as_deref().unwrap_or("—"),
            g.koken_kaynagi.as_deref().unwrap_or("")
        );
    }
    if let Some(y) = &g.yazim {
        println!("yazım listesinde: {} {} {}", y.kelime, y.ek.as_deref().unwrap_or(""), kaynak_eki(&y.kaynaklar));
    }
    for t in &g.turler {
        println!("{}:", t.tur_adi);
        for a in &t.tanimlar {
            let etiket = if a.etiketler.is_empty() { String::new() } else { format!("({}) ", a.etiketler.join(", ")) };
            println!("  {}. {etiket}{} {}", a.no, a.metin, kaynak_eki(&a.kaynaklar));
            for o in &a.ornekler {
                println!("       ör. {}{}", o.metin, o.yazar.as_ref().map(|y| format!(" — {y}")).unwrap_or_default());
            }
            if !a.es_anlamlilar.is_empty() {
                println!("       eş: {}", a.es_anlamlilar.join(", "));
            }
        }
    }
    iliskilileri_yazdir("eş anlamlılar", &g.es_anlamlilar);
    iliskilileri_yazdir("zıt anlamlılar", &g.zit_anlamlilar);
    println!("deyimler ({} / toplam {}):", g.deyimler.len(), g.deyim_sayisi);
    g.deyimler.iter().for_each(sozu_yazdir);
    println!("atasözleri ({} / toplam {}):", g.atasozleri.len(), g.atasozu_sayisi);
    g.atasozleri.iter().for_each(sozu_yazdir);
    if !g.birlesikler.is_empty() {
        println!("birleşikler: {}", g.birlesikler.join(", "));
    }
    if !g.benzer_yazilanlar.is_empty() {
        println!("benzer yazılanlar: {}", g.benzer_yazilanlar.join(", "));
    }
}

struct Secenekler {
    db: PathBuf,
    json: bool,
    kalan: Vec<String>,
}

fn secenekler(arg: &[String]) -> Result<Secenekler, String> {
    let mut db: Option<PathBuf> = None;
    let mut veri = varsayilan_veri_dizini();
    let mut json = false;
    let mut kalan = Vec::new();
    let mut it = arg.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--db" => db = Some(PathBuf::from(it.next().ok_or("--db bir değer ister")?)),
            "--veri" => veri = PathBuf::from(it.next().ok_or("--veri bir değer ister")?),
            "--json" => json = true,
            _ => kalan.push(a.clone()),
        }
    }
    Ok(Secenekler { db: db.unwrap_or_else(|| veri.join("sozluk.db")), json, kalan })
}

fn ac(s: &Secenekler) -> Result<Sozluk, String> {
    Sozluk::ac(&s.db).map_err(|e| format!("{}: {e}", s.db.display()))
}

fn komut(sz: &Sozluk, k: &[String], js: bool) -> Result<(), String> {
    let h = |e: katip_sozluk::Hata| e.to_string();
    let arg = |i: usize| k.get(i).map(String::as_str).ok_or(format!("'{}' komutu bir değer ister", k[0]));
    let sayi = |i: usize, varsayilan: usize| k.get(i).and_then(|s| s.parse().ok()).unwrap_or(varsayilan);
    match k[0].as_str() {
        "ara" => match sz.ara(arg(1)?).map_err(h)? {
            Some(g) if js => json(&g)?,
            Some(g) => girdiyi_yazdir(&g),
            None => println!("bulunamadı"),
        },
        "onerile" => {
            let v = sz.onerile(arg(1)?, sayi(2, 10)).map_err(h)?;
            if js {
                json(&v)?
            } else {
                println!("{}", v.join(", "))
            }
        }
        "es" | "zit" => {
            let v = if k[0] == "es" { sz.es_anlamlilar(arg(1)?) } else { sz.zit_anlamlilar(arg(1)?) }.map_err(h)?;
            if js {
                json(&v)?
            } else {
                iliskilileri_yazdir(if k[0] == "es" { "eş anlamlılar" } else { "zıt anlamlılar" }, &v)
            }
        }
        "deyim" => {
            let tip = match k.get(3) {
                Some(t) => Some(SozTipi::coz(t).ok_or(format!("bilinmeyen tip '{t}' (deyim|atasozu)"))?),
                None => None,
            };
            let v = sz.deyim_ara(arg(1)?, tip, sayi(2, 10)).map_err(h)?;
            if js {
                json(&v)?
            } else if v.is_empty() {
                println!("bulunamadı")
            } else {
                v.iter().for_each(sozu_yazdir)
            }
        }
        "rastgele" => match sz.rastgele_atasozu().map_err(h)? {
            Some(s) if js => json(&s)?,
            Some(s) => sozu_yazdir(&s),
            None => println!("atasözü yok"),
        },
        "ozelad" => json(&sz.ozel_ad(arg(1)?).map_err(h)?)?,
        "yazim" => {
            println!("yazim_var_mi: {}", sz.yazim_var_mi(arg(1)?).map_err(h)?);
            json(&sz.yazim(arg(1)?).map_err(h)?)?
        }
        "bulmaca" => json(&sz.bulmaca_ara(arg(1)?, sayi(2, 10)).map_err(h)?)?,
        "siklik" => json(&sz.siklik(arg(1)?).map_err(h)?)?,
        "etkisiz" => println!("{}", sz.etkisiz_mi(arg(1)?).map_err(h)?),
        "yanlis" => json(&sz.yanlis_yazim(arg(1)?).map_err(h)?)?,
        "kok" => println!("{}", sz.kokler(arg(1)?).map_err(h)?.join(", ")),
        "istatistik" => json(&sz.istatistik().map_err(h)?)?,
        "kaynaklar" => {
            if js {
                json(&sz.kaynaklar())?
            } else {
                for x in sz.kaynaklar() {
                    println!("{} — {} [{}], {}{}", x.kod, x.ad, x.lisans, x.tarih.as_deref().unwrap_or("yerel"), if x.dahil { "" } else { " (HARİÇ)" });
                    println!("    {}", x.atif);
                    println!("    {}", serde_json::to_string(&x.sayim).map_err(|e| e.to_string())?);
                }
            }
        }
        diger => return Err(format!("bilinmeyen sorgu komutu '{diger}'")),
    }
    Ok(())
}

pub fn calistir(arg: &[String]) -> Result<(), String> {
    let s = secenekler(arg)?;
    if s.kalan.is_empty() {
        return Err("sorgu komutu eksik (ör. sorgula ara göz)".into());
    }
    komut(&ac(&s)?, &s.kalan, s.json)
}

/// Standart doğrulama sorguları.
pub fn ornekler(arg: &[String]) -> Result<(), String> {
    let s = secenekler(arg)?;
    let sz = ac(&s)?;
    let sorgular: &[&[&str]] = &[
        &["ara", "emek"],
        &["ara", "güzel"],
        &["ara", "göz"],
        &["ara", "abartı"],
        &["ara", "acube"],
        &["deyim", "aba altından"],
        &["ozelad", "Abay"],
        &["ozelad", "Kumbağ"],
        &["yazim", "abacılık"],
        &["bulmaca", "aksak"],
        &["es", "hızlı"],
        &["zit", "iyi"],
        &["deyim", "damlaya"],
        &["deyim", "goz"],
        &["onerile", "kita", "10"],
        &["rastgele"],
        &["siklik", "kitap"],
        &["etkisiz", "ve"],
        &["yanlis", "herkez"],
        &["kok", "gözler"],
        &["istatistik"],
    ];
    for q in sorgular {
        println!("\n══ {} ══", q.join(" "));
        let k: Vec<String> = q.iter().map(|x| x.to_string()).collect();
        komut(&sz, &k, s.json)?;
    }
    Ok(())
}
