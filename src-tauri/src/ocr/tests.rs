use super::*;

/// `KATIP_OCR_MODEL`: `tur.traineddata` dosyasını içeren dizin; yoksa `None` (sınama atlanır).
fn model_dizini() -> Option<PathBuf> {
    let Ok(d) = std::env::var("KATIP_OCR_MODEL") else {
        eprintln!("KATIP_OCR_MODEL yok, atlandı");
        return None;
    };
    Some(PathBuf::from(d))
}

/// Modeli ASCII dışı harfli bir dizine kopyalayıp oradan kurar.
fn turkce_dizinde_ocr(tmp: &Path) -> Option<Ocr> {
    let kaynak = model_dizini()?.join(OCR_MODELI.ad);
    let dizin = tmp.join("Bahadır Çağlayan").join("ocr");
    std::fs::create_dir_all(&dizin).unwrap();
    std::fs::copy(kaynak, dizin.join(OCR_MODELI.ad)).unwrap();
    let ocr = Ocr::new(dizin);
    assert!(ocr.durum().kurulu);
    Some(ocr)
}

#[test]
fn model_kurulu_degilken() {
    let tmp = tempfile::tempdir().unwrap();
    let ocr = Ocr::new(tmp.path().join("ocr"));
    assert!(!ocr.durum().kurulu);
    assert_eq!(ocr.durum().boyut, OCR_MODELI.boyut);
    let yol = tmp.path().join("a.png");
    std::fs::write(&yol, b"x").unwrap();
    assert_eq!(ocr.ice_aktar(&yol, &|_, _| {}).unwrap_err(), MODEL_EKSIK);
    // Yarım dosya kurulu sayılmaz; silme onu da temizler.
    std::fs::create_dir_all(tmp.path().join("ocr")).unwrap();
    std::fs::write(ocr.dosya(), "x").unwrap();
    assert!(!ocr.durum().kurulu);
    ocr.sil().unwrap();
    assert!(!ocr.dosya().exists());
    ocr.sil().unwrap();
}

#[test]
fn isci_sayisi_sinirli() {
    let n = isci_sayisi();
    assert!((1..=4).contains(&n));
}

#[test]
fn kucuk_goruntu_buyutulur() {
    let g = hazirla_dene(800, 1200);
    assert_eq!(g, (1600, 2400));
    assert_eq!(hazirla_dene(1200, 1700), (1200, 1700));
}

fn hazirla_dene(g: u32, y: u32) -> (u32, u32) {
    sayfa::hazirla(image::GrayImage::new(g, y)).dimensions()
}

#[test]
fn bozuk_pdf_hata_verir() {
    let veri = Arc::new(b"%PDF-1.4 bozuk".to_vec());
    assert!(sayfa::pdf_sayfa_sayisi(&veri).is_err());
}

/// Görüntüyü PNG olarak yazar.
fn png_yaz(yol: &Path, gri: &image::GrayImage) {
    gri.save_with_format(yol, image::ImageFormat::Png).unwrap();
}

/// Model ASCII dışı yoldan yüklenir; görüntü de ASCII dışı adlı dosyadan okunur.
#[test]
fn turkce_yolla_goruntu_tanima() {
    let tmp = tempfile::tempdir().unwrap();
    let Some(ocr) = turkce_dizinde_ocr(tmp.path()) else {
        return;
    };
    let Ok(goruntuler) = std::env::var("KATIP_OCR_DIZINI") else {
        // Görüntü yoksa yalnızca motorun kurulduğu denetlenir.
        let model = std::fs::read(ocr.dosya()).unwrap();
        tesseract_kur(&model).unwrap();
        return;
    };
    let yol = tmp.path().join("Bahadır Çağlayan").join("Şükûn ığdır.png");
    let gri = image::open(Path::new(&goruntuler).join("temiz_1.png"))
        .unwrap()
        .to_luma8();
    png_yaz(&yol, &gri);
    let biten = AtomicUsize::new(0);
    let s = ocr
        .ice_aktar(&yol, &|n, t| {
            assert_eq!(t, 1);
            biten.store(n, Ordering::Release);
        })
        .unwrap();
    assert_eq!(biten.load(Ordering::Acquire), 1);
    assert_eq!(s.ad, "Şükûn ığdır");
    assert_eq!(s.taranmis_sayfa, 0);
    assert!(s.paragraf > 10, "{}", s.html);
    assert!(s.html.contains("<p>— Şüphesiz.</p>"), "{}", s.html);
    assert!(s.html.contains("İsmail"), "{}", s.html);
    assert!(s
        .not
        .as_deref()
        .unwrap()
        .starts_with("Metin tanıma (OCR) ile okundu: 1 sayfa"));
}

