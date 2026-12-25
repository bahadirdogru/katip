//! Arka ucun uçtan uca denetimi: `testler/metinler/` altındaki örnek metinler dil kurallarından,
//! editör okumasından, çekim işlevlerinden ve dosya yazıcılarından geçirilir.
//!
//! İki katman vardır:
//! - **Beklenti** (elle yazılır): metne bilerek konmuş hataların yakalanması, doğru cümlelere
//!   dokunulmaması. `? ` işaretli satırlar ve `bilinenKacak` listeleri bugün yakalanamayanlardır;
//!   yakalanmaya başlarlarsa test bunu da bildirir, böylece liste güncel kalır.
//! - **Anlık görüntü** (`testler/beklenen/`): çıktının tamamı. Bir sürümde davranış değişirse
//!   fark burada görünür. Değişiklik isteniyorsa `KATIP_BEKLENEN_YAZ=1` ile yeniden yazılır ve
//!   `git diff` ile gözden geçirilir.
//!
//! Çalıştırma: `cargo test --release --test ornek_metinler` (ya da kökte `npm run test:arka`).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use katip_lib::dil::{self, BolumGirdisi, Okur};
use katip_lib::dilbilgisi::DilBilgisiBulgusu;
use katip_lib::disa_aktar::{self, Blok};
use katip_lib::{ice_aktar, icml, kitap};
use katip_sozluk::Sozluk;
use serde::Deserialize;

const YAZ_DEGISKENI: &str = "KATIP_BEKLENEN_YAZ";

fn depo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("depo kökü")
        .to_owned()
}

fn metin_yolu(ad: &str) -> PathBuf {
    depo().join("testler").join("metinler").join(ad)
}

/// Dosyayı okur; satır sonları işletim sisteminden bağımsız olsun diye `\n` yapılır.
fn oku(yol: &Path) -> String {
    std::fs::read_to_string(yol)
        .unwrap_or_else(|e| panic!("{} okunamadı: {e}", yol.display()))
        .replace("\r\n", "\n")
}

fn sozluk() -> Sozluk {
    let yol = katip_lib::sozluk::depo_yolu();
    Sozluk::ac(&yol).unwrap_or_else(|e| panic!("{} açılamadı: {e}", yol.display()))
}

/// Çıktıyı `testler/beklenen/<ad>` ile karşılaştırır. `KATIP_BEKLENEN_YAZ=1` ise dosyayı yazar.
fn anlik(ad: &str, cikti: &str) {
    let yol = depo().join("testler").join("beklenen").join(ad);
    let cikti = cikti.replace("\r\n", "\n");
    if std::env::var_os(YAZ_DEGISKENI).is_some_and(|v| !v.is_empty() && v != "0") {
        std::fs::create_dir_all(yol.parent().unwrap()).unwrap();
        std::fs::write(&yol, &cikti).unwrap();
        return;
    }
    if !yol.is_file() {
        panic!(
            "{} yok. İlk kez üretmek için {YAZ_DEGISKENI}=1 ile çalıştırın.",
            yol.display()
        );
    }
    let beklenen = oku(&yol);
    if beklenen == cikti {
        return;
    }
    let mut fark = String::new();
    let (b, c): (Vec<&str>, Vec<&str>) = (beklenen.lines().collect(), cikti.lines().collect());
    let mut gosterilen = 0;
    for i in 0..b.len().max(c.len()) {
        let (x, y) = (b.get(i), c.get(i));
        if x != y {
            let _ = writeln!(fark, "  satır {}:", i + 1);
            let _ = writeln!(fark, "    beklenen: {}", x.unwrap_or(&"(yok)"));
            let _ = writeln!(fark, "    çıkan   : {}", y.unwrap_or(&"(yok)"));
            gosterilen += 1;
            if gosterilen == 15 {
                let _ = writeln!(fark, "  …");
                break;
            }
        }
    }
    let yeni = depo().join("src-tauri").join("target").join("e2e").join(ad);
    std::fs::create_dir_all(yeni.parent().unwrap()).unwrap();
    std::fs::write(&yeni, &cikti).unwrap();
    panic!(
        "Anlık görüntü değişti: testler/beklenen/{ad}\n{fark}\nYeni çıktı: {}\nDeğişiklik isteniyorsa {YAZ_DEGISKENI}=1 ile yeniden yazıp git diff ile gözden geçirin.",
        yeni.display()
    );
}

