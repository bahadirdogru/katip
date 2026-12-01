//! Kaynak dosyalarını indirir ve `veri/.onbellek/` altında önbellekler.
//!
//! Her dosyanın yanına `<ad>.meta.json` yazılır (URL, indirilme tarihi,
//! SHA-256, boyut). Önbellekte dosya varsa yeniden indirilmez; `--yenile`
//! zorla indirir, `--offline` ağa hiç çıkmaz.

use katip_sozluk::Kaynak;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const KULLANICI_AJANI: &str = "katip-sozluk-derle/0.1";

/// İndirme davranışı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kip {
    /// Önbellekte varsa onu kullan, yoksa indir.
    Olagan,
    /// Yalnızca önbellek; dosya yoksa hata.
    Cevrimdisi,
    /// Her zaman yeniden indir.
    Yenile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Meta {
    url: String,
    tarih: String,
    sha256: String,
    boyut: u64,
}

/// Önbellekteki hazır bir kaynak dosyası.
#[derive(Debug, Clone)]
pub struct Dosya {
    pub yol: PathBuf,
    pub tarih: String,
    pub sha256: String,
    pub boyut: u64,
    pub onbellekten: bool,
}

/// İndirilen kaynağın önbellekteki dosya adı; yerel kaynaklar için `None`.
pub fn dosya_adi(k: Kaynak) -> Option<&'static str> {
    Some(match k {
        Kaynak::Kenet => "kenet.xml",
        Kaynak::Vikisozluk => "vikisozluk.jsonl.gz",
        Kaynak::AtasozuDeyim => "atasozu-deyim.csv",
        Kaynak::EsAnlam => "esanlam.json",
        Kaynak::Derlemtr => "derlemtr-10000.txt",
        Kaynak::FrequencyWords => "frequencywords-tr-50k.txt",
        Kaynak::Trstop => "etkisiz-kelimeler.txt",
        Kaynak::StarlangYanlis => "yanlis-yazim.txt",
        // Yerel kaynaklar (veri/yerel/) indirilmez.
        _ => return None,
    })
}

