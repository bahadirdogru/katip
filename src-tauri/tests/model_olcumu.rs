//! Model ölçümü: indirilen (LLM olmayan) modeller, `testler/olcum/veri/` altındaki etiketli
//! örneklerden uygulamanın kullandığı sarmalayıcılarla geçirilir ve sonuç sayılır.
//!
//! Modeller depoda değildir; bu yüzden ölçüm yalnızca `KATIP_OLCUM_VERI` ile bir veri dizini
//! (dilbilgisi/, noktalama/, varlik/, duygu/, baglam/, anlam/, llama-server/ klasörleri)
//! verilince çalışır. Değişken yoksa testler bir şey ölçmeden döner; bunun "geçti" sayılmaması
//! için sürüm kapısı ölçümün kaydına bakar (`testler/olcum/model-karnesi.json`, bkz.
//! `tools/olcum.mjs`).
//!
//! Kendi veri dizininizi değil, bir kopyasını verin: anlam modeli klasörüne önbellek yazar.
//!
//! Çalıştırma (kökte): `npm run olcum:model -- C:\modellerin\kopyasi`
//!
//! Her test `src-tauri/target/e2e/olcum/model-<ad>.json` (sayılar) ve
//! `src-tauri/target/e2e/olcum/ayrinti/<ad>.txt` (tutmayan örnekler) dosyalarını yazar.
//! Burada eşik yoktur: sayıları hedeflerle karşılaştırmak `tools/olcum.mjs` işidir.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use katip_lib::anlam::Anlam;
use katip_lib::cozumleme::{Adlar, Duygu, Noktalama};
use katip_lib::dilbilgisi::{BaglamSiralama, DilBilgisi, DilBilgisiBulgusu};
use serde::Deserialize;

const VERI_DEGISKENI: &str = "KATIP_OLCUM_VERI";

fn depo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("depo kökü")
        .to_owned()
}

/// Modellerin durduğu veri dizini; değişken yoksa `None` (ölçüm yapılmaz).
fn veri() -> Option<PathBuf> {
    let d = std::env::var_os(VERI_DEGISKENI).filter(|d| !d.is_empty())?;
    let yol = PathBuf::from(d);
    assert!(
        yol.is_dir(),
        "{VERI_DEGISKENI}: {} bir klasör değil",
        yol.display()
    );
    Some(yol)
}

fn kume<T: for<'a> Deserialize<'a>>(ad: &str) -> T {
    let yol = depo().join("testler").join("olcum").join("veri").join(ad);
    let metin = std::fs::read_to_string(&yol)
        .unwrap_or_else(|e| panic!("{} okunamadı: {e}", yol.display()));
    serde_json::from_str(&metin).unwrap_or_else(|e| panic!("{} çözülemedi: {e}", yol.display()))
}

fn yaz(ad: &str, sayilar: &[(String, f64)], ayrinti: &str) {
    let dizin = depo()
        .join("src-tauri")
        .join("target")
        .join("e2e")
        .join("olcum");
    std::fs::create_dir_all(dizin.join("ayrinti")).unwrap();
    let nesne: serde_json::Map<String, serde_json::Value> = sayilar
        .iter()
        .map(|(k, v)| (k.clone(), serde_json::json!(v)))
        .collect();
    std::fs::write(
        dizin.join(format!("model-{ad}.json")),
        serde_json::to_string_pretty(&nesne).unwrap() + "\n",
    )
    .unwrap();
    std::fs::write(dizin.join("ayrinti").join(format!("{ad}.txt")), ayrinti).unwrap();
    for (k, v) in sayilar {
        println!("{k} = {v}");
    }
}

fn s(ad: &str, deger: impl Into<f64>) -> (String, f64) {
    (ad.to_owned(), deger.into())
}

fn sayi(n: usize) -> f64 {
    n as f64
}

fn ms(bas: Instant) -> f64 {
    (bas.elapsed().as_secs_f64() * 1000.0).round()
}

