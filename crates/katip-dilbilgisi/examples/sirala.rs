//! Eş anlamlıları cümleye göre sıralar. Girdi satırı: `cümle {hedef} …<TAB>aday1|aday2|…`;
//! çıktı satırı: `milisaniye<TAB>sıralı adaylar (| ile)`.
//! `cargo run --release --example sirala -- <BERTurk safetensors> < girdi.tsv`
use std::io::BufRead;

fn main() {
    let ar: Vec<String> = std::env::args().collect();
    let s = katip_dilbilgisi::Siralayici::yukle(ar[1].as_ref()).unwrap();
    for satir in std::io::stdin().lock().lines().map_while(Result::ok) {
        let Some((cumle, adaylar)) = satir.split_once('\t') else {
            continue;
        };
        let (once, kalan) = cumle.split_once('{').unwrap();
        let (_, sonra) = kalan.split_once('}').unwrap();
        let adaylar: Vec<String> = adaylar.split('|').map(String::from).collect();
        let t = std::time::Instant::now();
        let p = s.puanla(once, sonra, &adaylar).unwrap();
        let mut v: Vec<(&String, f32)> = adaylar
            .iter()
            .zip(p)
            .map(|(a, p)| (a, p.unwrap_or(f32::NEG_INFINITY)))
            .collect();
        v.sort_by(|x, y| y.1.total_cmp(&x.1));
        let j: Vec<&str> = v.iter().map(|x| x.0.as_str()).collect();
        println!("{}\t{}", t.elapsed().as_millis(), j.join("|"));
    }
}
