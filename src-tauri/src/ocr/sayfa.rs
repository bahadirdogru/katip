//! Tanınacak sayfa görüntüsünü hazırlamak: görüntü dosyasını çözmek ve taranmış PDF
//! sayfasını gri tonlamalı görüntüye çizmek.

use std::borrow::Cow;
use std::io::Cursor;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

use hayro::hayro_interpret::font::GlyphRun;
use hayro::hayro_interpret::{
    interpret_page, BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image,
    ImageDrawProps, InterpreterCache, InterpreterSettings, SoftMask,
};
use hayro::hayro_syntax::{LoadPdfError, Pdf};
use hayro::kurbo::{Affine, BezPath, Rect};
use hayro::{render, PixmapSettings, RenderCache, RenderSettings};
use image::{DynamicImage, GrayImage, ImageDecoder, ImageReader};

use super::DPI;

/// Kısa kenarı bundan küçük görüntüler (~150 DPI ve altı taramalar) iki katına büyütülür.
pub(crate) const BUYUTME_SINIRI: u32 = 1000;
/// Çizilen sayfanın uzun kenarı en çok bu kadar piksel olur (dev sayfalara karşı).
const EN_BUYUK_KENAR: f32 = 7000.0;

/// Çözülen görüntünün bellekteki üst sınırı.
const EN_BUYUK_GORUNTU: u64 = 512 << 20;
/// Bir TIFF'te bundan çok sayfaya bakılmaz.
const EN_COK_TIFF_SAYFASI: usize = 5000;

/// Çok sayfalı TIFF'te her sayfanın dizin (IFD) konumu; öteki biçimlerde ve tek sayfada boş.
pub(crate) fn tiff_sayfalari(veri: &[u8]) -> Vec<u64> {
    let mut yerler = Vec::new();
    let Some(t) = Tiff::ac(veri) else {
        return yerler;
    };
    let mut gorulen = Vec::new();
    let mut yer = t.sayi(t.ilk_yeri, t.yer_boyu);
    while let Some(y) = yer.filter(|y| *y != 0 && !gorulen.contains(y)) {
        gorulen.push(y);
        let Some((sonraki, kucuk_resim)) = t.dizin(y) else {
            break;
        };
        if !kucuk_resim {
            yerler.push(y);
        }
        if gorulen.len() >= EN_COK_TIFF_SAYFASI {
            break;
        }
        yer = sonraki;
    }
    if yerler.len() < 2 {
        yerler.clear();
    }
    yerler
}

/// TIFF'in sayfa zincirini dolaşmaya yetecek kadar başlık bilgisi (klasik ve BigTIFF).
struct Tiff<'a> {
    veri: &'a [u8],
    kucuk_uclu: bool,
    /// Konum alanlarının boyu (klasik 4, BigTIFF 8)
    yer_boyu: usize,
    /// İlk dizin konumunun yazıldığı yer
    ilk_yeri: u64,
}

impl<'a> Tiff<'a> {
    fn ac(veri: &'a [u8]) -> Option<Self> {
        let (kucuk_uclu, buyuk) = match veri.get(..4)? {
            [b'I', b'I', 42, 0] => (true, false),
            [b'M', b'M', 0, 42] => (false, false),
            [b'I', b'I', 43, 0] => (true, true),
            [b'M', b'M', 0, 43] => (false, true),
            _ => return None,
        };
        let (yer_boyu, ilk_yeri) = if buyuk { (8, 8) } else { (4, 4) };
        Some(Self {
            veri,
            kucuk_uclu,
            yer_boyu,
            ilk_yeri,
        })
    }

    /// `yer`deki `boy` baytlık işaretsiz sayı.
    fn sayi(&self, yer: u64, boy: usize) -> Option<u64> {
        let bas = usize::try_from(yer).ok()?;
        let b = self.veri.get(bas..bas.checked_add(boy)?)?;
        let ekle = |t: u64, b: &u8| (t << 8) | u64::from(*b);
        Some(if self.kucuk_uclu {
            b.iter().rev().fold(0, ekle)
        } else {
            b.iter().fold(0, ekle)
        })
    }

    /// Dizinin ardılı ve sayfa olmayan (küçük resim ya da maske) bir görüntü olup olmadığı.
    fn dizin(&self, yer: u64) -> Option<(Option<u64>, bool)> {
        let (sayi_boyu, oge_boyu, deger) = if self.yer_boyu == 8 {
            (8, 20, 12)
        } else {
            (2, 12, 8)
        };
        let adet = self.sayi(yer, sayi_boyu)?;
        let ogeler = yer.checked_add(sayi_boyu as u64)?;
        let son = ogeler.checked_add(adet.checked_mul(oge_boyu)?)?;
        // NewSubfileType (254): 1 küçültülmüş görüntü, 4 saydamlık maskesi. En küçük
        // etiketlerdendir; dizin sıralıdır.
        let mut kucuk_resim = false;
        for i in 0..adet.min(8) {
            let oge = ogeler + i * oge_boyu;
            if self.sayi(oge, 2)? == 254 {
                kucuk_resim = self.sayi(oge + deger, 4)? & 0b101 != 0;
            }
        }
        Some((self.sayi(son, self.yer_boyu), kucuk_resim))
    }