/// Önerilerin hepsini uygular (konumlar UTF-16 dizinidir).
fn uygula(metin: &str, bulgular: &[DilBilgisiBulgusu]) -> String {
    let mut birimler: Vec<u16> = metin.encode_utf16().collect();
    let mut sirali: Vec<&DilBilgisiBulgusu> = bulgular.iter().collect();
    sirali.sort_by_key(|b| std::cmp::Reverse(b.bas));
    let mut sinir = usize::MAX;
    for b in sirali {
        if b.son > sinir || b.son > birimler.len() || b.bas > b.son {
            continue;
        }
        birimler.splice(b.bas..b.son, b.oneri.encode_utf16());
        sinir = b.bas;
    }
    String::from_utf16_lossy(&birimler)
}

// ---------------------------------------------------------------------------------------------
// Dil bilgisi denetimi
// ---------------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct HataliOrnek {
    girdi: String,
    beklenen: String,
    tur: String,
}

#[derive(Deserialize)]
struct DilBilgisiKumesi {
    hatali: Vec<HataliOrnek>,
    dogru: Vec<String>,
}

/// Yalnızca "ayrı yazılmış bulunma ekini de öner" seçeneği açıkken yakalanan hata türü.
const AYRI_DE_TURU: &str = "de-da-ek-ayri";

#[test]
fn dilbilgisi() {
    let Some(veri) = veri() else { return };
    let k: DilBilgisiKumesi = kume("dilbilgisi.json");
    let model = DilBilgisi::new(veri.join("dilbilgisi"));
    // Ayrı yazılmış bulunma eki ("bodrumun da" → "bodrumunda") uygulamada isteğe bağlı bir
    // seçenektir ve varsayılan olarak kapalıdır. Bu türün örnekleri seçenek açıkken ayrıca
    // ölçülür; asıl ölçüme girmez (kapalıyken hiçbiri düzelemez).
    let (ayri_de, hatali_kume): (Vec<HataliOrnek>, Vec<HataliOrnek>) =
        k.hatali.into_iter().partition(|o| o.tur == AYRI_DE_TURU);
    let k = DilBilgisiKumesi {
        hatali: hatali_kume,
        dogru: k.dogru,
    };
    let girdiler: Vec<String> = k.hatali.iter().map(|o| o.girdi.clone()).collect();
    let ayri_girdiler: Vec<String> = ayri_de.iter().map(|o| o.girdi.clone()).collect();
    let bas = Instant::now();
    let hatali = model.denetle(&girdiler, false).expect("dil bilgisi modeli");
    let dogru = model.denetle(&k.dogru, false).expect("dil bilgisi modeli");
    let ayri = model
        .denetle(&ayri_girdiler, true)
        .expect("dil bilgisi modeli");
    // Seçenek açıkken doğru cümlelerde çıkan uyarı: bağlaç "de"yi eke çevirme yanlışı.
    let dogru_acik = model.denetle(&k.dogru, true).expect("dil bilgisi modeli");
    let sure = ms(bas);
    let ayri_duzelen = ayri_de
        .iter()
        .zip(&ayri)
        .filter(|(o, b)| uygula(&o.girdi, b) == o.beklenen)
        .count();
    let alarm_acik = dogru_acik.iter().filter(|b| !b.is_empty()).count();

    let mut ayrinti = String::new();
    let (mut duzelen, mut dokunulmayan, mut yanlis_duzeltme) = (0, 0, 0);
    let mut turler: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for (o, b) in k.hatali.iter().zip(&hatali) {
        let cikti = uygula(&o.girdi, b);
        let t = turler.entry(o.tur.as_str()).or_default();
        t.1 += 1;
        if cikti == o.beklenen {
            duzelen += 1;
            t.0 += 1;
        } else if b.is_empty() {
            dokunulmayan += 1;
            let _ = writeln!(ayrinti, "KAÇAK [{}] {}", o.tur, o.girdi);
        } else {
            yanlis_duzeltme += 1;
            let _ = writeln!(
                ayrinti,
                "YANLIŞ DÜZELTME [{}] {}\n    çıkan   : {cikti}\n    beklenen: {}",
                o.tur, o.girdi, o.beklenen
            );
        }
    }
    let mut alarm = 0;
    for (m, b) in k.dogru.iter().zip(&dogru) {
        if !b.is_empty() {
            alarm += 1;
            let _ = writeln!(ayrinti, "YANLIŞ ALARM {m}\n    çıkan   : {}", uygula(m, b));
        }
    }
    let _ = writeln!(ayrinti, "\nTürlere göre (düzelen/toplam):");
    for (tur, (d, n)) in &turler {
        let _ = writeln!(ayrinti, "  {tur}: {d}/{n}");
    }
    yaz(
        "dilbilgisi",
        &[
            s("model.dilbilgisi.hatali", sayi(k.hatali.len())),
            s("model.dilbilgisi.duzelen", sayi(duzelen)),
            s("model.dilbilgisi.dokunulmayan", sayi(dokunulmayan)),
            s("model.dilbilgisi.yanlis_duzeltme", sayi(yanlis_duzeltme)),
            s("model.dilbilgisi.dogru", sayi(k.dogru.len())),
            s("model.dilbilgisi.yanlis_alarm", sayi(alarm)),
            s("model.dilbilgisi.ayri_de", sayi(ayri_de.len())),
            s("model.dilbilgisi.ayri_de_duzelen", sayi(ayri_duzelen)),
            s("model.dilbilgisi.ayri_de_yanlis_alarm", sayi(alarm_acik)),
            s("sure.model.dilbilgisi_ms", sure),
        ],
        &ayrinti,
    );
}

