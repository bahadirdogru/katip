//! `sozluk-derle`: Katip sözlük veritabanını derler ve sorgular.
//!
//! ```text
//! sozluk-derle derle   [--offline | --yenile] [--kaynak <kod>]... [--veri <dizin>] [--cikti <db>]
//! sozluk-derle sorgula [--veri <dizin> | --db <yol>] [--json] <komut> [değerler]
//! sozluk-derle ornekler [--veri <dizin> | --db <yol>]
//! ```

mod ayristir;
mod ham;
mod indir;
mod sorgula;
mod yerel;

use indir::Kip;
use katip_sozluk::{Birlestirici, Cinsiyet, Kaynak, Ozet, Sayim};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

const YARDIM: &str = "\
sozluk-derle — Katip sözlük veritabanı derleyicisi

KULLANIM
  sozluk-derle derle [seçenekler]
      --offline        Ağa çıkma; yalnızca veri/.onbellek/ içindeki dosyaları kullan
      --yenile         Önbellekte olsa bile kaynakları yeniden indir
      --haric <kod>    Bu kaynağı derlemeye katma (yinelenebilir). Kaynak, veritabanında ve
                       bildirimde dahil=false olarak görünür; hiçbir kaydı yazılmaz.
      --kaynak <kod>   Yalnızca bu kaynağı işle (yinelenebilir). Kısmi derleme
                       veri/.onbellek/sozluk-kismi.db dosyasına yazılır, bildirim güncellenmez.
      --veri <dizin>   veri dizini (varsayılan: depodaki veri/)
      --cikti <db>     çıktı dosyası (varsayılan: <veri>/sozluk.db). Başka bir dosyaya
                       yazıldığında KAYNAKLAR.json güncellenmez.

  sozluk-derle sorgula [--veri <dizin> | --db <yol>] [--json] <komut>
      ara <kelime>               madde: tanımlar, eş/zıt anlamlılar, deyimler, atasözleri
      onerile <önek> [limit]     ön ekle madde başı önerisi
      es <kelime>                eş anlamlılar
      zit <kelime>               zıt anlamlılar
      deyim <sorgu> [limit] [deyim|atasozu]   deyim/atasözü tam metin araması
      rastgele                   rastgele atasözü
      ozelad <ad>                özel ad (kişi/yer) kaydı
      yazim <kelime>             yazım listesi kaydı ve ek ipucu
      bulmaca <sorgu> [limit]    bulmaca sorularında/yanıtlarında arama
      siklik <kelime>            sıklık sırası
      etkisiz <kelime>           etkisiz (stop) sözcük mü?
      yanlis <kelime>            bilinen yazım yanlışı mı?
      kok <biçim>                çekimli biçimin kökleri
      kaynaklar                  kaynaklar, lisanslar, sayımlar
      istatistik                 tablo sayımları

  sozluk-derle ornekler          standart doğrulama sorgularını çalıştır

KAYNAK KODLARI (öncelik sırasıyla)
  katip word-data-csv sozluk-xml kenet vikisozluk deyimler-sql atasozu-deyim es-anlam bulmaca-sql
  turkce-sozluk-sql atasozleri-txt atasozleri-json derlemtr frequency-words trstop starlang-yanlis
  imla-kilavuzu kelimelistesi kelime-listesi erkek-isimler kadin-isimler tum-isimler isimler-sozlugu
  yer-isimleri yoresel-kelimeler mythes-tr conceptnet
";