    /// `yer`deki dizini ilk sayfa yapan kopya: görüntü çözücü yalnız ilk sayfayı okur.
    fn ilk_sayfa_yap(&self, yer: u64) -> Vec<u8> {
        let mut veri = self.veri.to_vec();
        let ilk = self.ilk_yeri as usize;
        if let Some(hedef) = veri.get_mut(ilk..ilk + self.yer_boyu) {
            hedef.copy_from_slice(&yer.to_be_bytes()[8 - self.yer_boyu..]);
            if self.kucuk_uclu {
                hedef.reverse();
            }
        }
        veri
    }
}

/// Görüntü dosyasını (çok sayfalı TIFF'te `yer`deki sayfayı) çözüp gri tonlamaya çevirir;
/// EXIF yönünü uygular, küçükse büyütür.
pub(crate) fn goruntu_coz(veri: &[u8], yer: Option<u64>) -> Result<GrayImage, String> {
    let veri = match yer.and_then(|y| Some((Tiff::ac(veri)?, y))) {
        Some((t, y)) => Cow::Owned(t.ilk_sayfa_yap(y)),
        None => Cow::Borrowed(veri),
    };
    let hata = |e: &dyn std::fmt::Display| format!("görüntü okunamadı: {e}");
    let mut cozucu = ImageReader::new(Cursor::new(veri.as_ref()))
        .with_guessed_format()
        .map_err(|e| hata(&e))?
        .into_decoder()
        .map_err(|e| hata(&e))?;
    if cozucu.total_bytes() > EN_BUYUK_GORUNTU {
        return Err("Görüntü çok büyük.".into());
    }
    // Telefonla çekilen fotoğraflar yan kaydedilip EXIF yönüyle düzeltilir.
    let yon = cozucu.orientation();
    let mut goruntu = DynamicImage::from_decoder(cozucu).map_err(|e| hata(&e))?;
    if let Ok(yon) = yon {
        goruntu.apply_orientation(yon);
    }
    Ok(hazirla(griye_cevir(goruntu)))
}

/// Gri tonlamaya çevirir; saydam yerler beyaz zemin sayılır.
fn griye_cevir(goruntu: DynamicImage) -> GrayImage {
    if !goruntu.color().has_alpha() {
        return goruntu.into_luma8();
    }
    let ga = goruntu.into_luma_alpha8();
    GrayImage::from_fn(ga.width(), ga.height(), |x, y| {
        let [l, a] = ga.get_pixel(x, y).0.map(u32::from);
        image::Luma([((l * a + 255 * (255 - a) + 127) / 255) as u8])
    })
}

/// Düşük çözünürlüklü taramaları büyütür (Tesseract ~300 DPI'da en iyi sonucu verir).
pub(crate) fn hazirla(gri: GrayImage) -> GrayImage {
    let (g, y) = gri.dimensions();
    if g.min(y) >= BUYUTME_SINIRI || g == 0 || y == 0 {
        return gri;
    }
    image::imageops::resize(&gri, g * 2, y * 2, image::imageops::FilterType::CatmullRom)
}

fn pdf_ac(veri: Arc<Vec<u8>>) -> Result<Pdf, String> {
    match catch_unwind(AssertUnwindSafe(|| Pdf::new(veri))) {
        Ok(Ok(pdf)) => Ok(pdf),
        Ok(Err(LoadPdfError::Decryption(_))) => Err(crate::ice_aktar::PDF_PAROLALI.into()),
        Ok(Err(_)) | Err(_) => {
            Err("PDF okunamadı (dosya bozuk ya da desteklenmeyen bir yapıda).".into())
        }
    }
}

pub(crate) fn pdf_sayfa_sayisi(veri: &Arc<Vec<u8>>) -> Result<usize, String> {
    let pdf = pdf_ac(veri.clone())?;
    catch_unwind(AssertUnwindSafe(|| pdf.pages().len()))
        .map_err(|_| "PDF sayfaları okunamadı.".to_owned())
}

/// Sayfada çizilenlerin dökümü (hiçbir şey çizmez).
#[derive(Default)]
struct Dokum {
    goruntu: usize,
    /// Çizgi ve dolgu yollarının toplam öğe sayısı
    yol: usize,
    harf: usize,
}