/// İptal bayrağı iş başında sıfırlanır; iş sürerken iptal "İptal edildi." döner.
#[test]
fn iptal_edilir() {
    let tmp = tempfile::tempdir().unwrap();
    let Some(ocr) = turkce_dizinde_ocr(tmp.path()) else {
        return;
    };
    // Dört boş sayfalık görüntülü PDF: ilk sayfa bitince iptal edilir.
    let mut jpeg = Vec::new();
    image::GrayImage::from_pixel(600, 800, image::Luma([255]))
        .write_to(
            &mut std::io::Cursor::new(&mut jpeg),
            image::ImageFormat::Jpeg,
        )
        .unwrap();
    let yol = tmp.path().join("boş.pdf");
    let sayfalar = vec![(jpeg.as_slice(), 600, 800); 4];
    std::fs::write(&yol, crate::ice_aktar::goruntulu_pdf(&sayfalar)).unwrap();
    let hata = ocr
        .ice_aktar(&yol, &|n, _| {
            if n >= 1 {
                ocr.iptal_et();
            }
        })
        .unwrap_err();
    assert_eq!(hata, IPTAL_EDILDI);
    // Sonraki iş iptal bayrağından etkilenmez: boş sayfalarda metin bulunmaz.
    let s = ocr.ice_aktar(&yol, &|_, _| {}).unwrap();
    assert_eq!((s.paragraf, s.taranmis_sayfa), (0, 4));
}

#[test]
fn okunamayan_sayfa_notu() {
    assert_eq!(okunamayan_notu(&[12, 280]), "2 sayfa okunamadı (12, 280).");
    let cok: Vec<usize> = (1..=12).collect();
    assert_eq!(
        okunamayan_notu(&cok),
        "12 sayfa okunamadı (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, …)."
    );
}

#[test]
fn paragraf_parcasinin_kaynagi() {
    let parcalar = [(0, true), (10, false), (20, true)];
    assert!(tanimadan_mi(&parcalar, 0, 10));
    assert!(!tanimadan_mi(&parcalar, 5, 12));
    assert!(!tanimadan_mi(&parcalar, 10, 20));
    assert!(tanimadan_mi(&parcalar, 20, 25));
}

/// Sayfa sonunda bölünen sözcük birleştikten sonra düzeltilir; tire metinde kalmaz.
#[test]
fn sayfa_sinirinda_bolunen_sozcuk() {
    let s = |v: &str| vec![v.to_owned()];
    for (a, b, c) in [
        ("Onlar yarın ge-", "lecek diye", "Onlar yarın gelecek diye"),
        ("Bir gün an-", "cak döner", "Bir gün ancak döner"),
        (
            "Bütün zaval-",
            "lilari topladı",
            "Bütün zavallıları topladı",
        ),
    ] {
        let mut p = s(a);
        ice_aktar::sayfa_ekle(&mut p, s(b));
        assert_eq!(p.len(), 1);
        assert_eq!(duzelt::duzelt(&p[0]).0, c);
    }
}

/// Saydam zemin beyaz sayılır.
#[test]
fn saydam_zemin_beyazdir() {
    let mut g = image::RgbaImage::from_pixel(1200, 1200, image::Rgba([0, 0, 0, 0]));
    g.put_pixel(5, 5, image::Rgba([0, 0, 0, 255]));
    let mut veri = Vec::new();
    g.write_to(
        &mut std::io::Cursor::new(&mut veri),
        image::ImageFormat::Png,
    )
    .unwrap();
    let gri = sayfa::goruntu_coz(&veri, None).unwrap();
    assert_eq!((gri.get_pixel(0, 0).0, gri.get_pixel(5, 5).0), ([255], [0]));
}