// ---------------------------------------------------------------------------------------------
// Noktalama önerisi (model): doğru noktalanmış metinden virgüller silinir, geri bulunan sayılır
// ---------------------------------------------------------------------------------------------

/// Örnek kitabın paragrafları (kamu malı, noktalaması yerinde bir edebî metin).
fn kitap_paragraflari() -> Vec<String> {
    let md = std::fs::read_to_string(depo().join("ornekler").join("pembe-incili-kaftan.md"))
        .expect("örnek kitap")
        .replace("\r\n", "\n");
    md.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.trim_matches('*').to_owned())
        .collect()
}

/// Virgülleri siler; silinen her virgülün (yeni metindeki) UTF-16 konumunu döner.
/// Rakam arasındaki virgüle dokunulmaz.
fn virgulsuz(metin: &str) -> (String, Vec<usize>) {
    let harfler: Vec<char> = metin.chars().collect();
    let mut yeni = String::new();
    let mut konumlar = Vec::new();
    let mut yer = 0usize;
    for (i, c) in harfler.iter().enumerate() {
        let rakam_arasi = i > 0
            && harfler[i - 1].is_ascii_digit()
            && harfler.get(i + 1).is_some_and(char::is_ascii_digit);
        if *c == ',' && !rakam_arasi {
            konumlar.push(yer);
            continue;
        }
        yeni.push(*c);
        yer += c.len_utf16();
    }
    (yeni, konumlar)
}

#[test]
fn noktalama() {
    let Some(veri) = veri() else { return };
    let model = Noktalama::new(veri.join("noktalama"));
    let paragraflar = kitap_paragraflari();
    let kelime: usize = paragraflar
        .iter()
        .map(|p| p.split_whitespace().count())
        .sum();

    let bas = Instant::now();
    // 1) Metnin kendisi: noktalaması yerinde olduğu için her öneri fazladandır.
    let asil = model.denetle(&paragraflar).expect("noktalama modeli");
    // 2) Virgülleri silinmiş metin: silinen virgüllerden kaçı geri öneriliyor?
    let (silinmis, konumlar): (Vec<String>, Vec<Vec<usize>>) =
        paragraflar.iter().map(|p| virgulsuz(p)).unzip();
    let bulgular = model.denetle(&silinmis).expect("noktalama modeli");
    let sure = ms(bas);

    let mut ayrinti = String::new();
    let fazla_asil: usize = asil.iter().map(Vec::len).sum();
    for (p, b) in paragraflar.iter().zip(&asil) {
        for o in b {
            let _ = writeln!(
                ayrinti,
                "FAZLADAN (asıl metin) «{}» → «{}»  {}\n    {p}",
                o.asil, o.oneri, o.aciklama
            );
        }
    }
    let (mut silinen, mut geri, mut virgul_onerisi) = (0, 0, 0);
    for (b, k) in bulgular.iter().zip(&konumlar) {
        silinen += k.len();
        for o in b.iter().filter(|o| o.oneri.ends_with(',')) {
            virgul_onerisi += 1;
            geri += usize::from(k.contains(&o.son));
        }
    }
    yaz(
        "noktalama",
        &[
            s("model.noktalama.kelime", sayi(kelime)),
            s("model.noktalama.asil_metinde_oneri", sayi(fazla_asil)),
            s("model.noktalama.silinen_virgul", sayi(silinen)),
            s("model.noktalama.geri_bulunan_virgul", sayi(geri)),
            s("model.noktalama.virgul_onerisi", sayi(virgul_onerisi)),
            s("sure.model.noktalama_ms", sure),
        ],
        &ayrinti,
    );
}

