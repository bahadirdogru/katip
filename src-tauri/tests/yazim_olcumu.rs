//! Yazım kararının ölçümü: `testler/olcum/veri/yazim.json` içindeki yanlış ve doğru kelimeler
//! uygulamanın kullandığı karardan (`dil::yazim::karar`, sözlük veritabanıyla) geçirilir.
//!
//! Sayılar `src-tauri/target/e2e/olcum/yazim.json`, tutmayan örnekler
//! `ayrinti/yazim.txt` dosyasına yazılır. Arka ucun her yanlış için önerisi ve sözlük
//! tablosundaki doğrusu `ayrinti/yazim-oneri.tsv` dosyasına yazılır; `tools/olcum.mjs` bunları
//! arayüzdeki sözlüğün (hunspell) önerileriyle birleştirip öneri ölçüsünü hesaplar.
//! Burada eşik yoktur: sayıları hedeflerle karşılaştırmak `tools/olcum.mjs` işidir.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use katip_lib::dil::yazim;
use katip_sozluk::Sozluk;
use serde::Deserialize;

#[derive(Deserialize)]
struct Kume {
    yanlis: Vec<Yanlis>,
    dogru: Vec<Dogru>,
}

#[derive(Deserialize)]
struct Yanlis {
    yanlis: String,
    dogru: String,
    tur: String,
}

#[derive(Deserialize)]
struct Dogru {
    kelime: String,
    tur: String,
}

fn depo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("depo kökü")
        .to_owned()
}

fn harf(c: char) -> bool {
    c.is_ascii_alphabetic() || "çÇğĞıİöÖşŞüÜâÂîÎûÛ".contains(c)
}

fn kesme(c: char) -> bool {
    matches!(c, '\'' | '’' | 'ʼ' | '‘')
}

/// Arayüzdeki bölme (`spellChecker.ts`, `tokenize`): harf dizileri; kesme işaretinden sonra
/// gelen ek ve tek harfli parça denetlenmez.
fn denetlenenler(metin: &str) -> Vec<String> {
    let h: Vec<char> = metin.chars().collect();
    let mut cikti = Vec::new();
    let mut i = 0;
    while i < h.len() {
        if !harf(h[i]) {
            i += 1;
            continue;
        }
        let bas = i;
        while i < h.len() && harf(h[i]) {
            i += 1;
        }
        let ek = bas >= 2 && kesme(h[bas - 1]) && harf(h[bas - 2]);
        if !ek && i - bas >= 2 {
            cikti.push(h[bas..i].iter().collect());
        }
    }
    cikti
}

/// Kümeyi karardan geçirir: (yanlış sayısı, işaretlenen, doğru sayısı, kabul edilen).
/// Tutmayan örnekler `ayrinti`ya, işaretlenen yanlışların önerileri `oneriler`e yazılır.
fn olc(
    kume: &Kume,
    sozluk: &Sozluk,
    ayrinti: &mut String,
    oneriler: &mut String,
) -> (usize, usize, usize, usize) {
    let dogru_mu = |metin: &str| {
        denetlenenler(metin)
            .iter()
            .all(|k| yazim::karar(k, Some(sozluk)))
    };
    let mut isaretlenen = 0;
    for o in &kume.yanlis {
        if dogru_mu(&o.yanlis) {
            let _ = writeln!(
                ayrinti,
                "KAÇAK (yanlış kelime kabul edildi) [{}] {} → {}",
                o.tur, o.yanlis, o.dogru
            );
            continue;
        }
        isaretlenen += 1;
        let tablo = sozluk
            .yanlis_yazim(&o.yanlis)
            .unwrap()
            .map(|d| d.dogru)
            .unwrap_or_default();
        let _ = writeln!(
            oneriler,
            "{}\t{}\t{}\t{}\t{}",
            o.tur,
            o.yanlis,
            o.dogru,
            yazim::oneri(&o.yanlis).unwrap_or_default(),
            tablo
        );
    }
    let mut kabul = 0;
    for o in &kume.dogru {
        if dogru_mu(&o.kelime) {
            kabul += 1;
        } else {
            let _ = writeln!(
                ayrinti,
                "YANLIŞ ALARM (doğru kelime işaretlendi) [{}] {}",
                o.tur, o.kelime
            );
        }
    }
    (kume.yanlis.len(), isaretlenen, kume.dogru.len(), kabul)
}

fn kume(ad: &str) -> Kume {
    let yol = depo().join("testler/olcum/veri").join(ad);
    let metin = std::fs::read_to_string(&yol)
        .unwrap_or_else(|e| panic!("{} okunamadı: {e}", yol.display()));
    serde_json::from_str(&metin).unwrap_or_else(|e| panic!("{} çözülemedi: {e}", yol.display()))
}

/// İki küme ölçülür: `yazim.json` (kararın kuralları yazılırken bakılan küme) ve
/// `yazim-sinama.json` (kurallara bakılmadan yazılmış, kural yazarken bakılmayan küme).
#[test]
fn yazim_karari() {
    let sozluk = Sozluk::ac(katip_lib::sozluk::depo_yolu()).expect("veri/sozluk.db açılmalı");
    let dizin = depo().join("src-tauri/target/e2e/olcum");
    std::fs::create_dir_all(dizin.join("ayrinti")).unwrap();

    let (mut ayrinti, mut oneriler) = (String::new(), String::new());
    let (yanlis, isaretlenen, dogru, kabul) =
        olc(&kume("yazim.json"), &sozluk, &mut ayrinti, &mut oneriler);
    std::fs::write(dizin.join("ayrinti/yazim.txt"), ayrinti).unwrap();
    std::fs::write(dizin.join("ayrinti/yazim-oneri.tsv"), oneriler).unwrap();

    let (mut ayrinti, mut oneriler) = (String::new(), String::new());
    let (s_yanlis, s_isaretlenen, s_dogru, s_kabul) = olc(
        &kume("yazim-sinama.json"),
        &sozluk,
        &mut ayrinti,
        &mut oneriler,
    );
    std::fs::write(dizin.join("ayrinti/yazim-sinama.txt"), ayrinti).unwrap();
    std::fs::write(dizin.join("ayrinti/yazim-sinama-oneri.tsv"), oneriler).unwrap();

    let sayilar = serde_json::json!({
        "yazim.yanlis": yanlis,
        "yazim.yanlis_isaretlenen": isaretlenen,
        "yazim.dogru": dogru,
        "yazim.dogru_kabul": kabul,
        "yazim.sinama.yanlis": s_yanlis,
        "yazim.sinama.yanlis_isaretlenen": s_isaretlenen,
        "yazim.sinama.dogru": s_dogru,
        "yazim.sinama.dogru_kabul": s_kabul,
    });
    std::fs::write(
        dizin.join("yazim.json"),
        serde_json::to_string_pretty(&sayilar).unwrap() + "\n",
    )
    .unwrap();
    println!("{sayilar}");
}