/// JPEG'e verilen EXIF yönünü ekler (APP1 bölümü).
fn exif_yonu_ekle(jpeg: &[u8], yon: u8) -> Vec<u8> {
    let mut exif = b"Exif\0\0MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0".to_vec();
    exif.extend_from_slice(&[yon, 0, 0, 0, 0, 0, 0]);
    let boy = (exif.len() + 2) as u16;
    let mut c = jpeg[..2].to_vec();
    c.extend_from_slice(&[0xFF, 0xE1]);
    c.extend_from_slice(&boy.to_be_bytes());
    c.extend_from_slice(&exif);
    c.extend_from_slice(&jpeg[2..]);
    c
}

fn jpeg_yap(gri: &image::GrayImage) -> Vec<u8> {
    let mut veri = Vec::new();
    gri.write_to(
        &mut std::io::Cursor::new(&mut veri),
        image::ImageFormat::Jpeg,
    )
    .unwrap();
    veri
}

#[test]
fn exif_yonu_uygulanir() {
    let jpeg = jpeg_yap(&image::GrayImage::new(1600, 1200));
    let boyut = |v: &[u8]| sayfa::goruntu_coz(v, None).unwrap().dimensions();
    assert_eq!(boyut(&jpeg), (1600, 1200));
    assert_eq!(boyut(&exif_yonu_ekle(&jpeg, 6)), (1200, 1600));
}

/// Tek sayfalık TIFF'lerden çok sayfalı TIFF kurar (dizinler ve konumlar kaydırılır).
fn cok_sayfali_tiff(sayfalar: &[image::GrayImage]) -> Vec<u8> {
    let mut cikti = b"II\x2a\0\0\0\0\0".to_vec();
    let mut baglanti = 4;
    for s in sayfalar {
        let (g, y) = s.dimensions();
        let veri_yeri = cikti.len() as u32;
        cikti.extend_from_slice(s.as_raw());
        if cikti.len() % 2 == 1 {
            cikti.push(0);
        }
        let dizin = cikti.len() as u32;
        cikti[baglanti..baglanti + 4].copy_from_slice(&dizin.to_le_bytes());
        // Genişlik, yükseklik, bit, sıkıştırma, siyah=0, konum, örnek, satır, boyut.
        let ogeler = [
            (256u16, g),
            (257, y),
            (258, 8),
            (259, 1),
            (262, 1),
            (273, veri_yeri),
            (277, 1),
            (278, y),
            (279, g * y),
        ];
        cikti.extend_from_slice(&(ogeler.len() as u16).to_le_bytes());
        for (etiket, deger) in ogeler {
            cikti.extend_from_slice(&etiket.to_le_bytes());
            cikti.extend_from_slice(&4u16.to_le_bytes());
            cikti.extend_from_slice(&1u32.to_le_bytes());
            cikti.extend_from_slice(&deger.to_le_bytes());
        }
        baglanti = cikti.len();
        cikti.extend_from_slice(&[0; 4]);
    }
    cikti
}

#[test]
fn cok_sayfali_tiff_sayfalari() {
    let sayfalar: Vec<_> = [10u8, 90, 200]
        .iter()
        .map(|&r| image::GrayImage::from_pixel(1000, 1001, image::Luma([r])))
        .collect();
    let veri = cok_sayfali_tiff(&sayfalar);
    let yerler = sayfa::tiff_sayfalari(&veri);
    assert_eq!(yerler.len(), 3);
    for (s, y) in sayfalar.iter().zip(yerler) {
        assert_eq!(&sayfa::goruntu_coz(&veri, Some(y)).unwrap(), s);
    }
    assert!(sayfa::tiff_sayfalari(&cok_sayfali_tiff(&sayfalar[..1])).is_empty());
    assert!(sayfa::tiff_sayfalari(b"II\x2a\0\x08\0\0\0").is_empty());
}

/// Ölçüm görüntüsü ve kurulu motor; yoksa `None`.
fn olcum_goruntusu(tmp: &Path, ad: &str) -> Option<(Ocr, image::GrayImage)> {
    let goruntuler = std::env::var("KATIP_OCR_DIZINI").ok()?;
    let ocr = turkce_dizinde_ocr(tmp)?;
    let gri = image::open(Path::new(&goruntuler).join(ad)).unwrap();
    Some((ocr, gri.to_luma8()))
}

