//! Dosyadaki adların dizini: `cargo run --release --example adlar -- <model> <metin dosyası>`
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let v = katip_dilbilgisi::Varlikci::yukle(a[1].as_ref()).unwrap();
    let metin = std::fs::read_to_string(&a[2]).unwrap();
    let t = std::time::Instant::now();
    let bulunan = v.varliklar(&metin).unwrap();
    let sure = t.elapsed();
    let d = katip_dilbilgisi::dizin(&metin, &bulunan);
    eprintln!(
        "{} kelime, {:?}, {} geçiş, {} ad",
        metin.split_whitespace().count(),
        sure,
        bulunan.len(),
        d.len()
    );
    for k in d {
        println!(
            "{:5} {:2} {:.2} {} {}",
            k.tur.ad(),
            k.gecisler.len(),
            k.guven,
            k.ad,
            if k.benzer_yazimlar.is_empty() {
                String::new()
            } else {
                format!("≈ {:?}", k.benzer_yazimlar)
            }
        );
    }
}
