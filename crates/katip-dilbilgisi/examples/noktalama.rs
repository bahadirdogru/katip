//! Dosyadaki noktalama önerileri: `cargo run --release --example noktalama -- <model> <dosyalar...>`
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = katip_dilbilgisi::Noktalayici::yukle(a[1].as_ref()).unwrap();
    let mut toplam = 0;
    let mut say = std::collections::HashMap::new();
    for d in &a[2..] {
        let metin = std::fs::read_to_string(d).unwrap();
        toplam += metin.split_whitespace().count();
        let u: Vec<u16> = metin.encode_utf16().collect();
        for o in n.denetle(&metin).unwrap() {
            *say.entry(o.tur.ad()).or_insert(0) += 1;
            let once =
                String::from_utf16_lossy(&u[o.bas.saturating_sub(40)..o.bas]).replace('\n', " ");
            let sonra =
                String::from_utf16_lossy(&u[o.son..(o.son + 30).min(u.len())]).replace('\n', " ");
            println!(
                "{:10} {:.3} …{once}[{} → {}]{sonra}…",
                o.tur.ad(),
                o.guven,
                o.asil,
                o.oneri
            );
        }
    }
    eprintln!("{toplam} kelime, öneriler: {say:?}");
}