/// Ölçülen sayıları `src-tauri/target/e2e/olcum/<ad>.json` dosyasına yazar. `tools/olcum.mjs`
/// bu dosyaları toplar, hedeflerle (`testler/olcum/hedefler.json`) karşılaştırır ve karneyi
/// çıkarır. Her test kendi dosyasını yazar; testler aynı anda koştuğu için ortak dosya yoktur.
/// Sayılar doğrulamadan (assert) önce yazılır: test kalsa da ölçüm görünür.
fn olcum(ad: &str, sayilar: &[(&str, f64)]) {
    let yol = depo()
        .join("src-tauri")
        .join("target")
        .join("e2e")
        .join("olcum")
        .join(format!("{ad}.json"));
    std::fs::create_dir_all(yol.parent().unwrap()).unwrap();
    let nesne: serde_json::Map<String, serde_json::Value> = sayilar
        .iter()
        .map(|(k, v)| ((*k).to_owned(), serde_json::json!(v)))
        .collect();
    std::fs::write(&yol, serde_json::to_string_pretty(&nesne).unwrap() + "\n").unwrap();
}

// ---------------------------------------------------------------------------------------------
// Noktalama kuralları
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum Isaret {
    /// İşaretsiz: yanlış dosyasında yakalanmalı, doğru dosyasında temiz çıkmalı.
    Yok,
    /// `? `: bilinen kaçak ya da bilinen yanlış alarm.
    Bilinen,
    /// `v `: yalnızca isteğe bağlı virgül kuralı açıkken yakalanır.
    Virgul,
}

fn satirlar(ad: &str) -> Vec<(Isaret, String)> {
    oku(&metin_yolu(ad))
        .lines()
        .filter(|s| !s.trim().is_empty() && !s.starts_with('#'))
        .map(|s| match s.split_at_checked(2) {
            Some(("? ", m)) => (Isaret::Bilinen, m.to_owned()),
            Some(("v ", m)) => (Isaret::Virgul, m.to_owned()),
            _ => (Isaret::Yok, s.to_owned()),
        })
        .collect()
}

/// Önerilerin hepsini uygular (konumlar UTF-16 dizinidir).
fn uygula(metin: &str, bulgular: &[DilBilgisiBulgusu]) -> String {
    let mut birimler: Vec<u16> = metin.encode_utf16().collect();
    let mut sirali: Vec<&DilBilgisiBulgusu> = bulgular.iter().collect();
    sirali.sort_by_key(|b| std::cmp::Reverse(b.bas));
    let mut sinir = usize::MAX;
    for b in sirali {
        if b.son > sinir || b.son > birimler.len() || b.bas > b.son {
            continue; // çakışan öneri uygulanmaz
        }
        birimler.splice(b.bas..b.son, b.oneri.encode_utf16());
        sinir = b.bas;
    }
    String::from_utf16_lossy(&birimler)
}

fn bulgu_dokumu(cikti: &mut String, metin: &str, bulgular: &[DilBilgisiBulgusu]) {
    let _ = writeln!(cikti, "{metin}");
    for b in bulgular {
        let _ = writeln!(
            cikti,
            "    [{}–{}] «{}» → «{}»  {}",
            b.bas, b.son, b.asil, b.oneri, b.aciklama
        );
    }
    if !bulgular.is_empty() {
        let _ = writeln!(cikti, "    ⇒ {}", uygula(metin, bulgular));
    }
}