/// Açık kitabın iki sayfası yan yana: önce sol, sonra sağ sayfa okunur.
#[test]
fn acik_kitap_iki_sayfa() {
    let tmp = tempfile::tempdir().unwrap();
    let (Some((ocr, sol)), Some((_, sag))) = (
        olcum_goruntusu(tmp.path(), "temiz_1.png"),
        olcum_goruntusu(tmp.path(), "temiz_2.png"),
    ) else {
        return;
    };
    let mut acik = image::GrayImage::from_pixel(
        sol.width() + sag.width(),
        sol.height().max(sag.height()),
        image::Luma([255]),
    );
    image::imageops::replace(&mut acik, &sol, 0, 0);
    image::imageops::replace(&mut acik, &sag, i64::from(sol.width()), 0);
    let yol = tmp.path().join("açık.png");
    png_yaz(&yol, &acik);
    let s = ocr.ice_aktar(&yol, &|_, _| {}).unwrap();
    assert!(s.html.contains("<p>— Şüphesiz.</p>"), "{}", s.html);
    let (a, b) = (
        s.html.find("Şüphesiz").unwrap(),
        s.html.find("Cüneyd'in intikamını").unwrap(),
    );
    assert!(a < b, "{}", s.html);
}

/// Yan kaydedilmiş (EXIF yönlü), çok sayfalı ve bozuk sayfalı görüntüler uçtan uca.
#[test]
fn zor_dosyalar_uctan_uca() {
    let tmp = tempfile::tempdir().unwrap();
    let Some((ocr, gri)) = olcum_goruntusu(tmp.path(), "temiz_1.png") else {
        return;
    };
    let oku = |ad: &str, veri: &[u8]| {
        let yol = tmp.path().join(ad);
        std::fs::write(&yol, veri).unwrap();
        ocr.ice_aktar(&yol, &|_, _| {}).unwrap()
    };
    let yan = image::imageops::rotate270(&gri);
    let s = oku("yan.jpg", &exif_yonu_ekle(&jpeg_yap(&yan), 6));
    assert!(s.html.contains("<p>— Şüphesiz.</p>"), "{}", s.html);

    let s = oku("iki.tif", &cok_sayfali_tiff(&[gri.clone(), gri.clone()]));
    assert_eq!(s.html.matches("— Şüphesiz.").count(), 2);
    assert!(s.not.unwrap().contains("okundu: 2 sayfa"));

    // İkinci sayfanın sıkıştırma türü bozuk: okunamaz, ötekiler okunur.
    let mut veri = cok_sayfali_tiff(&[gri.clone(), gri.clone(), gri.clone()]);
    let dizin = sayfa::tiff_sayfalari(&veri)[1] as usize;
    let sikistirma = dizin + 2 + 3 * 12 + 8;
    assert_eq!(veri[sikistirma], 1);
    veri[sikistirma] = 99;
    let s = oku("bozuk sayfalı.tif", &veri);
    assert_eq!(s.html.matches("— Şüphesiz.").count(), 2);
    let not = s.not.unwrap();
    assert!(not.contains("okundu: 2 sayfa") && not.ends_with("1 sayfa okunamadı (2)."));
    // Sayfaların hiçbiri okunamıyorsa hata.
    let yol = tmp.path().join("bozuk.png");
    std::fs::write(&yol, b"bozuk").unwrap();
    let hata = ocr.ice_aktar(&yol, &|_, _| {}).unwrap_err();
    assert!(hata.starts_with("görüntü okunamadı"), "{hata}");
}

/// Metinli PDF'in kısa sayfaları metin tanıma yolunda da kaybolmaz.
#[test]
fn kisa_metin_tanimada_korunur() {
    let tmp = tempfile::tempdir().unwrap();
    let Some(ocr) = turkce_dizinde_ocr(tmp.path()) else {
        return;
    };
    let uzun = "Buyuk kubbeli serin salon bugun daha sakin daha golgeliydi.";
    let yol = tmp.path().join("kısa.pdf");
    std::fs::write(
        &yol,
        crate::ice_aktar::metinli_pdf(&["Birinci Kitap.", uzun, "Son"]),
    )
    .unwrap();
    let s = ocr.ice_aktar(&yol, &|_, _| {}).unwrap();
    assert_eq!(
        s.html,
        format!("<p>Birinci Kitap.</p><p>{uzun}</p><p>Son</p>")
    );
    assert_eq!(s.duzeltme, 0);
}