// ---------------------------------------------------------------------------------------------
// Kişiler ve yerler, duygu akışı
// ---------------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct VarlikOrnegi {
    metin: String,
    kisiler: Vec<String>,
    yerler: Vec<String>,
}

#[derive(Deserialize)]
struct DuyguOrnegi {
    cumle: String,
    ton: String,
}

#[derive(Deserialize)]
struct VarlikDuyguKumesi {
    varlik: Vec<VarlikOrnegi>,
    duygu: Vec<DuyguOrnegi>,
}

fn kucuk(s: &str) -> String {
    // Türkçe küçük harf: I → ı, İ → i.
    s.trim().replace('I', "ı").replace('İ', "i").to_lowercase()
}

/// Adın parçası sayılan unvan ve lakaplar (küçük harfle; küme açıklamasındaki liste).
const UNVANLAR: [&str; 11] = [
    "efendi", "hanım", "bey", "ağa", "usta", "çavuş", "kaptan", "kör", "topal", "deli", "hacı",
];

/// Sayım: beklenen ad, tam bulunan, parçası bulunan (ör. "Hasan Efendi" yerine "Hasan"),
/// fazladan çıkan.
#[derive(Default, Clone, Copy)]
struct AdSayimi {
    beklenen: usize,
    tam: usize,
    parca: usize,
    fazla: usize,
}

impl AdSayimi {
    fn ekle(&mut self, o: AdSayimi) {
        self.beklenen += o.beklenen;
        self.tam += o.tam;
        self.parca += o.parca;
        self.fazla += o.fazla;
    }
}

/// Beklenen adları bulunanlarla eşler; tutmayanları dökümüne yazar. Dizin unvanı atıp adı
/// tutabildiği için ("Hasan Efendi" → "Hasan") bulunan ad beklenenin kelimelerinden oluşuyorsa
/// "parça" sayılır; hiçbir beklenenle ilgisi olmayan ad fazladandır.
fn kume_karsilastir(
    tur: &str,
    beklenen: &[String],
    bulunan: &[String],
    metin: &str,
    ayrinti: &mut String,
) -> AdSayimi {
    let b: Vec<String> = beklenen.iter().map(|x| kucuk(x)).collect();
    let c: Vec<String> = bulunan.iter().map(|x| kucuk(x)).collect();
    // Bulunan ad beklenenin kelimelerinden oluşmalı ve en az biri unvan ya da lakap olmamalı:
    // tek başına "Usta" ya da "Topal", "Yusuf Usta"nın ya da "Topal Hüsnü"nün bulunduğunu göstermez.
    let parcasi = |kisa: &str, uzun: &str| {
        let kelimeler: Vec<&str> = uzun.split_whitespace().collect();
        kisa.split_whitespace().all(|k| kelimeler.contains(&k))
            && kisa.split_whitespace().any(|k| !UNVANLAR.contains(&k))
    };
    let tam = b.iter().filter(|x| c.contains(x)).count();
    let parca = b
        .iter()
        .filter(|x| !c.contains(x) && c.iter().any(|y| parcasi(y, x)))
        .count();
    let fazla = c
        .iter()
        .filter(|y| !b.iter().any(|x| parcasi(y, x)))
        .count();
    if tam != b.len() || fazla > 0 {
        let _ = writeln!(
            ayrinti,
            "{tur}: beklenen {beklenen:?}, bulunan {bulunan:?}\n    {metin}"
        );
    }
    AdSayimi {
        beklenen: b.len(),
        tam,
        parca,
        fazla,
    }
}

