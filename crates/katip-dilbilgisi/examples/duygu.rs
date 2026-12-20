//! Paragraf tonları: `cargo run --release --example duygu -- <model> <dosya>`
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = katip_dilbilgisi::Duygucu::yukle(a[1].as_ref()).unwrap();
    let t = std::time::Instant::now();
    let mut n = 0;
    for p in std::fs::read_to_string(&a[2])
        .unwrap()
        .lines()
        .filter(|l| l.split_whitespace().count() >= 4)
    {
        n += p.split_whitespace().count();
        if let Some(t) = d.ton(p).unwrap() {
            let kisa: String = p.chars().take(110).collect();
            println!("{t:+.2}  {kisa}");
        }
    }
    eprintln!("{n} kelime, {:?}", t.elapsed());
}