impl<'a> Device<'a> for Dokum {
    fn draw_path(&mut self, yol: &BezPath, _: DrawProps<'a>, _: &DrawMode) {
        self.yol += yol.elements().len();
    }
    fn push_clip_path(&mut self, _: &ClipPath) {}
    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }
    fn draw_glyph_run(&mut self, harfler: &GlyphRun<'_, 'a>, _: DrawProps<'a>, _: &DrawMode) {
        self.harf += harfler.glyphs().len();
    }
    fn draw_image(&mut self, _: Image<'a, '_>, _: ImageDrawProps<'a>) {
        self.goruntu += 1;
    }
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}
}

/// Bu kadar yol öğesi olan metinsiz sayfada yazı çizim olarak bulunabilir (çizgi ve
/// çerçeveler bunun altında kalır).
const YOL_SINIRI: usize = 100;

/// Metni çok az olan sayfalardan (`(sayfa, boşluk dışı karakter sayısı)`) hangileri metin
/// tanıma gerektirir: görüntü, yoğun çizim ya da metne çevrilemeyen yazı içerenler. Boş
/// sayfalar ve yalnızca bölüm adı olan sayfalar gerektirmez. İncelenemeyen sayfa
/// taranmış sayılır.
pub(crate) fn taranmis_sayfalar(
    veri: &Arc<Vec<u8>>,
    sayfalar: &[(usize, usize)],
) -> Vec<(usize, bool)> {
    if sayfalar.is_empty() {
        return Vec::new();
    }
    let pdf = pdf_ac(veri.clone()).ok();
    sayfalar
        .iter()
        .map(|&(no, karakter)| {
            let dokum = pdf.as_ref().and_then(|pdf| sayfa_dokumu(pdf, no));
            let taranmis = dokum
                .is_none_or(|d| d.goruntu > 0 || d.yol >= YOL_SINIRI || d.harf > karakter * 3 + 10);
            (no, taranmis)
        })
        .collect()
}

fn sayfa_dokumu(pdf: &Pdf, no: usize) -> Option<Dokum> {
    catch_unwind(AssertUnwindSafe(|| {
        let sayfa = pdf.pages().get(no)?;
        let (g, y) = sayfa.render_dimensions();
        let onbellek = InterpreterCache::new();
        let mut baglam = Context::new(
            Affine::IDENTITY,
            Rect::new(0.0, 0.0, f64::from(g), f64::from(y)),
            &onbellek,
            sayfa.xref(),
            InterpreterSettings::default(),
        );
        let mut dokum = Dokum::default();
        interpret_page(sayfa, &mut baglam, &mut dokum);
        Some(dokum)
    }))
    .ok()
    .flatten()
}

/// Bir iş parçacığının PDF'i (hayro'nun önbellekleri iş parçacıkları arasında paylaşılmaz).
pub(crate) struct PdfCizici {
    pdf: Pdf,
}

impl PdfCizici {
    pub(crate) fn ac(veri: Arc<Vec<u8>>) -> Result<Self, String> {
        Ok(Self { pdf: pdf_ac(veri)? })
    }

    /// `no`. sayfayı (0'dan) ~300 DPI gri tonlamalı görüntüye çizer.
    pub(crate) fn ciz(&mut self, no: usize) -> Result<GrayImage, String> {
        let pdf = &self.pdf;
        let sonuc = catch_unwind(AssertUnwindSafe(|| {
            let sayfa = pdf.pages().get(no)?;
            let (g, y) = sayfa.render_dimensions();
            let mut olcek = f32::from(DPI) / 72.0;
            let uzun = g.max(y) * olcek;
            if uzun > EN_BUYUK_KENAR {
                olcek *= EN_BUYUK_KENAR / uzun;
            }
            if g * olcek < 1.0 || y * olcek < 1.0 {
                return None;
            }
            let onbellek = RenderCache::new();
            let resim = render(
                sayfa,
                &onbellek,
                &InterpreterSettings::default(),
                &RenderSettings::default(),
                &PixmapSettings {
                    x_scale: olcek,
                    y_scale: olcek,
                    bg_color: hayro::vello_cpu::color::palette::css::WHITE,
                },
            );
            let (g, y) = (u32::from(resim.width()), u32::from(resim.height()));
            let gri: Vec<u8> = resim
                .data_as_u8_slice()
                .as_chunks::<4>()
                .0
                .iter()
                .map(|p| {
                    // Beyaz zemin üzerine çizildiği için saydamlık yoktur.
                    ((u32::from(p[0]) * 299 + u32::from(p[1]) * 587 + u32::from(p[2]) * 114) / 1000)
                        as u8
                })
                .collect();
            GrayImage::from_raw(g, y, gri)
        }));
        match sonuc {
            Ok(Some(gri)) => Ok(gri),
            Ok(None) => Err(format!("PDF'in {}. sayfası çizilemedi.", no + 1)),
            Err(_) => Err(format!(
                "PDF'in {}. sayfası çizilemedi (sayfa bozuk ya da desteklenmeyen bir yapıda).",
                no + 1
            )),
        }
    }
}