// ---------------------------------------------------------------------------
// Ölçüm: KATIP_OCR_DIZINI (görüntüler: <tür>_<no>.png|jpg), KATIP_OCR_METIN (doğru
// metinler: <no>.txt), KATIP_OCR_MODEL. İsteğe bağlı KATIP_OCR_CIKTI: ham ve düzeltilmiş
// çıktıların yazılacağı dizin.
// ---------------------------------------------------------------------------

/// Puanlama betiğiyle aynı olağanlaştırma: tırnak/tire birliği, satır sonu tirelemesi,
/// boşluk tekleştirme.
fn olagan(s: &str) -> Vec<char> {
    let s = s
        .replace('\u{feff}', "")
        .replace(['’', '‘'], "'")
        .replace('–', "—");
    let mut c: Vec<char> = Vec::with_capacity(s.len());
    let harfler: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < harfler.len() {
        let h = harfler[i];
        if h == '-'
            && harfler.get(i + 1) == Some(&'\n')
            && harfler
                .get(i + 2)
                .is_some_and(|c| c.is_alphanumeric() || *c == '_')
        {
            i += 2;
            continue;
        }
        if h.is_whitespace() {
            if c.last().is_some_and(|l| *l != ' ') {
                c.push(' ');
            }
        } else {
            c.push(h);
        }
        i += 1;
    }
    while c.last() == Some(&' ') {
        c.pop();
    }
    c
}

/// Düzenleme uzaklığı ve (isteğe bağlı) hizalamada eşleşen `a` konumları.
fn uzaklik<T: PartialEq>(a: &[T], b: &[T], eslesen: Option<&mut Vec<bool>>) -> usize {
    let (n, m) = (a.len(), b.len());
    let mut d = vec![0u32; (n + 1) * (m + 1)];
    let ix = |i: usize, j: usize| i * (m + 1) + j;
    for i in 0..=n {
        d[ix(i, 0)] = i as u32;
    }
    for j in 0..=m {
        d[ix(0, j)] = j as u32;
    }
    for i in 1..=n {
        for j in 1..=m {
            let k = d[ix(i - 1, j - 1)] + u32::from(a[i - 1] != b[j - 1]);
            d[ix(i, j)] = k.min(d[ix(i - 1, j)] + 1).min(d[ix(i, j - 1)] + 1);
        }
    }
    if let Some(e) = eslesen {
        e.clear();
        e.resize(n, false);
        let (mut i, mut j) = (n, m);
        while i > 0 && j > 0 {
            if a[i - 1] == b[j - 1] && d[ix(i, j)] == d[ix(i - 1, j - 1)] {
                e[i - 1] = true;
                i -= 1;
                j -= 1;
            } else if d[ix(i, j)] == d[ix(i - 1, j - 1)] + 1 {
                i -= 1;
                j -= 1;
            } else if d[ix(i, j)] == d[ix(i - 1, j)] + 1 {
                i -= 1;
            } else {
                j -= 1;
            }
        }
    }
    d[ix(n, m)] as usize
}

#[derive(Default, Clone, Copy)]
struct Puan {
    cer: usize,
    harf: usize,
    wer: usize,
    sozcuk: usize,
    tr_dogru: usize,
    tr: usize,
}

impl Puan {
    fn ekle(&mut self, o: Puan) {
        self.cer += o.cer;
        self.harf += o.harf;
        self.wer += o.wer;
        self.sozcuk += o.sozcuk;
        self.tr_dogru += o.tr_dogru;
        self.tr += o.tr;
    }
    fn yazi(&self) -> String {
        format!(
            "CER %{:5.2}  WER %{:5.2}  Türkçe harf %{:5.1} ({}/{})",
            100.0 * self.cer as f64 / self.harf as f64,
            100.0 * self.wer as f64 / self.sozcuk as f64,
            100.0 * self.tr_dogru as f64 / self.tr as f64,
            self.tr_dogru,
            self.tr
        )
    }
}

fn puanla(dogru: &str, cikti: &str) -> Puan {
    let (r, h) = (olagan(dogru), olagan(cikti));
    let mut eslesen = Vec::new();
    let cer = uzaklik(&r, &h, Some(&mut eslesen));
    let rs: String = r.iter().collect();
    let hs: String = h.iter().collect();
    let (rw, hw): (Vec<&str>, Vec<&str>) = (rs.split(' ').collect(), hs.split(' ').collect());
    let tr_harfleri = "çğıİöşüÇĞÖŞÜâîûÂÎÛ";
    let tr: Vec<usize> = (0..r.len())
        .filter(|&i| tr_harfleri.contains(r[i]))
        .collect();
    Puan {
        cer,
        harf: r.len(),
        wer: uzaklik(&rw, &hw, None),
        sozcuk: rw.len(),
        tr_dogru: tr.iter().filter(|&&i| eslesen[i]).count(),
        tr: tr.len(),
    }
}