fn main() -> ExitCode {
    let argumanlar: Vec<String> = std::env::args().skip(1).collect();
    let sonuc = match argumanlar.first().map(String::as_str) {
        Some("derle") => derle(&argumanlar[1..]),
        Some("sorgula") => sorgula::calistir(&argumanlar[1..]),
        Some("ornekler") => sorgula::ornekler(&argumanlar[1..]),
        Some("-h" | "--help" | "yardim") | None => {
            print!("{YARDIM}");
            Ok(())
        }
        Some(diger) => Err(format!("bilinmeyen komut '{diger}' (yardım için: sozluk-derle --help)")),
    };
    match sonuc {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("hata: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Depodaki `veri/` dizini (bu crate'in konumuna göre).
pub fn varsayilan_veri_dizini() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("veri")
}

fn derle(arg: &[String]) -> Result<(), String> {
    let mut kip = Kip::Olagan;
    let mut secili: Vec<Kaynak> = Vec::new();
    let mut haric: Vec<Kaynak> = Vec::new();
    let mut veri = varsayilan_veri_dizini();
    let mut cikti: Option<PathBuf> = None;
    let mut it = arg.iter();
    while let Some(a) = it.next() {
        let mut deger = |ad: &str| it.next().cloned().ok_or(format!("{ad} bir değer ister"));
        match a.as_str() {
            "--offline" | "--cevrimdisi" => kip = Kip::Cevrimdisi,
            "--yenile" => kip = Kip::Yenile,
            "--kaynak" => {
                let kod = deger("--kaynak")?;
                secili.push(Kaynak::koddan(&kod).ok_or(format!("bilinmeyen kaynak kodu '{kod}'"))?);
            }
            "--haric" => {
                let kod = deger("--haric")?;
                haric.push(Kaynak::koddan(&kod).ok_or(format!("bilinmeyen kaynak kodu '{kod}'"))?);
            }
            "--veri" => veri = PathBuf::from(deger("--veri")?),
            "--cikti" => cikti = Some(PathBuf::from(deger("--cikti")?)),
            diger => return Err(format!("bilinmeyen seçenek '{diger}'")),
        }
    }
    let kismi = !secili.is_empty();
    let onbellek = veri.join(".onbellek");
    let cikti = cikti.unwrap_or_else(|| if kismi { onbellek.join("sozluk-kismi.db") } else { veri.join("sozluk.db") });
    if kismi {
        eprintln!("uyarı: --kaynak süzgeciyle kısmi derleme yapılıyor → {}", cikti.display());
    }

    let basla = Instant::now();
    let mut b = Birlestirici::yeni();
    let mut dosyalar: Vec<(Kaynak, serde_json::Value)> = Vec::new();
    let ham_dizini = veri.join("yerel").join("ham");
    for k in Kaynak::HEPSI {
        if (kismi && !secili.contains(&k)) || haric.contains(&k) {
            if haric.contains(&k) {
                eprintln!("[{}] hariç tutuldu", k.kod());
            }
            continue;
        }
        let t = Instant::now();
        let rapor = if let Some(klasor) = yerel::klasor(k) {
            let (rapor, sha256) = yerel::yukle(k, &veri.join("yerel").join(klasor), &mut b)?;
            b.kaynak_dosyasi(k, None, &sha256);
            dosyalar.push((k, json!({ "dosya": if klasor.is_empty() { "yerel/*.tsv".to_string() } else { format!("yerel/{klasor}/*.tsv") }, "sha256": sha256, "indirilmeTarihi": null, "boyutBayt": null })));
            rapor
        } else if indir::dosya_adi(k).is_none() {
            // Proje sahibinin verdiği ham dosya: indirilmez, depodan okunur.
            let yol = ham::ham_yolu(&ham_dizini, k).ok_or(format!(
                "[{}] {} bulunamadı ({}); kaynağı atlamak için --haric {}",
                k.kod(),
                k.bilgi().ad,
                ham_dizini.display(),
                k.kod()
            ))?;
            let (sha256, boyut) = indir::sha256_dosya(&yol).map_err(|e| format!("{}: {e}", yol.display()))?;
            b.kaynak_dosyasi(k, None, &sha256);
            let ad = yol.file_name().map(|a| a.to_string_lossy().into_owned()).unwrap_or_default();
            dosyalar.push((k, json!({ "dosya": format!("yerel/ham/{ad}"), "sha256": sha256, "indirilmeTarihi": null, "boyutBayt": boyut })));
            let sonuc = match k {
                Kaynak::WordDataCsv => ham::word_data(&yol, &mut b),
                Kaynak::SozlukXml => ham::sozluk_xml(&yol, &mut b),
                Kaynak::DeyimlerSql => ham::deyimler_sql(&yol, &mut b),
                Kaynak::BulmacaSql => ham::bulmaca_sql(&yol, &mut b),
                Kaynak::TurkceSozlukSql => ham::turkce_sozluk_sql(&yol, &mut b),
                Kaynak::AtasozleriTxt => ham::atasozleri_txt(&yol, &mut b),
                Kaynak::AtasozleriJson => ham::atasozleri_json(&yol, &mut b),
                Kaynak::ImlaKilavuzu | Kaynak::KelimeListesi | Kaynak::KelimeListesi2 => ham::yazim_listesi(k, &yol, &mut b),
                Kaynak::ErkekIsimler => ham::isim_listesi(k, Some(Cinsiyet::Erkek), &yol, &mut b),
                Kaynak::KadinIsimler => ham::isim_listesi(k, Some(Cinsiyet::Kadin), &yol, &mut b),
                Kaynak::TumIsimler => ham::isim_listesi(k, None, &yol, &mut b),
                Kaynak::IsimlerSozlugu => ham::isimler_sozlugu(&yol, &mut b),
                Kaynak::YerIsimleri => ham::yer_isimleri(&yol, &mut b),
                Kaynak::YoreselKelimeler => ham::yoresel_kelimeler(&yol, &mut b),
                _ => unreachable!("indirilen kaynak ham sayıldı"),
            };
            sonuc.map_err(|e| format!("[{}] ayrıştırılamadı: {e}", k.kod()))?
        } else {
            let d = indir::getir(k, &onbellek, kip).map_err(|e| format!("[{}] indirilemedi: {e}", k.kod()))?;
            eprintln!(
                "[{}] {} ({} bayt, {}, sha256 {}…)",
                k.kod(),
                if d.onbellekten { "önbellekten" } else { "indirildi" },
                d.boyut,
                d.tarih,
                &d.sha256[..12]
            );
            b.kaynak_dosyasi(k, Some(&d.tarih), &d.sha256);
            let mut bilgi = json!({
                "dosya": format!(".onbellek/{}", indir::dosya_adi(k).unwrap_or_default()),
                "sha256": d.sha256,
                "indirilmeTarihi": d.tarih,
                "boyutBayt": d.boyut,
            });
            let ayristirici = match k {
                Kaynak::Kenet => ayristir::kenet,
                Kaynak::Vikisozluk => ayristir::vikisozluk,
                Kaynak::AtasozuDeyim => ayristir::atasozu_deyim,
                Kaynak::EsAnlam => ayristir::es_anlam,
                Kaynak::Derlemtr => ayristir::derlemtr,
                Kaynak::FrequencyWords => ayristir::frequency_words,
                Kaynak::Trstop => ayristir::trstop,
                Kaynak::StarlangYanlis => ayristir::starlang_yanlis,
                _ => unreachable!("yerel kaynak indirilen sayıldı"),
            };
            let mut rapor = ayristirici(&d.yol, &mut b).map_err(|e| format!("[{}] ayrıştırılamadı: {e}", k.kod()))?;
            // Vikisözlük'ün ek yerel dosyası: atasözü sayfalarının ham vikimetni.
            if k == Kaynak::Vikisozluk {
                let ek = ham_dizini.join("atasozleri_ham.csv");
                if ek.is_file() {
                    let (sha256, boyut) = indir::sha256_dosya(&ek).map_err(|e| e.to_string())?;
                    bilgi["ekDosyalar"] = json!([{ "dosya": "yerel/ham/atasozleri_ham.csv", "sha256": sha256, "boyutBayt": boyut }]);
                    rapor = format!("{rapor}; {}", ham::atasozleri_ham(&ek, &mut b).map_err(|e| format!("[vikisozluk] {e}"))?);
                }
            }
            dosyalar.push((k, bilgi));
            rapor
        };
        eprintln!("[{}] {rapor} ({:.1} sn)", k.kod(), t.elapsed().as_secs_f32());
    }

    eprintln!("birleştiriliyor ve yazılıyor → {}", cikti.display());
    let ozet = b.yaz(&cikti).map_err(|e| e.to_string())?;
    let (db_sha, _) = indir::sha256_dosya(&cikti).map_err(|e| e.to_string())?;
    ozeti_yazdir(&ozet);
    eprintln!("veritabanı: {} bayt ({:.2} MB), sha256 {db_sha}", ozet.boyut_bayt, ozet.boyut_bayt as f64 / 1_048_576.0);
    // Bildirim yalnızca asıl veritabanı (veri/sozluk.db) yazıldığında güncellenir;
    // deneme çıktıları (--cikti, --kaynak) depodaki bildirimi değiştirmez.
    if !kismi && cikti == veri.join("sozluk.db") {
        let bildirim = bildirim(&ozet, &dosyalar, &db_sha);
        let yol = veri.join("KAYNAKLAR.json");
        let metin = serde_json::to_string_pretty(&bildirim).map_err(|e| e.to_string())? + "\n";
        std::fs::write(&yol, metin).map_err(|e| format!("{}: {e}", yol.display()))?;
        eprintln!("bildirim yazıldı → {}", yol.display());
    }
    eprintln!("toplam süre: {:.1} sn", basla.elapsed().as_secs_f32());
    Ok(())
}

fn sayim_satiri(ad: &str, s: &Sayim) -> String {
    format!(
        "{ad:<24}{:>7}{:>7}{:>7}{:>6}{:>6}{:>8}{:>7}{:>7}{:>8}{:>7}{:>7}{:>8}{:>8}{:>9}{:>6}",
        s.madde, s.tanim, s.es_anlam, s.zit_anlam, s.deyim, s.atasozu, s.cekim, s.siklik, s.etkisiz, s.yanlis,
        s.yazim, s.ozel_ad, s.bulmaca, s.birlesik, s.koken
    )
}

fn ozeti_yazdir(o: &Ozet) {
    let baslik = format!(
        "{:<24}{:>7}{:>7}{:>7}{:>6}{:>6}{:>8}{:>7}{:>7}{:>8}{:>7}{:>7}{:>8}{:>8}{:>9}{:>6}",
        "", "madde", "tanım", "eş", "zıt", "deyim", "atasözü", "çekim", "sıklık", "etkisiz", "yanlış",
        "yazım", "özel ad", "bulmaca", "birleşik", "köken"
    );
    println!("{baslik}");
    for k in o.kaynaklar.iter().filter(|k| k.dahil) {
        println!("{}", sayim_satiri(&format!("{} (ham)", k.kod), &k.ham));
        println!("{}", sayim_satiri(&format!("{} (son)", k.kod), &k.son));
    }
    println!("{}", sayim_satiri("TOPLAM (tekil)", &o.toplam));
    println!(
        "kelime satırı: {}, tekil tanım metni: {}, söz-kelime bağı: {}",
        o.kelime, o.anlam_metni, o.soz_kelime_bagi
    );
    println!("birleşme: {}", serde_json::to_string(&o.birlesme).unwrap_or_default());
}

/// `veri/KAYNAKLAR.json` içeriği.
fn bildirim(o: &Ozet, dosyalar: &[(Kaynak, serde_json::Value)], db_sha: &str) -> serde_json::Value {
    let kaynaklar: Vec<serde_json::Value> = Kaynak::HEPSI
        .into_iter()
        .map(|k| {
            let b = k.bilgi();
            let ozet = o.kaynaklar.iter().find(|x| x.kod == b.kod);
            let dosya = dosyalar.iter().find(|(d, _)| *d == k).map(|(_, v)| v.clone()).unwrap_or(json!({}));
            json!({
                "kod": b.kod,
                "dahil": ozet.is_some_and(|x| x.dahil),
                "oncelik": k.id(),
                "maskeBiti": k.bit(),
                "ad": b.ad,
                "url": b.url,
                "lisans": b.lisans,
                "lisansUrl": b.lisans_url,
                "atif": b.atif,
                "notlar": b.notlar,
                "dosya": dosya["dosya"],
                "indirilmeTarihi": dosya["indirilmeTarihi"],
                "sha256": dosya["sha256"],
                "boyutBayt": dosya["boyutBayt"],
                "ekDosyalar": dosya["ekDosyalar"],
                "ham": ozet.map(|x| x.ham),
                "son": ozet.map(|x| x.son),
            })
        })
        .collect();
    json!({
        "aciklama": "Katip sözlük veritabanının (sozluk.db) kaynak bildirimi. tools/sozluk-derle tarafından üretilir; elle düzenlemeyin.",
        "lisansNotu": "Veritabanı bir derlemedir: her kayıt kaynak maskesiyle (kaynak sütunu, bit = 1 << oncelik) etiketlidir ve her kaynak kendi lisansını korur. Katip'in kodu ve kendi listeleri AGPL-3.0'dır. Lisansı 'belirtilmemiş' olan yerel kaynakların yeniden dağıtım hakkı doğrulanmamıştır; herhangi biri --haric <kod> ile derlemeden çıkarılabilir.",
        "sayimAciklamasi": "ham: süzgeçlerden geçip birleştiriciye kabul edilen kayıtlar (tekrarlar dahil). son: bitmiş veritabanında bu kaynağın bitini taşıyan kayıtlar (bir kayıt birden çok kaynağa sayılabilir).",
        "semaSurumu": katip_sozluk::SEMA_SURUMU,
        "veritabani": { "dosya": "sozluk.db", "boyutBayt": o.boyut_bayt, "sha256": db_sha },
        "toplam": o.toplam,
        "kelime": o.kelime,
        "tekilTanimMetni": o.anlam_metni,
        "sozKelimeBagi": o.soz_kelime_bagi,
        "birlesme": o.birlesme,
        "kaynaklar": kaynaklar,
    })
}