#[test]
fn noktalama_ornekleri() {
    let yanlis = satirlar("noktalama-yanlis.txt");
    let dogru = satirlar("noktalama-dogru.txt");
    let metinler = |s: &[(Isaret, String)]| s.iter().map(|(_, m)| m.clone()).collect::<Vec<_>>();
    let mut sorunlar = Vec::new();
    let mut dokum = String::new();

    // Yanlış örnekler: varsayılan ayarla (virgül kuralı kapalı) ve virgül kuralı açıkken.
    let y_metin = metinler(&yanlis);
    let kapali = dil::noktalama_kurallari(&y_metin, false);
    let acik = dil::noktalama_kurallari(&y_metin, true);
    let mut yakalanan = 0;
    let _ = writeln!(dokum, "## Yanlış örnekler\n");
    for (i, (isaret, metin)) in yanlis.iter().enumerate() {
        let (k, a) = (!kapali[i].is_empty(), !acik[i].is_empty());
        match isaret {
            Isaret::Yok if !k => sorunlar.push(format!("KAÇAK (yakalanmadı): {metin}")),
            Isaret::Bilinen if k || a => sorunlar.push(format!(
                "İYİLEŞME (artık yakalanıyor; \"? \" işaretini silin ya da \"v \" yapın): {metin}"
            )),
            Isaret::Virgul if k => sorunlar.push(format!(
                "İYİLEŞME (virgül kuralı kapalıyken de yakalanıyor; \"v \" işaretini silin): {metin}"
            )),
            Isaret::Virgul if !a => {
                sorunlar.push(format!("KAÇAK (virgül kuralı açıkken de yakalanmadı): {metin}"))
            }
            _ => {}
        }
        yakalanan += usize::from(k);
        bulgu_dokumu(&mut dokum, metin, &acik[i]);
    }

    // Doğru örnekler: varsayılan ayarla hiçbir öneri çıkmamalı.
    let d_metin = metinler(&dogru);
    let d_kapali = dil::noktalama_kurallari(&d_metin, false);
    let d_acik = dil::noktalama_kurallari(&d_metin, true);
    let mut temiz = 0;
    let _ = writeln!(dokum, "\n## Doğru örnekler (yalnızca öneri çıkanlar)\n");
    for (i, (isaret, metin)) in dogru.iter().enumerate() {
        let alarm = !d_kapali[i].is_empty();
        match isaret {
            Isaret::Yok if alarm => sorunlar.push(format!(
                "YANLIŞ ALARM: {metin}\n      öneri: {}",
                uygula(metin, &d_kapali[i])
            )),
            Isaret::Bilinen if !alarm => sorunlar.push(format!(
                "İYİLEŞME (artık temiz; \"? \" işaretini silin): {metin}"
            )),
            Isaret::Virgul => sorunlar.push(format!(
                "\"v \" işareti yalnızca yanlış örneklerde kullanılır: {metin}"
            )),
            _ => {}
        }
        temiz += usize::from(!alarm);
        if !d_acik[i].is_empty() {
            bulgu_dokumu(&mut dokum, metin, &d_acik[i]);
        }
    }

    let karne = format!(
        "Yanlış örnek: {yakalanan}/{} yakalandı (virgül kuralı açıkken {}/{}). Doğru örnek: {temiz}/{} temiz.",
        yanlis.len(),
        acik.iter().filter(|b| !b.is_empty()).count(),
        yanlis.len(),
        dogru.len()
    );
    println!("{karne}");
    let say = |s: &[(Isaret, String)], i: Isaret| s.iter().filter(|(x, _)| *x == i).count() as f64;
    olcum(
        "noktalama",
        &[
            ("noktalama.yanlis.ornek", yanlis.len() as f64),
            ("noktalama.yanlis.yakalanan", yakalanan as f64),
            (
                "noktalama.yanlis.yakalanan_virgul_acik",
                acik.iter().filter(|b| !b.is_empty()).count() as f64,
            ),
            (
                "noktalama.yanlis.bilinen_kacak",
                say(&yanlis, Isaret::Bilinen),
            ),
            ("noktalama.dogru.ornek", dogru.len() as f64),
            ("noktalama.dogru.temiz", temiz as f64),
            (
                "noktalama.dogru.bilinen_alarm",
                say(&dogru, Isaret::Bilinen),
            ),
            (
                "noktalama.dogru.alarm_virgul_acik",
                d_acik.iter().filter(|b| !b.is_empty()).count() as f64,
            ),
        ],
    );
    assert!(
        sorunlar.is_empty(),
        "Noktalama örneklerinde {} sorun:\n  {}\n{karne}",
        sorunlar.len(),
        sorunlar.join("\n  ")
    );
    anlik("noktalama.txt", &format!("{karne}\n\n{dokum}"));
}

// ---------------------------------------------------------------------------------------------
// Editör okuması
// ---------------------------------------------------------------------------------------------