#[test]
fn varlik() {
    let Some(veri) = veri() else { return };
    let k: VarlikDuyguKumesi = kume("varlik-duygu.json");
    let model = Adlar::new(veri.join("varlik"));
    let mut ayrinti = String::new();
    let mut kisi = AdSayimi::default();
    let mut yer = AdSayimi::default();
    // Kümede kurum adı yoktur; "kurum" diye çıkan her şey yanlış bulgudur.
    let mut kurum = 0;
    let bas = Instant::now();
    for o in &k.varlik {
        let dizin = model
            .dizin(std::slice::from_ref(&o.metin))
            .expect("varlık modeli");
        let sec = |tur: &str| -> Vec<String> {
            dizin
                .adlar
                .iter()
                .filter(|a| a.tur == tur)
                .map(|a| a.ad.clone())
                .collect()
        };
        let a = kume_karsilastir("kişi", &o.kisiler, &sec("kisi"), &o.metin, &mut ayrinti);
        let b = kume_karsilastir("yer", &o.yerler, &sec("yer"), &o.metin, &mut ayrinti);
        let kurumlar = sec("kurum");
        if !kurumlar.is_empty() {
            kurum += kurumlar.len();
            let _ = writeln!(ayrinti, "kurum sanılan: {kurumlar:?}\n    {}", o.metin);
        }
        kisi.ekle(a);
        yer.ekle(b);
    }
    let sure = ms(bas);
    yaz(
        "varlik",
        &[
            s("model.varlik.kisi", sayi(kisi.beklenen)),
            s("model.varlik.kisi_bulunan", sayi(kisi.tam + kisi.parca)),
            s("model.varlik.kisi_tam", sayi(kisi.tam)),
            s("model.varlik.kisi_fazladan", sayi(kisi.fazla)),
            s("model.varlik.yer", sayi(yer.beklenen)),
            s("model.varlik.yer_bulunan", sayi(yer.tam + yer.parca)),
            s("model.varlik.yer_tam", sayi(yer.tam)),
            s("model.varlik.yer_fazladan", sayi(yer.fazla)),
            s("model.varlik.kurum_fazladan", sayi(kurum)),
            s("sure.model.varlik_ms", sure),
        ],
        &ayrinti,
    );
}

/// Bu değerin altındaki ton (mutlak) nötr sayılır. Arayüz tonu sürekli bir çizgi olarak
/// gösterir, eşik kullanmaz; bu sayı yalnızca ölçüm içindir.
const NOTR_ESIGI: f32 = 0.25;

#[test]
fn duygu() {
    let Some(veri) = veri() else { return };
    let k: VarlikDuyguKumesi = kume("varlik-duygu.json");
    let model = Duygu::new(veri.join("duygu"));
    let cumleler: Vec<String> = k.duygu.iter().map(|o| o.cumle.clone()).collect();
    let bas = Instant::now();
    let tonlar = model.tara(&cumleler).expect("duygu modeli");
    let sure = ms(bas);
    let mut ayrinti = String::new();
    let (mut kutuplu, mut yon_dogru, mut notr, mut notr_dogru) = (0, 0, 0, 0);
    for (o, t) in k.duygu.iter().zip(&tonlar) {
        let t = t.unwrap_or(0.0);
        let tamam = match o.ton.as_str() {
            "olumlu" | "olumsuz" => {
                kutuplu += 1;
                let d = if o.ton == "olumlu" { t > 0.0 } else { t < 0.0 };
                yon_dogru += usize::from(d);
                d
            }
            "notr" => {
                notr += 1;
                let d = t.abs() < NOTR_ESIGI;
                notr_dogru += usize::from(d);
                d
            }
            baska => panic!("bilinmeyen ton etiketi: {baska}"),
        };
        if !tamam {
            let _ = writeln!(ayrinti, "[{} beklenirken {t:+.2}] {}", o.ton, o.cumle);
        }
    }
    yaz(
        "duygu",
        &[
            s("model.duygu.kutuplu", sayi(kutuplu)),
            s("model.duygu.yon_dogru", sayi(yon_dogru)),
            s("model.duygu.notr", sayi(notr)),
            s("model.duygu.notr_dogru", sayi(notr_dogru)),
            s("sure.model.duygu_ms", sure),
        ],
        &ayrinti,
    );
}