/// 1970-01-01'den bu yana geçen gün sayısını YYYY-AA-GG'ye çevirir.
fn gunden_tarih(gun: i64) -> String {
    // Howard Hinnant'ın "civil_from_days" algoritması.
    let z = gun + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

fn tarih(zaman: SystemTime) -> String {
    let sn = zaman.duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    gunden_tarih((sn / 86_400) as i64)
}

/// Bir dosyanın SHA-256 özetini (onaltılık) ve boyutunu hesaplar.
pub fn sha256_dosya(yol: &Path) -> std::io::Result<(String, u64)> {
    let mut f = File::open(yol)?;
    let mut h = Sha256::new();
    let mut tampon = vec![0u8; 1 << 16];
    let mut boyut = 0u64;
    loop {
        let n = f.read(&mut tampon)?;
        if n == 0 {
            break;
        }
        h.update(&tampon[..n]);
        boyut += n as u64;
    }
    Ok((onaltilik(&h.finalize()), boyut))
}

pub fn onaltilik(bayt: &[u8]) -> String {
    bayt.iter().map(|b| format!("{b:02x}")).collect()
}

fn indir(url: &str, hedef: &Path) -> Result<(String, u64), String> {
    let ajan = ureq::AgentBuilder::new()
        .user_agent(KULLANICI_AJANI)
        .timeout_connect(Duration::from_secs(30))
        .timeout_read(Duration::from_secs(120))
        .build();
    let yanit = ajan.get(url).call().map_err(|e| format!("{url}: {e}"))?;
    let gecici = hedef.with_extension("part");
    let mut okuyucu = yanit.into_reader();
    let mut f = File::create(&gecici).map_err(|e| format!("{}: {e}", gecici.display()))?;
    let mut h = Sha256::new();
    let mut tampon = vec![0u8; 1 << 16];
    let mut boyut = 0u64;
    loop {
        let n = okuyucu.read(&mut tampon).map_err(|e| format!("{url}: {e}"))?;
        if n == 0 {
            break;
        }
        h.update(&tampon[..n]);
        f.write_all(&tampon[..n]).map_err(|e| e.to_string())?;
        boyut += n as u64;
    }
    drop(f);
    if boyut == 0 {
        let _ = std::fs::remove_file(&gecici);
        return Err(format!("{url}: boş yanıt"));
    }
    std::fs::rename(&gecici, hedef).map_err(|e| format!("{}: {e}", hedef.display()))?;
    Ok((onaltilik(&h.finalize()), boyut))
}

/// Kaynağın dosyasını önbellekten getirir ya da indirir.
pub fn getir(k: Kaynak, onbellek: &Path, kip: Kip) -> Result<Dosya, String> {
    let ad = dosya_adi(k).ok_or("yerel kaynak indirilmez")?;
    let url = k.bilgi().url;
    std::fs::create_dir_all(onbellek).map_err(|e| format!("{}: {e}", onbellek.display()))?;
    let yol = onbellek.join(ad);
    let meta_yolu = onbellek.join(format!("{ad}.meta.json"));

    if kip == Kip::Yenile || (kip == Kip::Olagan && !yol.exists()) {
        let (sha256, boyut) = indir(url, &yol)?;
        let meta = Meta { url: url.to_string(), tarih: tarih(SystemTime::now()), sha256, boyut };
        let json = serde_json::to_string_pretty(&meta).map_err(|e| e.to_string())?;
        std::fs::write(&meta_yolu, json + "\n").map_err(|e| e.to_string())?;
        return Ok(Dosya { yol, tarih: meta.tarih, sha256: meta.sha256, boyut: meta.boyut, onbellekten: false });
    }
    if !yol.exists() {
        return Err(format!("{} önbellekte yok (--offline); önce çevrimiçi çalıştırın", yol.display()));
    }
    // Önbellekteki dosya: özet her zaman dosyanın kendisinden hesaplanır.
    let (sha256, boyut) = sha256_dosya(&yol).map_err(|e| format!("{}: {e}", yol.display()))?;
    let kayitli: Option<Meta> =
        std::fs::read_to_string(&meta_yolu).ok().and_then(|s| serde_json::from_str(&s).ok());
    let tarih = match kayitli {
        Some(m) if m.sha256 == sha256 => m.tarih,
        // Meta yok ya da dosya elle değişmiş: dosyanın değişiklik tarihini kullan ve metayı onar.
        _ => {
            let t = std::fs::metadata(&yol).and_then(|m| m.modified()).map(tarih).map_err(|e| e.to_string())?;
            let meta = Meta { url: url.to_string(), tarih: t.clone(), sha256: sha256.clone(), boyut };
            if let Ok(json) = serde_json::to_string_pretty(&meta) {
                let _ = std::fs::write(&meta_yolu, json + "\n");
            }
            t
        }
    };
    Ok(Dosya { yol, tarih, sha256, boyut, onbellekten: true })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tarih_donusumu() {
        assert_eq!(gunden_tarih(0), "1970-01-01");
        assert_eq!(gunden_tarih(19_782), "2024-02-29");
        assert_eq!(gunden_tarih(20_788), "2026-12-01");
    }

    #[test]
    fn sha256_bilinen_deger() {
        let d = tempfile::tempdir().unwrap();
        let y = d.path().join("a.txt");
        std::fs::write(&y, b"abc").unwrap();
        let (h, n) = sha256_dosya(&y).unwrap();
        assert_eq!(n, 3);
        assert_eq!(h, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn cevrimdisi_onbellek() {
        let d = tempfile::tempdir().unwrap();
        assert!(getir(Kaynak::Trstop, d.path(), Kip::Cevrimdisi).is_err());
        std::fs::write(d.path().join("etkisiz-kelimeler.txt"), "ve\n").unwrap();
        let f = getir(Kaynak::Trstop, d.path(), Kip::Cevrimdisi).unwrap();
        assert!(f.onbellekten);
        assert_eq!(f.boyut, 3);
        assert_eq!(f.tarih.len(), 10);
        assert!(d.path().join("etkisiz-kelimeler.txt.meta.json").exists());
        assert!(getir(Kaynak::Katip, d.path(), Kip::Cevrimdisi).is_err());
    }
}