#[test]
fn olcum_puanlama_dogru() {
    let p = puanla("Dîvan'dan  ka-\nlem", "Divan'dan kalem");
    assert_eq!(
        (p.cer, p.harf, p.wer, p.sozcuk, p.tr_dogru, p.tr),
        (1, 15, 1, 2, 0, 1)
    );
}

#[test]
fn olcum() {
    let (Ok(goruntuler), Ok(metinler), Some(model)) = (
        std::env::var("KATIP_OCR_DIZINI"),
        std::env::var("KATIP_OCR_METIN"),
        model_dizini(),
    ) else {
        eprintln!("KATIP_OCR_DIZINI / KATIP_OCR_METIN yok, atlandı");
        return;
    };
    let cikti = std::env::var("KATIP_OCR_CIKTI").ok().map(PathBuf::from);
    if let Some(c) = &cikti {
        std::fs::create_dir_all(c.join("ham")).unwrap();
        std::fs::create_dir_all(c.join("duzeltilmis")).unwrap();
    }
    let model = std::fs::read(model.join(OCR_MODELI.ad)).unwrap();
    let api = tesseract_kur(&model).unwrap();
    let mut dosyalar: Vec<PathBuf> = std::fs::read_dir(&goruntuler)
        .unwrap()
        .map(|g| g.unwrap().path())
        .filter(|y| ice_aktar::GORUNTU_UZANTILARI.contains(&ice_aktar::uzanti(y).as_str()))
        .collect();
    dosyalar.sort();
    let mut turler: std::collections::BTreeMap<String, (Puan, Puan, f64, usize)> =
        Default::default();
    let mut toplam_duzeltme = 0;
    for yol in &dosyalar {
        let ad = ice_aktar::belge_adi(yol);
        let Some((tur, no)) = ad.rsplit_once('_') else {
            continue;
        };
        let Ok(dogru) = std::fs::read_to_string(Path::new(&metinler).join(format!("{no}.txt")))
        else {
            continue;
        };
        let bas = std::time::Instant::now();
        let gri = sayfa::goruntu_coz(&std::fs::read(yol).unwrap(), None).unwrap();
        let ham = sayfa_tani(&api, &gri).unwrap();
        let sure = bas.elapsed().as_secs_f64();
        let (duzeltilmis, n) = duzelt::duzelt(&ham);
        toplam_duzeltme += n;
        if let Some(c) = &cikti {
            std::fs::write(c.join("ham").join(format!("{ad}.txt")), &ham).unwrap();
            std::fs::write(
                c.join("duzeltilmis").join(format!("{ad}.txt")),
                &duzeltilmis,
            )
            .unwrap();
        }
        let (once, sonra) = (puanla(&dogru, &ham), puanla(&dogru, &duzeltilmis));
        eprintln!(
            "{ad:10} {sure:5.2} sn  {n:3} düzeltme  CER %{:5.2} → %{:5.2}",
            100.0 * once.cer as f64 / once.harf as f64,
            100.0 * sonra.cer as f64 / sonra.harf as f64
        );
        let t = turler.entry(tur.to_owned()).or_default();
        t.0.ekle(once);
        t.1.ekle(sonra);
        t.2 += sure;
        t.3 += 1;
    }
    assert!(!turler.is_empty(), "ölçüm görüntüsü bulunamadı");
    let (mut genel_once, mut genel_sonra) = (Puan::default(), Puan::default());
    eprintln!("\ntür       düzeltme  ölçüm");
    for (tur, (once, sonra, sure, adet)) in &turler {
        eprintln!("{tur:8}  önce      {}", once.yazi());
        eprintln!(
            "{tur:8}  sonra     {}   ({:.2} sn/sayfa)",
            sonra.yazi(),
            sure / *adet as f64
        );
        genel_once.ekle(*once);
        genel_sonra.ekle(*sonra);
    }
    eprintln!("TOPLAM    önce      {}", genel_once.yazi());
    eprintln!("TOPLAM    sonra     {}", genel_sonra.yazi());
    eprintln!("toplam düzeltme: {toplam_duzeltme}");
    // Düzeltme katmanı hata oranını kötüleştirmemeli.
    assert!(
        genel_sonra.cer <= genel_once.cer,
        "düzeltme CER'i kötüleştirdi: {} → {}",
        genel_once.cer,
        genel_sonra.cer
    );
}