// ---------------------------------------------------------------------------------------------
// Cümleye göre sıralama (BERTurk) ve anlamsal arama (Bilge)
// ---------------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct BaglamOrnegi {
    once: String,
    sonra: String,
    adaylar: Vec<String>,
    beklenen: String,
}

#[derive(Deserialize)]
struct AnlamSorgusu {
    sorgu: String,
    beklenen: usize,
}

#[derive(Deserialize)]
struct AnlamKumesi {
    paragraflar: Vec<String>,
    sorgular: Vec<AnlamSorgusu>,
}

#[derive(Deserialize)]
struct BaglamAnlamKumesi {
    baglam: Vec<BaglamOrnegi>,
    anlam: AnlamKumesi,
}

#[test]
fn baglam() {
    let Some(veri) = veri() else { return };
    let k: BaglamAnlamKumesi = kume("baglam-anlam.json");
    let model = BaglamSiralama::new(veri.join("baglam"));
    let mut ayrinti = String::new();
    let (mut ilk, mut ilk_sozluk_sirasi) = (0, 0);
    let bas = Instant::now();
    for o in &k.baglam {
        assert!(
            o.adaylar.contains(&o.beklenen),
            "beklenen aday listede yok: {}",
            o.beklenen
        );
        ilk_sozluk_sirasi += usize::from(o.adaylar[0] == o.beklenen);
        let sirali = model
            .sirala(&o.once, &o.sonra, &o.beklenen, None, &o.adaylar)
            .expect("bağlam modeli");
        if sirali[0].kelime == o.beklenen {
            ilk += 1;
        } else {
            let _ = writeln!(
                ayrinti,
                "{} ___ {}\n    beklenen: {}, sıralama: {}",
                o.once,
                o.sonra,
                o.beklenen,
                sirali
                    .iter()
                    .map(|a| a.kelime.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
    let sure = ms(bas);
    yaz(
        "baglam",
        &[
            s("model.baglam.ornek", sayi(k.baglam.len())),
            s("model.baglam.ilk_sirada", sayi(ilk)),
            s("model.baglam.verilen_sirada_ilk", sayi(ilk_sozluk_sirasi)),
            s("sure.model.baglam_ms", sure),
        ],
        &ayrinti,
    );
}

#[tokio::test]
async fn anlam() {
    let Some(veri) = veri() else { return };
    let k: BaglamAnlamKumesi = kume("baglam-anlam.json");
    let ikili = veri.join("llama-server").join(if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    });
    assert!(ikili.is_file(), "{} yok", ikili.display());
    let ikili = ikili.to_string_lossy().into_owned();
    let model = Anlam::new(veri.join("anlam"));
    let p = &k.anlam.paragraflar;
    let mut ayrinti = String::new();
    let (mut ilk, mut ilk_uc) = (0, 0);
    let bas = Instant::now();
    for q in &k.anlam.sorgular {
        assert!(q.beklenen < p.len(), "sorgu paragraf sırası taşıyor");
        let sonuc = model
            .ara(&ikili, &q.sorgu, p, 3)
            .await
            .expect("anlam modeli");
        let sira = sonuc.iter().position(|x| x.indeks == q.beklenen);
        ilk += usize::from(sira == Some(0));
        ilk_uc += usize::from(sira.is_some());
        if sira != Some(0) {
            let _ = writeln!(
                ayrinti,
                "[{}] {}\n    beklenen {}: {}\n    ilk çıkan {}: {}",
                sira.map_or("ilk üçte yok".to_owned(), |x| format!(
                    "{}. sırada",
                    x + 1
                )),
                q.sorgu,
                q.beklenen,
                p[q.beklenen],
                sonuc.first().map_or(0, |x| x.indeks),
                sonuc.first().map_or("", |x| p[x.indeks].as_str())
            );
        }
    }
    let sure = ms(bas);
    model.kapat_hemen();
    yaz(
        "anlam",
        &[
            s("model.anlam.sorgu", sayi(k.anlam.sorgular.len())),
            s("model.anlam.ilk_sirada", sayi(ilk)),
            s("model.anlam.ilk_ucte", sayi(ilk_uc)),
            s("sure.model.anlam_ms", sure),
        ],
        &ayrinti,
    );
}
