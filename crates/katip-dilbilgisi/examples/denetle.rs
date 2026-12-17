//! stdin'deki her satırı denetler, düzeltilmiş satırı ve bulguları yazar:
//! `cargo run --release --example denetle -- <model dosyası> [ayri-de] < metin.txt`
use std::io::BufRead;

fn main() {
    let ar: Vec<String> = std::env::args().collect();
    let motor = akana_core::TurkishMorphology::new();
    let d = katip_dilbilgisi::Denetleyici::yukle(ar[1].as_ref()).unwrap();
    let ayri_de = ar.get(2).is_some();
    let (t, mut n) = (std::time::Instant::now(), 0);
    for s in std::io::stdin().lock().lines().map_while(Result::ok) {
        let b = d.denetle(&s, ayri_de, &motor).unwrap();
        let u: Vec<u16> = s.encode_utf16().collect();
        let (mut yeni, mut yer) = (String::new(), 0);
        for x in &b {
            yeni += &String::from_utf16(&u[yer..x.bas]).unwrap();
            yeni += &x.oneri;
            yer = x.son;
        }
        yeni += &String::from_utf16(&u[yer..]).unwrap();
        let liste: Vec<String> = b
            .iter()
            .map(|x| format!("{}→{}/{}/{:.3}", x.asil, x.oneri, x.kural, x.guven))
            .collect();
        println!("{yeni}\t{}", liste.join(" | "));
        n += 1;
    }
    eprintln!("{n} satır, satır başına {:?}", t.elapsed() / n.max(1));
}