/// Markdown metnini `# Başlık` satırlarından bölümlere ayırır (arayüzdeki `bolumler` gibi).
fn bolumler(md: &str) -> Vec<BolumGirdisi> {
    let mut sonuc: Vec<BolumGirdisi> = Vec::new();
    for satir in md.lines().map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(baslik) = satir.strip_prefix("# ") {
            sonuc.push(BolumGirdisi {
                baslik: baslik.to_owned(),
                metin: String::new(),
            });
            continue;
        }
        if sonuc.is_empty() {
            sonuc.push(BolumGirdisi {
                baslik: "Giriş".into(),
                metin: String::new(),
            });
        }
        let b = sonuc.last_mut().unwrap();
        if !b.metin.is_empty() {
            b.metin.push('\n');
        }
        b.metin.push_str(satir.trim_matches('*'));
    }
    sonuc.retain(|b| !b.metin.trim().is_empty());
    sonuc
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct Liste {
    /// Bu parçayı içeren bir bulgu çıkmalı.
    bulunmali: Vec<String>,
    /// Çıkması gerekir ama bugün çıkmıyor.
    bilinen_kacak: Vec<String>,
    /// Bu parçayı içeren bulgu çıkmamalı (doğru cümle).
    bulunmamali: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct OzellikBeklentisi {
    kisi: String,
    ozellik: String,
    celiski: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EditorBeklentisi {
    #[serde(default)]
    aciklama: String,
    okur: Okur,
    #[serde(default)]
    kisiler: Vec<String>,
    #[serde(default)]
    devrik: Liste,
    #[serde(default)]
    kip: Liste,
    #[serde(default)]
    yarim: Liste,
    #[serde(default)]
    zaman_ifadeleri: Liste,
    #[serde(default)]
    uzun_cumleler: Liste,
    /// Hedef okura yabancı kalabilecek kelimeler (sözlük biçimi).
    #[serde(default)]
    kelimeler: Liste,
    #[serde(default)]
    ozellikler: Vec<OzellikBeklentisi>,
    /// Hiç özelliği çıkmaması gereken kişiler.
    #[serde(default)]
    ozelliksiz: Vec<String>,
}

/// Editör okuması ölçümü: beklenen bulgulardan kaçı çıktı, doğru cümlelerden kaçı uyarıldı.
#[derive(Debug, Default)]
struct ListeSayimi {
    /// `bulunmali` + `bilinenKacak`: çıkması gereken bulgu sayısı.
    beklenen: usize,
    bulunan: usize,
    /// `bulunmamali`: uyarılmaması gereken örnek sayısı.
    temiz_ornek: usize,
    yanlis_alarm: usize,
}

fn liste_denetle(
    ad: &str,
    liste: &Liste,
    bulunan: &[String],
    sorunlar: &mut Vec<String>,
    sayim: &mut ListeSayimi,
) {
    let var = |parca: &str| bulunan.iter().any(|b| b.contains(parca));
    sayim.beklenen += liste.bulunmali.len() + liste.bilinen_kacak.len();
    sayim.temiz_ornek += liste.bulunmamali.len();
    for p in &liste.bulunmali {
        if var(p) {
            sayim.bulunan += 1;
        } else {
            sorunlar.push(format!("{ad}: KAÇAK (bulunmadı): {p}"));
        }
    }
    for p in &liste.bilinen_kacak {
        if var(p) {
            sayim.bulunan += 1;
            sorunlar.push(format!(
                "{ad}: İYİLEŞME (artık bulunuyor; bilinenKacak'tan bulunmali'ya taşıyın): {p}"
            ));
        }
    }
    for p in &liste.bulunmamali {
        if var(p) {
            sayim.yanlis_alarm += 1;
            sorunlar.push(format!("{ad}: YANLIŞ ALARM: {p}"));
        }
    }
}

fn editor_metni(ad: &str) {
    let md = oku(&metin_yolu(&format!("{ad}.md")));
    let beklenti: EditorBeklentisi =
        serde_json::from_str(&oku(&metin_yolu(&format!("{ad}.beklenti.json"))))
            .unwrap_or_else(|e| panic!("{ad}.beklenti.json okunamadı: {e}"));
    let _ = &beklenti.aciklama;
    let girdiler = bolumler(&md);
    let rapor = dil::editor_degerlendir(&sozluk(), &girdiler, &beklenti.kisiler, beklenti.okur)
        .unwrap_or_else(|e| panic!("{ad}: değerlendirme hatası: {e}"));

    let mut sorunlar = Vec::new();
    let mut sayim = ListeSayimi::default();
    let topla = |sec: &dyn Fn(&dil::BolumRaporu) -> Vec<String>| -> Vec<String> {
        rapor.bolumler.iter().flat_map(sec).collect()
    };
    let devrik = topla(&|b| b.devrik.iter().map(|y| y.metin.clone()).collect());
    let kip = topla(&|b| b.kip.iter().map(|i| i.metin.clone()).collect());
    let yarim = topla(&|b| {
        b.yarim
            .iter()
            .map(|i| format!("{} | {}", i.neden, i.metin))
            .collect()
    });
    let zaman = topla(&|b| b.zaman_ifadeleri.iter().map(|y| y.metin.clone()).collect());
    let uzun = topla(&|b| b.uzun_cumleler.iter().map(|y| y.metin.clone()).collect());
    let kelimeler: Vec<String> = rapor.kelimeler.iter().map(|k| k.kelime.clone()).collect();
    liste_denetle(
        "devrik",
        &beklenti.devrik,
        &devrik,
        &mut sorunlar,
        &mut sayim,
    );
    liste_denetle("kip", &beklenti.kip, &kip, &mut sorunlar, &mut sayim);
    liste_denetle("yarım", &beklenti.yarim, &yarim, &mut sorunlar, &mut sayim);
    liste_denetle(
        "zaman ifadesi",
        &beklenti.zaman_ifadeleri,
        &zaman,
        &mut sorunlar,
        &mut sayim,
    );
    liste_denetle(
        "uzun cümle",
        &beklenti.uzun_cumleler,
        &uzun,
        &mut sorunlar,
        &mut sayim,
    );
    liste_denetle(
        "kelime",
        &beklenti.kelimeler,
        &kelimeler,
        &mut sorunlar,
        &mut sayim,
    );
    let mut ozellik_dogru = 0;
    for o in &beklenti.ozellikler {
        match rapor
            .ozellikler
            .iter()
            .find(|x| x.kisi == o.kisi && x.ozellik == o.ozellik)
        {
            None => sorunlar.push(format!("özellik: bulunmadı: {} / {}", o.kisi, o.ozellik)),
            Some(x) if x.celiski != o.celiski => sorunlar.push(format!(
                "özellik: {} / {} için çelişki {} bekleniyordu, {} çıktı (değerler: {})",
                o.kisi,
                o.ozellik,
                o.celiski,
                x.celiski,
                x.gecisler
                    .iter()
                    .map(|g| g.deger.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            _ => ozellik_dogru += 1,
        }
    }
    for kisi in &beklenti.ozelliksiz {
        if rapor.ozellikler.iter().any(|x| &x.kisi == kisi) {
            sorunlar.push(format!("özellik: {kisi} için özellik çıkmamalıydı"));
        }
    }
    let a = |k: &str| format!("editor.{ad}.{k}");
    let adlar = [
        a("beklenen"),
        a("bulunan"),
        a("temiz_ornek"),
        a("yanlis_alarm"),
        a("ozellik"),
        a("ozellik_dogru"),
    ];
    olcum(
        &format!("editor-{ad}"),
        &[
            (&adlar[0], sayim.beklenen as f64),
            (&adlar[1], sayim.bulunan as f64),
            (&adlar[2], sayim.temiz_ornek as f64),
            (&adlar[3], sayim.yanlis_alarm as f64),
            (&adlar[4], beklenti.ozellikler.len() as f64),
            (&adlar[5], f64::from(ozellik_dogru)),
        ],
    );
    assert!(
        sorunlar.is_empty(),
        "{ad}.md için {} sorun:\n  {}",
        sorunlar.len(),
        sorunlar.join("\n  ")
    );
    anlik(
        &format!("{ad}.editor.json"),
        &(serde_json::to_string_pretty(&rapor).unwrap() + "\n"),
    );
}

#[test]
fn editoryal_degerlendirme() {
    editor_metni("editoryal");
}

#[test]
fn hikaye_tutarliligi() {
    editor_metni("tutarlilik");
}

#[test]
fn seviye_uygunlugu() {
    editor_metni("seviye");
}

/// Uygulamayla gelen örnek hikâye: gerçek bir edebî metinde davranış kayması burada görünür.
#[test]
fn ornek_kitap() {
    let md = oku(&depo().join("ornekler").join("pembe-incili-kaftan.md"));
    let girdiler = bolumler(&md);
    let paragraflar: Vec<String> = girdiler
        .iter()
        .flat_map(|b| b.metin.lines().map(str::to_owned))
        .collect();
    let bas = std::time::Instant::now();
    let bulgular = dil::noktalama_kurallari(&paragraflar, false);
    let noktalama_ms = bas.elapsed().as_secs_f64() * 1000.0;
    let mut dokum = String::new();
    let mut sayi = 0;
    for (p, b) in paragraflar.iter().zip(&bulgular) {
        if !b.is_empty() {
            sayi += b.len();
            bulgu_dokumu(&mut dokum, p, b);
        }
    }
    anlik(
        "pembe-incili-kaftan.noktalama.txt",
        &format!(
            "{} paragrafta {sayi} noktalama önerisi.\n\n{dokum}",
            paragraflar.len()
        ),
    );
    let sozluk = sozluk();
    let bas = std::time::Instant::now();
    let rapor = dil::editor_degerlendir(&sozluk, &girdiler, &[], Okur::Yetiskin).unwrap();
    let editor_ms = bas.elapsed().as_secs_f64() * 1000.0;
    olcum(
        "kitap",
        &[
            ("kitap.paragraf", paragraflar.len() as f64),
            ("kitap.noktalama_onerisi", sayi as f64),
            ("sure.kitap_noktalama_ms", noktalama_ms.round()),
            ("sure.kitap_editor_ms", editor_ms.round()),
        ],
    );
    anlik(
        "pembe-incili-kaftan.editor.json",
        &(serde_json::to_string_pretty(&rapor).unwrap() + "\n"),
    );
}

// ---------------------------------------------------------------------------------------------
// Çekim: bir kelimenin metindeki biçimleri ve çekimi koruyarak değiştirme
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CekimOrnegi {
    metin: String,
    kelime: String,
    kok: String,
    /// Metinde bulunması gereken biçimler (küçük harfli).
    bicimler: Vec<String>,
    /// Bu kelimenin biçimi sayılmaması gerekenler.
    #[serde(default)]
    bicim_degil: Vec<String>,
    /// Bu kelimenin biçimi olmadığı hâlde bugün öyle sayılanlar (ör. türemiş "kitapçı").
    #[serde(default)]
    bilinen_yanlis_bicim: Vec<String>,
    yeni: String,
    /// Biçim → yeni kelimenin aynı çekimi.
    uyarlanan: std::collections::BTreeMap<String, String>,
}

#[test]
fn cekimli_arama_ve_degistirme() {
    let ornekler: Vec<CekimOrnegi> = serde_json::from_str(&oku(&metin_yolu("cekim.json")))
        .unwrap_or_else(|e| panic!("cekim.json okunamadı: {e}"));
    let mut sorunlar = Vec::new();
    let mut dokum = String::new();
    let (mut bicim, mut bicim_bulunan, mut uyarlama, mut uyarlama_dogru) = (0, 0, 0, 0);
    let (mut bicim_degil, mut yanlis_bicim) = (0, 0);
    for o in &ornekler {
        let sonuc = dil::kok_bicimleri(&o.metin, &o.kelime);
        if sonuc.kok.as_deref() != Some(o.kok.as_str()) {
            sorunlar.push(format!(
                "{}: kök {:?} bekleniyordu, {:?} çıktı",
                o.kelime, o.kok, sonuc.kok
            ));
        }
        let bulunan: BTreeSet<&str> = sonuc.bicimler.iter().map(String::as_str).collect();
        bicim += o.bicimler.len();
        // Payda beklenen çekimlerin tamamıdır: bulunamayan biçim uyarlanamamış sayılır.
        uyarlama += o.uyarlanan.len();
        bicim_degil += o.bicim_degil.len() + o.bilinen_yanlis_bicim.len();
        for b in &o.bicimler {
            if bulunan.contains(b.as_str()) {
                bicim_bulunan += 1;
            } else {
                sorunlar.push(format!("{}: biçim bulunmadı: {b}", o.kelime));
            }
        }
        for b in &o.bicim_degil {
            if bulunan.contains(b.as_str()) {
                yanlis_bicim += 1;
                sorunlar.push(format!("{}: yanlış biçim sayıldı: {b}", o.kelime));
            }
        }
        for b in &o.bilinen_yanlis_bicim {
            yanlis_bicim += usize::from(bulunan.contains(b.as_str()));
            if !bulunan.contains(b.as_str()) {
                sorunlar.push(format!(
                    "{}: İYİLEŞME (artık biçim sayılmıyor; bilinenYanlisBicim'den bicimDegil'e taşıyın): {b}",
                    o.kelime
                ));
            }
        }
        let _ = writeln!(dokum, "{} → {}", o.kelime, o.yeni);
        for b in &sonuc.bicimler {
            let yeni = dil::uyarla(b, &o.kok, std::slice::from_ref(&o.yeni))
                .into_iter()
                .next()
                .flatten();
            let _ = writeln!(
                dokum,
                "    {b} → {}",
                yeni.as_deref().unwrap_or("(üretilemedi)")
            );
            if let Some(beklenen) = o.uyarlanan.get(b) {
                uyarlama_dogru += usize::from(yeni.as_deref() == Some(beklenen.as_str()));
                if yeni.as_deref() != Some(beklenen.as_str()) {
                    sorunlar.push(format!(
                        "{} → {}: {b} için {beklenen} bekleniyordu, {:?} çıktı",
                        o.kelime, o.yeni, yeni
                    ));
                }
            }
        }
        for b in o.uyarlanan.keys() {
            if !bulunan.contains(b.as_str()) {
                sorunlar.push(format!(
                    "{}: uyarlanan listesindeki biçim metinde bulunmadı: {b}",
                    o.kelime
                ));
            }
        }
    }
    olcum(
        "cekim",
        &[
            ("cekim.bicim", bicim as f64),
            ("cekim.bicim_bulunan", bicim_bulunan as f64),
            ("cekim.bicim_degil", bicim_degil as f64),
            ("cekim.yanlis_bicim", yanlis_bicim as f64),
            ("cekim.uyarlama", uyarlama as f64),
            ("cekim.uyarlama_dogru", uyarlama_dogru as f64),
        ],
    );
    assert!(
        sorunlar.is_empty(),
        "Çekim örneklerinde {} sorun:\n  {}",
        sorunlar.len(),
        sorunlar.join("\n  ")
    );
    anlik("cekim.txt", &dokum);
}

// ---------------------------------------------------------------------------------------------
// Dosyalar: dışa aktarma (Word, InDesign, düz metin), içe aktarma, .kitap
// ---------------------------------------------------------------------------------------------

/// Arayüzün `testler/metinler/bicimli.html` için ürettiği bloklar. Arayüz testi aynı dosyayı
/// kendi ürettiğiyle karşılaştırır; böylece iki taraf aynı sözleşmeye bağlı kalır.
fn bicimli_bloklar() -> Vec<Blok> {
    let yol = depo()
        .join("testler")
        .join("beklenen")
        .join("bicimli.bloklar.json");
    serde_json::from_str(&oku(&yol)).unwrap_or_else(|e| panic!("bicimli.bloklar.json: {e}"))
}

fn zip_parcasi(arsiv: &mut zip::ZipArchive<std::fs::File>, ad: &str) -> String {
    let mut s = String::new();
    arsiv
        .by_name(ad)
        .unwrap_or_else(|e| panic!("{ad} pakette yok: {e}"))
        .read_to_string(&mut s)
        .unwrap();
    s
}

/// Tek satırlık XML'i fark okunabilsin diye etiket aralarından böler.
fn satirli(xml: &str) -> String {
    xml.replace("><", ">\n<") + "\n"
}

#[test]
fn disa_aktarma_dosyalari() {
    let bloklar = bicimli_bloklar();
    let dizin = tempfile::tempdir().unwrap();

    // Word
    let docx = dizin.path().join("bicimli.docx");
    disa_aktar::disa_aktar(&docx, &bloklar, true).unwrap();
    let mut arsiv = zip::ZipArchive::new(std::fs::File::open(&docx).unwrap()).unwrap();
    let adlar: BTreeSet<String> = arsiv.file_names().map(str::to_owned).collect();
    for gerekli in [
        "[Content_Types].xml",
        "_rels/.rels",
        "word/document.xml",
        "word/styles.xml",
        "word/footnotes.xml",
        "word/_rels/document.xml.rels",
    ] {
        assert!(
            adlar.contains(gerekli),
            "docx içinde {gerekli} yok: {adlar:?}"
        );
    }
    let belge = zip_parcasi(&mut arsiv, "word/document.xml");
    let dipnotlar = zip_parcasi(&mut arsiv, "word/footnotes.xml");
    assert!(
        belge.contains("w:footnoteReference"),
        "dipnot göndermesi yok"
    );
    assert!(
        belge.contains(">status quo<"),
        "yabancı söz Türkçe kurallarla hecelenmemeli"
    );
    assert!(
        belge.contains("<w:softHyphen/>"),
        "heceleme açıkken yumuşak tire olmalı"
    );
    anlik("bicimli.docx.document.xml", &satirli(&belge));
    anlik("bicimli.docx.footnotes.xml", &satirli(&dipnotlar));

    // Heceleme kapalıyken yumuşak tire olmamalı.
    let hecesiz = dizin.path().join("hecesiz.docx");
    disa_aktar::disa_aktar(&hecesiz, &bloklar, false).unwrap();
    let mut arsiv2 = zip::ZipArchive::new(std::fs::File::open(&hecesiz).unwrap()).unwrap();
    assert!(!zip_parcasi(&mut arsiv2, "word/document.xml").contains("softHyphen"));

    // InDesign (ICML)
    let icml_yolu = dizin.path().join("bicimli.icml");
    disa_aktar::disa_aktar(&icml_yolu, &bloklar, true).unwrap();
    let icml_metni = oku(&icml_yolu);
    assert_eq!(icml_metni, icml::icml_yaz(&bloklar).replace("\r\n", "\n"));
    assert!(icml_metni.contains("<Footnote>"), "ICML'de dipnot yok");
    assert!(
        !icml_metni.contains('\u{AD}'),
        "ICML'de yumuşak tire olmamalı"
    );
    anlik("bicimli.icml", &icml_metni);

    // Düz metin
    let txt = dizin.path().join("bicimli.txt");
    disa_aktar::disa_aktar(&txt, &bloklar, false).unwrap();
    anlik("bicimli.txt", &oku(&txt));

    // Yazılan Word dosyası geri okunabilmeli; metin kaybolmamalı.
    let geri = ice_aktar::ice_aktar(&hecesiz).unwrap();
    let kelimeler = bloklar
        .iter()
        .flat_map(|b| b.parcalar.iter())
        .flat_map(|p| p.metin.split_whitespace());
    for kelime in kelimeler.filter(|k| k.chars().count() > 3) {
        let kacisli = kelime
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        assert!(
            geri.html.contains(kelime) || geri.html.contains(&kacisli),
            "Word'e yazılıp geri okunan metinde «{kelime}» yok"
        );
    }
    anlik(
        "bicimli.docx.geri-okunan.html",
        &(geri.html.replace("><", ">\n<") + "\n"),
    );

    // Dışa aktarılan her biçim geri alınabilmeli: InDesign (ICML) ve düz metin.
    let icml_geri = ice_aktar::ice_aktar(&icml_yolu).unwrap();
    let txt_geri = ice_aktar::ice_aktar(&txt).unwrap();
    let kelimeler = || {
        bloklar
            .iter()
            .flat_map(|b| b.parcalar.iter())
            .flat_map(|p| p.metin.split_whitespace())
            .filter(|k| k.chars().count() > 3)
    };
    for (ad, html) in [("ICML", &icml_geri.html), ("düz metin", &txt_geri.html)] {
        for kelime in kelimeler() {
            let kacisli = kelime
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            assert!(
                html.contains(kelime) || html.contains(&kacisli),
                "{ad} olarak yazılıp geri okunan metinde «{kelime}» yok"
            );
        }
        assert!(!html.contains('\u{AD}'), "{ad}: yumuşak tire kaldı");
    }
    // Word ve ICML'de biçim de geri gelir: dipnot, yabancı söz, alıntı, simge, hiza.
    let parcalar = || bloklar.iter().flat_map(|b| b.parcalar.iter());
    let beklenenler = [
        (parcalar().any(|p| p.dipnot.is_some()), "data-dipnot"),
        (parcalar().any(|p| p.dil.is_some()), "class=\"yabanci\""),
        (parcalar().any(|p| p.ust_simge), "<sup>"),
        (parcalar().any(|p| p.alt_simge), "<sub>"),
        (bloklar.iter().any(|b| b.alinti), "<blockquote>"),
        (
            bloklar.iter().any(|b| b.hiza.as_deref() == Some("right")),
            "text-align: right",
        ),
        (
            bloklar.iter().any(|b| b.hiza.as_deref() == Some("justify")),
            "text-align: justify",
        ),
    ];
    for (ad, html) in [("Word", &geri.html), ("ICML", &icml_geri.html)] {
        for (var, iz) in &beklenenler {
            assert!(
                !var || html.contains(iz),
                "{ad}: geri okunan metinde {iz} yok"
            );
        }
    }
    // İki biçimden geri okunan belge aynıdır; tek fark ICML'nin yabancı sözün dilini taşımamasıdır.
    assert_eq!(
        dilsiz(&geri.html),
        dilsiz(&icml_geri.html),
        "Word ve ICML'den geri okunan belgeler farklı"
    );
    anlik(
        "bicimli.icml.geri-okunan.html",
        &(icml_geri.html.replace("><", ">\n<") + "\n"),
    );
}

/// `lang="…"` değerlerini siler.
fn dilsiz(html: &str) -> String {
    let mut sonuc = String::with_capacity(html.len());
    let mut kalan = html;
    while let Some(i) = kalan.find(" lang=\"") {
        sonuc.push_str(&kalan[..i]);
        let son = kalan[i + 7..]
            .find('"')
            .map_or(kalan.len(), |j| i + 7 + j + 1);
        kalan = &kalan[son..];
    }
    sonuc.push_str(kalan);
    sonuc
}

#[test]
fn kitap_dosyasi_gidis_donus() {
    let html = oku(&metin_yolu("bicimli.html"));
    let belge = kitap::Document {
        content: html.clone(),
        ..kitap::Document::default()
    };
    let dizin = tempfile::tempdir().unwrap();
    let yol = dizin.path().join("deneme.kitap");
    kitap::write(&belge, &yol).unwrap();
    let okunan = kitap::read(&yol).unwrap();
    assert_eq!(okunan.content, html);
    assert!(okunan.content.contains("data-dipnot"));
    assert!(okunan.content.contains(r#"lang="la""#));

    // 0.5.0 ve öncesi yalnızca eski adı tanır; içerik iki adla da yazılır.
    let mut arsiv = zip::ZipArchive::new(std::fs::File::open(&yol).unwrap()).unwrap();
    assert_eq!(zip_parcasi(&mut arsiv, "content.html"), html);
    assert_eq!(zip_parcasi(&mut arsiv, "content.md"), html);
}