/// Ölçüm görüntülerinden (JPEG'ler) görüntülü bir PDF kurar ve uçtan uca aktarır:
/// `belge_ice_aktar` metinsiz sayfaları bildirir, metin tanıma onları okur.
#[test]
fn taranmis_pdf_uctan_uca() {
    let tmp = tempfile::tempdir().unwrap();
    let Ok(goruntuler) = std::env::var("KATIP_OCR_DIZINI") else {
        eprintln!("KATIP_OCR_DIZINI yok, atlandı");
        return;
    };
    let Some(ocr) = turkce_dizinde_ocr(tmp.path()) else {
        return;
    };
    let jpegler: Vec<(Vec<u8>, u32, u32)> = ["tarama_1.jpg", "tarama_2.jpg"]
        .iter()
        .map(|ad| {
            let veri = std::fs::read(Path::new(&goruntuler).join(ad)).unwrap();
            let (g, y) = image::load_from_memory(&veri)
                .unwrap()
                .to_luma8()
                .dimensions();
            // Renkli JPEG'ler gri tonlamalı olarak yeniden kodlanır (PDF'te DeviceGray).
            let mut gri = Vec::new();
            image::load_from_memory(&veri)
                .unwrap()
                .to_luma8()
                .write_to(
                    &mut std::io::Cursor::new(&mut gri),
                    image::ImageFormat::Jpeg,
                )
                .unwrap();
            (gri, g, y)
        })
        .collect();
    let sayfalar: Vec<(&[u8], u32, u32)> = jpegler
        .iter()
        .map(|(v, g, y)| (v.as_slice(), *g, *y))
        .collect();
    let yol = tmp
        .path()
        .join("Bahadır Çağlayan")
        .join("Taranmış kitap.pdf");
    std::fs::write(&yol, crate::ice_aktar::goruntulu_pdf(&sayfalar)).unwrap();

    let duz = ice_aktar::ice_aktar(&yol).unwrap();
    assert_eq!(
        (duz.paragraf, duz.taranmis_sayfa, duz.html.as_str()),
        (0, 2, "")
    );

    let olaylar = Mutex::new(Vec::new());
    let bas = std::time::Instant::now();
    let s = ocr
        .ice_aktar(&yol, &|n, t| olaylar.lock().unwrap().push((n, t)))
        .unwrap();
    eprintln!(
        "2 sayfa {:.2} sn, {} paragraf, {} düzeltme, not: {:?}",
        bas.elapsed().as_secs_f64(),
        s.paragraf,
        s.duzeltme,
        s.not
    );
    assert_eq!(olaylar.into_inner().unwrap().last(), Some(&(2, 2)));
    assert_eq!(s.taranmis_sayfa, 2);
    // İkinci sayfa tek paragraftır ve birinci sayfanın son paragrafının devamıdır.
    assert!((10..=14).contains(&s.paragraf), "{}", s.html);
    assert!(s.html.contains("büyük babası Cüneyd'in"), "{}", s.html);
    // Sayfa sırası korunur: ilk sayfanın başı ikinci sayfanın metninden önce gelir.
    let ilk = s.html.find("Şüphesiz").unwrap();
    let ikinci = std::fs::read_to_string(
        Path::new(&std::env::var("KATIP_OCR_METIN").unwrap_or_default()).join("2.txt"),
    )
    .ok()
    .and_then(|m| {
        m.split_whitespace()
            .take(3)
            .map(str::to_owned)
            .reduce(|a, b| a + " " + &b)
    });
    if let Some(ikinci) = ikinci {
        let k = s.html.find(&ikinci).unwrap_or(usize::MAX);
        eprintln!("ikinci sayfanın başı ({ikinci}): {k}");
        assert!(k == usize::MAX || ilk < k);
    }
    assert!(s
        .not
        .as_deref()
        .unwrap()
        .starts_with("Metin tanıma (OCR) ile okundu: 2 sayfa"));
}
