//! Salt okunur sorgu API'si. Tüm sonuç türleri `serde` ile camelCase JSON'a
//! serileşir; Tauri komutlarından olduğu gibi döndürülebilir.
//!
//! [`Sozluk`] tek bir SQLite bağlantısı tutar; `Send`'dir ama `Sync` değildir,
//! paylaşılan durumda `Mutex<Sozluk>` içinde tutulmalıdır.

use crate::derle::{Ornek, Sayim};
use crate::metin::{belirtecler, duzle_anahtar, normalle};
use crate::sema::{maskeden, Cinsiyet, IliskiTipi, Kaynak, OzelAdTuru, SozTipi, Tur, SEMA_SURUMU};
use crate::Hata;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use serde::Serialize;
use std::path::Path;

/// `ara` sonucunda madde başına listelenen en çok deyim/atasözü/bileşik sayısı.
const SOZ_SINIRI: usize = 60;
const BIRLESIK_SINIRI: usize = 80;

/// Sorgunun maddeyle nasıl eşleştiği.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Eslesme {
    /// Normalleştirilmiş biçim birebir tuttu.
    Tam,
    /// Yalnızca ASCII'ye katlanmış biçim tuttu (ör. "kagit" → "kâğıt").
    Duz,
    /// Sorgu çekimli bir biçimdi, köküne yönlendirildi (ör. "gözler" → "göz").
    Cekim,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tanim {
    /// Madde içi anlam numarası (1'den başlar).
    pub no: u32,
    pub metin: String,
    pub etiketler: Vec<String>,
    /// Örnek cümleler; varsa alıntı yazarıyla.
    pub ornekler: Vec<Ornek>,
    /// Örnek cümlelerin geldiği kaynağın kodu.
    pub ornek_kaynagi: Option<String>,
    /// Bu tanımı veren kaynakların kodları, öncelik sırasıyla.
    pub kaynaklar: Vec<String>,
    /// Yalnızca bu anlamdaki eş anlamlılar: aynı tanımı aynı türde paylaşan
    /// sözcükler (KeNet eş anlam kümesi ya da yerel sözlük). En çok 12.
    pub es_anlamlilar: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TurGrubu {
    pub tur: Tur,
    /// Türün Türkçe adı ("ad", "sıfat"...).
    pub tur_adi: String,
    pub tanimlar: Vec<Tanim>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Iliskili {
    pub kelime: String,
    pub kaynaklar: Vec<String>,
    pub siklik_sirasi: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SozAnlami {
    pub metin: String,
    pub ornek: Option<String>,
    pub kaynaklar: Vec<String>,
}

/// Deyim ya da atasözü.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Soz {
    pub id: i64,
    pub tip: SozTipi,
    pub metin: String,
    pub anlamlar: Vec<SozAnlami>,
    pub kaynaklar: Vec<String>,
}

/// Bir madde başının tüm bilgisi.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Girdi {
    pub kelime: String,
    pub eslesme: Eslesme,
    /// Birleşik sıklık sırası (1 = en sık); bilinmiyorsa `null`.
    pub siklik_sirasi: Option<u32>,
    /// Köken bilgisi (ör. "Arapça uʿcūbe") ve onu veren kaynağın kodu.
    pub koken: Option<String>,
    /// Söyleyiş (ör. "acu:be").
    pub telaffuz: Option<String>,
    pub koken_kaynagi: Option<String>,
    /// Yazım listesindeki kaydı (varsa).
    pub yazim: Option<Yazim>,
    pub turler: Vec<TurGrubu>,
    pub es_anlamlilar: Vec<Iliskili>,
    pub zit_anlamlilar: Vec<Iliskili>,
    /// Sözcüğü içeren deyimler (en çok 60; toplamı `deyimSayisi`).
    pub deyimler: Vec<Soz>,
    pub deyim_sayisi: u32,
    pub atasozleri: Vec<Soz>,
    pub atasozu_sayisi: u32,
    /// Kaynakların bu madde altında listelediği birleşikler ve bu sözcükle
    /// başlayan çok sözcüklü madde başları ("göz atmak"...). En çok 80.
    pub birlesikler: Vec<String>,
    /// Aksansız yazımı aynı olan başka madde başları ("kar" için "kâr").
    pub benzer_yazilanlar: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KaynakKaydi {
    pub id: u8,
    pub kod: String,
    pub ad: String,
    pub url: String,
    pub lisans: String,
    pub lisans_url: String,
    pub atif: String,
    pub notlar: String,
    pub tarih: Option<String>,
    pub sha256: Option<String>,
    /// Bu derlemeye katıldı mı?
    pub dahil: bool,
    /// Bu kaynağın bitmiş veritabanındaki kayıt sayıları.
    pub sayim: Sayim,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Istatistik {
    pub sema_surumu: u32,
    /// `kelime` tablosundaki satır sayısı (madde başları + yalnızca ilişkide geçenler).
    pub kelime: u32,
    /// Tekil tanım metni sayısı.
    pub anlam_metni: u32,
    #[serde(flatten)]
    pub sayim: Sayim,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SiklikOlcumu {
    pub sira: u32,
    pub adet: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Siklik {
    pub kelime: String,
    /// Birleşik sıra: iki derlemdeki sıraların küçüğü.
    pub sira: u32,
    /// DerlemTR 2016 (yazılı derlem, ilk 10.000).
    pub derlem: Option<SiklikOlcumu>,
    /// FrequencyWords / OpenSubtitles 2018 (alt yazı derlemi, ilk 50.000).
    pub altyazi: Option<SiklikOlcumu>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Duzeltme {
    pub yanlis: String,
    pub dogru: String,
    pub aciklama: Option<String>,
    pub kaynak: String,
}

/// Yazım listesi kaydı.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Yazim {
    pub kelime: String,
    /// Ek ipucu: sözcük ek aldığında son sesin nasıl değiştiği (ör. "-ğı").
    pub ek: Option<String>,
    pub kaynaklar: Vec<String>,
}

/// Özel ad (kişi ya da yer adı).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OzelAd {
    pub ad: String,
    pub tur: OzelAdTuru,
    pub cinsiyet: Option<Cinsiyet>,
    pub koken: Option<String>,
    pub soyleyis: Option<String>,
    pub anlam: Option<String>,
    pub kaynaklar: Vec<String>,
}

/// Bulmaca sorusu ve yanıt(lar)ı.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bulmaca {
    pub soru: String,
    pub cevap: String,
    pub kaynaklar: Vec<String>,
}

/// Açık, salt okunur sözlük veritabanı.
pub struct Sozluk {
    conn: Connection,
    kaynaklar: Vec<KaynakKaydi>,
}

fn kodlar(maske: u32) -> Vec<String> {
    maskeden(maske).into_iter().map(|k| k.kod().to_string()).collect()
}

/// `[onek, ust)` aralığı: `onek` ile başlayan tüm dizgiler.
fn onek_ust_siniri(onek: &str) -> String {
    format!("{onek}\u{10FFFF}")
}

impl Sozluk {
    /// Veritabanını salt okunur açar ve şema sürümünü doğrular.
    pub fn ac(yol: impl AsRef<Path>) -> Result<Self, Hata> {
        let conn = Connection::open_with_flags(
            yol,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        let surum: Option<String> = conn
            .query_row("SELECT deger FROM meta WHERE anahtar = 'sema_surumu'", [], |r| r.get(0))
            .optional()
            .unwrap_or(None);
        if surum.as_deref() != Some(SEMA_SURUMU.to_string().as_str()) {
            return Err(Hata::UyumsuzSema { beklenen: SEMA_SURUMU, bulunan: surum });
        }
        let kaynaklar = {
            let mut st = conn.prepare(
                "SELECT id,kod,ad,url,lisans,lisans_url,atif,notlar,tarih,sha256,
                        madde,tanim,es_anlam,zit_anlam,deyim,atasozu,cekim,siklik,etkisiz,yanlis,
                        yazim,ozel_ad,bulmaca,birlesik,koken,dahil
                 FROM kaynak ORDER BY id",
            )?;
            let v = st
                .query_map([], |r| {
                    Ok(KaynakKaydi {
                        id: r.get(0)?,
                        kod: r.get(1)?,
                        ad: r.get(2)?,
                        url: r.get(3)?,
                        lisans: r.get(4)?,
                        lisans_url: r.get(5)?,
                        atif: r.get(6)?,
                        notlar: r.get(7)?,
                        tarih: r.get(8)?,
                        sha256: r.get(9)?,
                        dahil: r.get(25)?,
                        sayim: Sayim {
                            madde: r.get(10)?,
                            tanim: r.get(11)?,
                            es_anlam: r.get(12)?,
                            zit_anlam: r.get(13)?,
                            deyim: r.get(14)?,
                            atasozu: r.get(15)?,
                            cekim: r.get(16)?,
                            siklik: r.get(17)?,
                            etkisiz: r.get(18)?,
                            yanlis: r.get(19)?,
                            yazim: r.get(20)?,
                            ozel_ad: r.get(21)?,
                            bulmaca: r.get(22)?,
                            birlesik: r.get(23)?,
                            koken: r.get(24)?,
                        },
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            v
        };
        Ok(Sozluk { conn, kaynaklar })
    }

    /// Sorguyu bir `kelime` satırına çözer: tam eşleşme → çekimli biçim → katlanmış eşleşme.
    fn kelime_bul(&self, sorgu: &str) -> Result<Option<(i64, Eslesme)>, Hata> {
        let anahtar = normalle(sorgu);
        if anahtar.is_empty() {
            return Ok(None);
        }
        let duz = duzle_anahtar(&anahtar);
        let mut st = self.conn.prepare_cached(
            "SELECT k.id, k.anahtar FROM kelime k WHERE k.duz = ?1
             ORDER BY (k.bayrak & 1) DESC, k.bayrak DESC, k.sira IS NULL, k.sira, k.anahtar",
        )?;
        let adaylar: Vec<(i64, String)> =
            st.query_map([&duz], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
        if let Some((id, _)) = adaylar.iter().find(|(_, a)| *a == anahtar) {
            return Ok(Some((*id, Eslesme::Tam)));
        }
        let kok: Option<i64> = self
            .conn
            .prepare_cached(
                "SELECT c.kelime_id FROM cekim c JOIN kelime k ON k.id = c.kelime_id
                 WHERE c.bicim = ?1 ORDER BY k.sira IS NULL, k.sira, k.anahtar LIMIT 1",
            )?
            .query_row([&anahtar], |r| r.get(0))
            .optional()?;
        if let Some(id) = kok {
            return Ok(Some((id, Eslesme::Cekim)));
        }
        Ok(adaylar.first().map(|(id, _)| (*id, Eslesme::Duz)))
    }

    fn soz_yukle(&self, id: i64) -> Result<Option<Soz>, Hata> {
        let bas: Option<(i64, String, u32)> = self
            .conn
            .prepare_cached("SELECT tip, metin, kaynak FROM soz WHERE id = ?1")?
            .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .optional()?;
        let Some((tip, metin, kaynak)) = bas else {
            return Ok(None);
        };
        let mut st = self
            .conn
            .prepare_cached("SELECT metin, ornek, kaynak FROM soz_anlam WHERE soz_id = ?1 ORDER BY sira")?;
        let anlamlar = st
            .query_map([id], |r| {
                Ok(SozAnlami { metin: r.get(0)?, ornek: r.get(1)?, kaynaklar: kodlar(r.get(2)?) })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some(Soz { id, tip: SozTipi::koddan(tip), metin, anlamlar, kaynaklar: kodlar(kaynak) }))
    }

    fn sozleri_yukle(&self, idler: Vec<i64>) -> Result<Vec<Soz>, Hata> {
        let mut v = Vec::with_capacity(idler.len());
        for id in idler {
            if let Some(s) = self.soz_yukle(id)? {
                v.push(s);
            }
        }
        Ok(v)
    }

    fn iliskililer(&self, id: i64, tip: IliskiTipi) -> Result<Vec<Iliskili>, Hata> {
        let mut st = self.conn.prepare_cached(
            "SELECT coalesce(k.yazim, k.anahtar), k.sira, i.kaynak FROM iliski i JOIN kelime k ON k.id = i.b
              WHERE i.a = ?1 AND i.tip = ?2
             UNION ALL
             SELECT coalesce(k.yazim, k.anahtar), k.sira, i.kaynak FROM iliski i JOIN kelime k ON k.id = i.a
              WHERE i.b = ?1 AND i.tip = ?2",
        )?;
        let mut v: Vec<(String, Option<u32>, u32)> = st
            .query_map(params![id, tip as u8], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<Result<_, _>>()?;
        // Önce birden çok kaynağın doğruladıkları, sonra sık kullanılanlar, sonra kaynak önceliği.
        v.sort_by(|a, b| {
            (std::cmp::Reverse(a.2.count_ones()), a.1.unwrap_or(u32::MAX), a.2.trailing_zeros(), &a.0).cmp(&(
                std::cmp::Reverse(b.2.count_ones()),
                b.1.unwrap_or(u32::MAX),
                b.2.trailing_zeros(),
                &b.0,
            ))
        });
        Ok(v
            .into_iter()
            .map(|(kelime, siklik_sirasi, m)| Iliskili { kelime, kaynaklar: kodlar(m), siklik_sirasi })
            .collect())
    }

    fn kelimenin_sozleri(&self, id: i64, tip: SozTipi) -> Result<(Vec<Soz>, u32), Hata> {
        let toplam: u32 = self
            .conn
            .prepare_cached(
                "SELECT count(*) FROM soz_kelime sk JOIN soz s ON s.id = sk.soz_id WHERE sk.kelime_id = ?1 AND s.tip = ?2",
            )?
            .query_row(params![id, tip as u8], |r| r.get(0))?;
        let mut st = self.conn.prepare_cached(
            "SELECT s.id FROM soz_kelime sk JOIN soz s ON s.id = sk.soz_id
             WHERE sk.kelime_id = ?1 AND s.tip = ?2
             ORDER BY NOT EXISTS(SELECT 1 FROM soz_anlam a WHERE a.soz_id = s.id), length(s.metin), s.metin
             LIMIT ?3",
        )?;
        let idler: Vec<i64> =
            st.query_map(params![id, tip as u8, SOZ_SINIRI as i64], |r| r.get(0))?.collect::<Result<_, _>>()?;
        Ok((self.sozleri_yukle(idler)?, toplam))
    }

    /// Madde başını arar. Büyük/küçük harf ve aksan duyarsızdır; çekimli
    /// biçimler bilinen köklerine yönlendirilir. Bulunamazsa `None`.
    pub fn ara(&self, kelime: &str) -> Result<Option<Girdi>, Hata> {
        let Some((id, eslesme)) = self.kelime_bul(kelime)? else {
            return Ok(None);
        };
        let (anahtar, duz, yazim, sira): (String, String, Option<String>, Option<u32>) = self
            .conn
            .prepare_cached("SELECT anahtar, duz, yazim, sira FROM kelime WHERE id = ?1")?
            .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;

        let mut turler: Vec<TurGrubu> = Vec::new();
        {
            let mut st = self.conn.prepare_cached(
                "SELECT t.tur, t.sira, a.metin, t.kaynak, t.etiket, t.ornek, t.ornek_kaynak, t.anlam_id
                 FROM tanim t JOIN anlam a ON a.id = t.anlam_id WHERE t.kelime_id = ?1 ORDER BY t.tur, t.sira",
            )?;
            // Eş anlam kümesi bilgisi taşıyan kaynaklar: tanım metnini paylaşmak yalnızca
            // bunlarda "aynı anlam" demektir (Vikisözlük'te "Bir soyadı" gibi ortak metinler olur).
            let kume_maskesi = Kaynak::Katip.bit() | Kaynak::Kenet.bit();
            let mut es = self.conn.prepare_cached(
                "SELECT coalesce(k.yazim, k.anahtar) FROM tanim t JOIN kelime k ON k.id = t.kelime_id
                 WHERE t.anlam_id = ?1 AND t.tur = ?2 AND t.kelime_id <> ?3 AND t.kaynak & ?4
                 ORDER BY k.sira IS NULL, k.sira, k.anahtar LIMIT 12",
            )?;
            let mut rows = st.query([id])?;
            while let Some(r) = rows.next()? {
                let tur = Tur::koddan(r.get(0)?);
                let etiket: Option<String> = r.get(4)?;
                let ornek: Option<String> = r.get(5)?;
                let ornek_kaynak: Option<u8> = r.get(6)?;
                let maske: u32 = r.get(3)?;
                let es_anlamlilar: Vec<String> = if maske & kume_maskesi != 0 {
                    es.query_map(params![r.get::<_, i64>(7)?, tur as u8, id, kume_maskesi], |x| x.get(0))?
                        .collect::<Result<_, _>>()?
                } else {
                    Vec::new()
                };
                let tanim = Tanim {
                    no: r.get(1)?,
                    metin: r.get(2)?,
                    kaynaklar: kodlar(maske),
                    es_anlamlilar,
                    etiketler: etiket.map(|e| e.split(", ").map(str::to_string).collect()).unwrap_or_default(),
                    ornekler: ornek
                        .map(|o| {
                            o.lines()
                                .map(|satir| match satir.split_once('\t') {
                                    Some((metin, yazar)) => Ornek { metin: metin.to_string(), yazar: Some(yazar.to_string()) },
                                    None => Ornek { metin: satir.to_string(), yazar: None },
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                    ornek_kaynagi: ornek_kaynak
                        .and_then(|i| Kaynak::HEPSI.get(i as usize))
                        .map(|k| k.kod().to_string()),
                };
                match turler.last_mut() {
                    Some(g) if g.tur == tur => g.tanimlar.push(tanim),
                    _ => turler.push(TurGrubu { tur, tur_adi: tur.ad().to_string(), tanimlar: vec![tanim] }),
                }
            }
        }

        let (deyimler, deyim_sayisi) = self.kelimenin_sozleri(id, SozTipi::Deyim)?;
        let (atasozleri, atasozu_sayisi) = self.kelimenin_sozleri(id, SozTipi::Atasozu)?;

        let birlesikler: Vec<String> = self
            .conn
            .prepare_cached(
                "SELECT ad FROM (
                   SELECT coalesce(k.yazim, k.anahtar) AS ad, k.sira AS sira, k.duz AS duz
                     FROM birlesik b JOIN kelime k ON k.id = b.hedef_id WHERE b.kelime_id = ?4
                   UNION
                   SELECT coalesce(k.yazim, k.anahtar), k.sira, k.duz FROM kelime k
                    WHERE k.duz >= ?1 AND k.duz < ?2 AND k.bayrak <> 0)
                 ORDER BY sira IS NULL, sira, duz LIMIT ?3",
            )?
            .query_map(params![format!("{duz} "), format!("{duz}!"), BIRLESIK_SINIRI as i64, id], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        let ek: Option<(Option<String>, Option<String>, u32)> = self
            .conn
            .prepare_cached("SELECT koken, telaffuz, kaynak FROM kelime_ek WHERE kelime_id = ?1")?
            .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .optional()?;
        let (koken, telaffuz, koken_kaynagi) = match ek {
            Some((k, t, m)) => (k, t, kodlar(m).into_iter().next()),
            None => (None, None, None),
        };
        let benzer_yazilanlar: Vec<String> = self
            .conn
            .prepare_cached(
                "SELECT coalesce(k.yazim, k.anahtar) FROM kelime k
                 WHERE k.duz = ?1 AND k.id <> ?2 AND (k.bayrak & 1)
                 ORDER BY k.anahtar",
            )?
            .query_map(params![duz, id], |r| r.get(0))?
            .collect::<Result<_, _>>()?;

        Ok(Some(Girdi {
            yazim: self.yazim_kaydi(id)?,
            kelime: yazim.unwrap_or(anahtar),
            eslesme,
            siklik_sirasi: sira,
            koken,
            telaffuz,
            koken_kaynagi,
            turler,
            es_anlamlilar: self.iliskililer(id, IliskiTipi::EsAnlam)?,
            zit_anlamlilar: self.iliskililer(id, IliskiTipi::ZitAnlam)?,
            deyimler,
            deyim_sayisi,
            atasozleri,
            atasozu_sayisi,
            birlesikler,
            benzer_yazilanlar,
        }))
    }

    /// Ön eke göre madde başı önerir: tanımı olanlar ve yazım listesindekiler
    /// (aksan duyarsız). Önce tanımı olanlar, sonra yalnızca yazım listesinde
    /// bulunanlar; her öbekte sık kullanılanlar önce gelir.
    pub fn onerile(&self, onek: &str, limit: usize) -> Result<Vec<String>, Hata> {
        let duz = duzle_anahtar(&normalle(onek));
        if duz.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let mut st = self.conn.prepare_cached(
            "SELECT coalesce(k.yazim, k.anahtar) FROM kelime k WHERE k.duz >= ?1 AND k.duz < ?2
               AND k.bayrak <> 0
             ORDER BY (k.bayrak & 1) DESC, k.sira IS NULL, k.sira, length(k.duz), k.duz, k.anahtar LIMIT ?3",
        )?;
        let v = st
            .query_map(params![duz, onek_ust_siniri(&duz), limit as i64], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(v)
    }

    /// Sözcüğün eş anlamlıları (kaynaklarıyla). Sözcük bilinmiyorsa boş liste.
    pub fn es_anlamlilar(&self, kelime: &str) -> Result<Vec<Iliskili>, Hata> {
        match self.kelime_bul(kelime)? {
            Some((id, _)) => self.iliskililer(id, IliskiTipi::EsAnlam),
            None => Ok(Vec::new()),
        }
    }

    /// Sözcüğün zıt anlamlıları (kaynaklarıyla).
    pub fn zit_anlamlilar(&self, kelime: &str) -> Result<Vec<Iliskili>, Hata> {
        match self.kelime_bul(kelime)? {
            Some((id, _)) => self.iliskililer(id, IliskiTipi::ZitAnlam),
            None => Ok(Vec::new()),
        }
    }

    /// Deyim ve atasözlerinde (metin + anlam) tam metin araması. Sorgudaki her
    /// sözcük ön ek olarak aranır ve hepsi geçmelidir; aksan duyarsızdır.
    /// Anlamı bilinenler önce gelir; metinde geçenler yalnızca anlamında geçenlerden önce sıralanır.
    pub fn deyim_ara(&self, sorgu: &str, tip: Option<SozTipi>, limit: usize) -> Result<Vec<Soz>, Hata> {
        let belirtec = belirtecler(sorgu);
        if belirtec.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let eslesme = belirtec.iter().map(|t| format!("\"{t}\"*")).collect::<Vec<_>>().join(" ");
        let mut st = self.conn.prepare_cached(
            "SELECT s.id FROM soz_fts f JOIN soz s ON s.id = f.rowid
             WHERE soz_fts MATCH ?1 AND (?2 IS NULL OR s.tip = ?2)
             ORDER BY NOT EXISTS(SELECT 1 FROM soz_anlam a WHERE a.soz_id = s.id),
                      bm25(soz_fts, 8.0, 1.0), length(s.metin), s.id LIMIT ?3",
        )?;
        let idler: Vec<i64> = st
            .query_map(params![eslesme, tip.map(|t| t as u8), limit as i64], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        self.sozleri_yukle(idler)
    }

    /// Tüm deyim ve atasözlerinin kimliği, tipi ve metni (metin içinde arama dizini için).
    pub fn soz_metinleri(&self) -> Result<Vec<(i64, SozTipi, String)>, Hata> {
        let mut st = self.conn.prepare_cached("SELECT id, tip, metin FROM soz ORDER BY id")?;
        let v = st
            .query_map([], |r| Ok((r.get(0)?, SozTipi::koddan(r.get(1)?), r.get(2)?)))?
            .collect::<Result<_, _>>()?;
        Ok(v)
    }

    /// Kimliği verilen deyim ya da atasözü.
    pub fn soz(&self, id: i64) -> Result<Option<Soz>, Hata> {
        self.soz_yukle(id)
    }

    /// Sözcük, tanımı olan bir madde başı mı? (Aksanlar ayırt edilir, çekim çözülmez.)
    pub fn tanimli_mi(&self, kelime: &str) -> Result<bool, Hata> {
        let anahtar = normalle(kelime);
        Ok(self
            .conn
            .prepare_cached("SELECT 1 FROM kelime WHERE duz = ?1 AND anahtar = ?2 AND bayrak & 1")?
            .exists([&duzle_anahtar(&anahtar), &anahtar])?)
    }

    /// Sıklık listesindeki tüm yüzey biçimleri ve geçiş sayıları (alt yazı
    /// derlemi; orada yoksa genel derlem).
    pub fn siklik_adetleri(&self) -> Result<Vec<(String, u64)>, Hata> {
        let mut st = self
            .conn
            .prepare_cached("SELECT kelime, coalesce(altyazi_adet, derlem_adet, 0) FROM siklik")?;
        let v = st
            .query_map([], |r| Ok((r.get(0)?, r.get::<_, i64>(1)?.max(0) as u64)))?
            .collect::<Result<_, _>>()?;
        Ok(v)
    }

    /// Madde başının kökeni ("Arapça kitāb"); kayıtlı değilse `None`.
    pub fn koken(&self, kelime: &str) -> Result<Option<String>, Hata> {
        let anahtar = normalle(kelime);
        Ok(self
            .conn
            .prepare_cached(
                "SELECT e.koken FROM kelime k JOIN kelime_ek e ON e.kelime_id = k.id
                 WHERE k.duz = ?1 AND k.anahtar = ?2",
            )?
            .query_row([&duzle_anahtar(&anahtar), &anahtar], |r| r.get(0))
            .optional()?
            .flatten())
    }

    /// Madde başının ilk tanımı.
    pub fn ilk_tanim(&self, kelime: &str) -> Result<Option<String>, Hata> {
        let anahtar = normalle(kelime);
        Ok(self
            .conn
            .prepare_cached(
                "SELECT a.metin FROM kelime k JOIN tanim t ON t.kelime_id = k.id
                 JOIN anlam a ON a.id = t.anlam_id
                 WHERE k.duz = ?1 AND k.anahtar = ?2 ORDER BY t.tur, t.sira LIMIT 1",
            )?
            .query_row([&duzle_anahtar(&anahtar), &anahtar], |r| r.get(0))
            .optional()?)
    }

    /// Rastgele bir atasözü (anlamı bilinenler arasından).
    pub fn rastgele_atasozu(&self) -> Result<Option<Soz>, Hata> {
        let id: Option<i64> = self
            .conn
            .prepare_cached(
                "SELECT s.id FROM soz s WHERE s.tip = 2 AND EXISTS(SELECT 1 FROM soz_anlam a WHERE a.soz_id = s.id)
                 ORDER BY random() LIMIT 1",
            )?
            .query_row([], |r| r.get(0))
            .optional()?;
        match id {
            Some(id) => self.soz_yukle(id),
            None => Ok(None),
        }
    }

    /// Kaynaklar: ad, URL, lisans, atıf metni ve kayıt sayıları ("Hakkında" ekranı için).
    pub fn kaynaklar(&self) -> &[KaynakKaydi] {
        &self.kaynaklar
    }

    pub fn istatistik(&self) -> Result<Istatistik, Hata> {
        let say = |sql: &str| -> Result<u32, rusqlite::Error> { self.conn.query_row(sql, [], |r| r.get(0)) };
        Ok(Istatistik {
            sema_surumu: SEMA_SURUMU,
            kelime: say("SELECT count(*) FROM kelime")?,
            anlam_metni: say("SELECT count(*) FROM anlam")?,
            sayim: Sayim {
                madde: say("SELECT count(*) FROM (SELECT DISTINCT kelime_id, tur FROM tanim)")?,
                tanim: say("SELECT count(*) FROM tanim")?,
                es_anlam: say("SELECT count(*) FROM iliski WHERE tip = 1")?,
                zit_anlam: say("SELECT count(*) FROM iliski WHERE tip = 2")?,
                deyim: say("SELECT count(*) FROM soz WHERE tip = 1")?,
                atasozu: say("SELECT count(*) FROM soz WHERE tip = 2")?,
                cekim: say("SELECT count(*) FROM cekim")?,
                siklik: say("SELECT count(*) FROM siklik")?,
                etkisiz: say("SELECT count(*) FROM etkisiz")?,
                yanlis: say("SELECT count(*) FROM yanlis")?,
                yazim: say("SELECT count(*) FROM yazim")?,
                ozel_ad: say("SELECT count(*) FROM ozel_ad")?,
                bulmaca: say("SELECT count(*) FROM bulmaca")?,
                birlesik: say("SELECT count(*) FROM birlesik")?,
                koken: say("SELECT count(*) FROM kelime_ek")?,
            },
        })
    }

    /// Yüzey biçiminin sıklık bilgisi (madde başı olması gerekmez).
    pub fn siklik(&self, kelime: &str) -> Result<Option<Siklik>, Hata> {
        let anahtar = normalle(kelime);
        type Satir = (Option<u32>, Option<i64>, Option<u32>, Option<i64>);
        let satir: Option<Satir> = self
            .conn
            .prepare_cached(
                "SELECT derlem_sira, derlem_adet, altyazi_sira, altyazi_adet FROM siklik WHERE kelime = ?1",
            )?
            .query_row([&anahtar], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .optional()?;
        Ok(satir.and_then(|(ds, da, as_, aa)| {
            let olcum = |s: Option<u32>, a: Option<i64>| {
                s.map(|sira| SiklikOlcumu { sira, adet: a.unwrap_or(0).max(0) as u64 })
            };
            let (derlem, altyazi) = (olcum(ds, da), olcum(as_, aa));
            let sira = [derlem, altyazi].iter().flatten().map(|o| o.sira).min()?;
            Some(Siklik { kelime: anahtar, sira, derlem, altyazi })
        }))
    }

    /// Sözcük etkisiz (stop) sözcük mü?
    pub fn etkisiz_mi(&self, kelime: &str) -> Result<bool, Hata> {
        Ok(self
            .conn
            .prepare_cached("SELECT 1 FROM etkisiz WHERE kelime = ?1")?
            .exists([normalle(kelime)])?)
    }

    /// Tüm etkisiz sözcükler (alfabetik).
    pub fn etkisiz_kelimeler(&self) -> Result<Vec<String>, Hata> {
        let mut st = self.conn.prepare_cached("SELECT kelime FROM etkisiz ORDER BY kelime")?;
        let v = st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
        Ok(v)
    }

    /// Sözcük bilinen bir yazım yanlışıysa doğrusunu verir.
    pub fn yanlis_yazim(&self, kelime: &str) -> Result<Option<Duzeltme>, Hata> {
        let anahtar = normalle(kelime);
        let satir: Option<(String, Option<String>, u32)> = self
            .conn
            .prepare_cached("SELECT dogru, aciklama, kaynak FROM yanlis WHERE yanlis = ?1")?
            .query_row([&anahtar], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .optional()?;
        Ok(satir.map(|(dogru, aciklama, m)| Duzeltme {
            yanlis: anahtar,
            dogru,
            aciklama,
            kaynak: kodlar(m).into_iter().next().unwrap_or_default(),
        }))
    }

    fn yazim_kaydi(&self, id: i64) -> Result<Option<Yazim>, Hata> {
        Ok(self
            .conn
            .prepare_cached(
                "SELECT coalesce(k.yazim, k.anahtar), y.ek, y.kaynak FROM yazim y JOIN kelime k ON k.id = y.kelime_id
                 WHERE y.kelime_id = ?1",
            )?
            .query_row([id], |r| Ok(Yazim { kelime: r.get(0)?, ek: r.get(1)?, kaynaklar: kodlar(r.get(2)?) }))
            .optional()?)
    }

    /// Sözcüğün yazım listesindeki kaydı (ek ipucuyla). Yalnızca birebir
    /// (aksanlı) yazım eşleşir; "kagit" listede yoktur, "kâğıt" vardır.
    pub fn yazim(&self, kelime: &str) -> Result<Option<Yazim>, Hata> {
        let anahtar = normalle(kelime);
        let id: Option<i64> = self
            .conn
            .prepare_cached("SELECT id FROM kelime WHERE duz = ?1 AND anahtar = ?2 AND (bayrak & 2)")?
            .query_row(params![duzle_anahtar(&anahtar), anahtar], |r| r.get(0))
            .optional()?;
        match id {
            Some(id) => self.yazim_kaydi(id),
            None => Ok(None),
        }
    }

    /// Sözcük yazım listesinde bu yazımıyla var mı?
    pub fn yazim_var_mi(&self, kelime: &str) -> Result<bool, Hata> {
        Ok(self.yazim(kelime)?.is_some())
    }

    /// Özel ad araması (kişi ve yer adları; aksan duyarsız). Birebir yazımı
    /// tutanlar önce gelir.
    pub fn ozel_ad(&self, kelime: &str) -> Result<Vec<OzelAd>, Hata> {
        let anahtar = normalle(kelime);
        let mut st = self.conn.prepare_cached(
            "SELECT ad, tur, cinsiyet, koken, soyleyis, anlam, kaynak FROM ozel_ad WHERE duz = ?1 ORDER BY tur, ad",
        )?;
        let mut v: Vec<OzelAd> = st
            .query_map([duzle_anahtar(&anahtar)], |r| {
                Ok(OzelAd {
                    ad: r.get(0)?,
                    tur: if r.get::<_, i64>(1)? == 2 { OzelAdTuru::Yer } else { OzelAdTuru::Kisi },
                    cinsiyet: r.get::<_, Option<i64>>(2)?.and_then(Cinsiyet::koddan),
                    koken: r.get(3)?,
                    soyleyis: r.get(4)?,
                    anlam: r.get(5)?,
                    kaynaklar: kodlar(r.get(6)?),
                })
            })?
            .collect::<Result<_, _>>()?;
        v.sort_by_key(|o| normalle(&o.ad) != anahtar);
        Ok(v)
    }

    /// Bulmaca sorularında ve yanıtlarında arama: sorgudaki her sözcük ön ek
    /// olarak geçmelidir (aksan duyarsız).
    pub fn bulmaca_ara(&self, sorgu: &str, limit: usize) -> Result<Vec<Bulmaca>, Hata> {
        let belirtec = belirtecler(sorgu);
        if belirtec.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        // Belirteçler yalnızca harf/rakam içerir; LIKE joker karakteri taşıyamaz.
        let kosul = vec!["duz LIKE ?"; belirtec.len()].join(" AND ");
        let sql = format!("SELECT soru, cevap, kaynak FROM bulmaca WHERE {kosul} ORDER BY length(soru), soru, id LIMIT {limit}");
        let desenler: Vec<String> = belirtec.iter().map(|t| format!("% {t}%")).collect();
        let mut st = self.conn.prepare_cached(&sql)?;
        let v = st
            .query_map(rusqlite::params_from_iter(desenler.iter()), |r| {
                Ok(Bulmaca { soru: r.get(0)?, cevap: r.get(1)?, kaynaklar: kodlar(r.get(2)?) })
            })?
            .collect::<Result<_, _>>()?;
        Ok(v)
    }

    /// Çekimli bir biçimin bilinen kökleri ("gözler" → ["göz"]).
    pub fn kokler(&self, bicim: &str) -> Result<Vec<String>, Hata> {
        let mut st = self.conn.prepare_cached(
            "SELECT coalesce(k.yazim, k.anahtar) FROM cekim c JOIN kelime k ON k.id = c.kelime_id
             WHERE c.bicim = ?1 ORDER BY k.sira IS NULL, k.sira, k.anahtar",
        )?;
        let v = st.query_map([normalle(bicim)], |r| r.get(0))?.collect::<Result<_, _>>()?;
        Ok(v)
    }
}
