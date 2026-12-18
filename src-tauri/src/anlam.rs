//! Anlamsal arama: paragraflar Bilge-embedding-1B ile vektöre çevrilir, sorguya anlamca en
//! yakın olanlar bulunur. Model, kullanıcının kurduğu `llama-server` ile ayrı bir süreçte
//! gömme kipinde çalışır (sohbet modelinden bağımsız, kendi portunda); bir süre
//! kullanılmayınca kapatılır.
//!
//! Vektörler paragraf metninin özetiyle diskte saklanır: metin değişmedikçe paragraf yeniden
//! işlenmez. Böylece bir kitabın ilk dizinlenmesi uzun sürse de sonraki aramalar hızlıdır.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use katip_dilbilgisi::ModelDosyasi;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::process::{Child, Command};

use crate::dilbilgisi::DilBilgisiDurumu;
use crate::llm::downloader::part_path;
use crate::llm::manager::analyze_server_log;

/// TÜBİTAK BİLGEM'in Bilge-embedding-1B modeli, topluluk GGUF dönüşümü (Q4_K_M, `bilge`
/// token bölme etiketli). Lisans: bilge-community-1.0 ("Bilge ile geliştirilmiştir").
pub const ANLAM_MODELI: ModelDosyasi = ModelDosyasi {
    ad: "bilge-embedding-1b-q4_k_m.gguf",
    url: "https://huggingface.co/risorc/risorc-Bilge-embedding-1B-GGUF/resolve/cc80edc34166bbf3cf9853e2ae6fae3b8375a0dc/risorc-Bilge-embedding-1B-Q4_K_M.gguf",
    boyut: 831_922_496,
    sha256: "3bdb03d08c290aec27792c3be34548d450be2e6a4dd148549de8f0864210fdd2",
};

/// Model sorguları bu yönergeyle eğitilmiştir; paragraflar düz metin olarak gömülür.
const SORGU_ONEKI: &str =
    "Yönerge: Bir soru verildiğinde, soruyu yanıtlayan pasajları getirin\nSorgu: ";
/// Bundan uzun paragraflar kırpılır (~1.100 token; sunucunun tek seferde işlediği 2.048'in altında).
const EN_UZUN_KARAKTER: usize = 4000;
/// Sunucuya bir istekte gönderilen paragraf sayısı.
const PARTI: usize = 8;
const ACILIS_SURESI: Duration = Duration::from_secs(90);
/// Önbellek dosyası bu boyutu aşarsa (≈ 30 bin paragraf) sıfırlanır.
const EN_BUYUK_ONBELLEK: u64 = 256 << 20;
const ONBELLEK_DOSYASI: &str = "vektorler.bin";
const GUNLUK_DOSYASI: &str = "sunucu.log";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnlamSonucu {
    /// Gönderilen paragraf listesindeki sıra
    pub indeks: usize,
    /// Kosinüs benzerliği (-1…1)
    pub puan: f32,
}

struct Sunucu {
    surec: Child,
    adres: String,
}

#[derive(Default)]
struct Onbellek {
    boyut: usize,
    vektorler: HashMap<u64, Vec<f32>>,
}

pub struct Anlam {
    dizin: PathBuf,
    sunucu: tokio::sync::Mutex<Option<Sunucu>>,
    onbellek: Mutex<Option<Onbellek>>,
    sira: AtomicU64,
    http: reqwest::Client,
}

fn ozet(metin: &str) -> u64 {
    let h = Sha256::digest(metin.as_bytes());
    u64::from_le_bytes(h[..8].try_into().expect("8 bayt"))
}

fn kirp(metin: &str) -> &str {
    match metin.char_indices().nth(EN_UZUN_KARAKTER) {
        Some((i, _)) => &metin[..i],
        None => metin,
    }
}

fn bos_port() -> Result<u16, String> {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .map_err(|e| format!("boş port bulunamadı: {e}"))
}

#[derive(Deserialize)]
struct GommeYaniti {
    data: Vec<GommeOgesi>,
}

#[derive(Deserialize)]
struct GommeOgesi {
    index: usize,
    embedding: Vec<f32>,
}

impl Anlam {
    pub fn new(dizin: PathBuf) -> Self {
        Self {
            dizin,
            sunucu: tokio::sync::Mutex::new(None),
            onbellek: Mutex::new(None),
            sira: AtomicU64::new(0),
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(600))
                .build()
                .unwrap_or_default(),
        }
    }

    pub fn dosya(&self) -> PathBuf {
        self.dizin.join(ANLAM_MODELI.ad)
    }

    fn kurulu(&self) -> bool {
        std::fs::metadata(self.dosya()).is_ok_and(|m| m.len() == ANLAM_MODELI.boyut)
    }

    pub fn durum(&self) -> DilBilgisiDurumu {
        DilBilgisiDurumu {
            kurulu: self.kurulu(),
            boyut: ANLAM_MODELI.boyut,
        }
    }

    pub fn sira(&self) -> u64 {
        self.sira.load(Ordering::Acquire)
    }

    fn onbellek(&self) -> MutexGuard<'_, Option<Onbellek>> {
        self.onbellek.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Önbelleği (ilk kullanımda diskten okuyarak) kullanır.
    fn onbellekle<R>(&self, f: impl FnOnce(&mut Onbellek) -> R) -> R {
        let mut kilit = self.onbellek();
        let ob = kilit.get_or_insert_with(|| onbellegi_oku(&self.dizin.join(ONBELLEK_DOSYASI)));
        f(ob)
    }

    /// Gömme sunucusunu (gerekirse başlatarak) adresini döndürür.
    async fn sunucu_adresi(&self, ikili: &str) -> Result<String, String> {
        let mut sunucu = self.sunucu.lock().await;
        if let Some(s) = sunucu.as_mut() {
            if matches!(s.surec.try_wait(), Ok(None)) {
                return Ok(s.adres.clone());
            }
            *sunucu = None;
        }
        if !self.kurulu() {
            return Err(
                "Anlamsal arama modeli (Bilge-embedding-1B) kurulu değil; Ayarlar'dan indirin."
                    .into(),
            );
        }
        if ikili.is_empty() || !Path::new(ikili).is_file() {
            return Err("Anlamsal arama llama-server ile çalışır; önce Ayarlar › Motor & Sunucu'dan llama-server'ı indirin.".into());
        }
        let port = bos_port()?;
        let gunluk_yolu = self.dizin.join(GUNLUK_DOSYASI);
        let gunluk = std::fs::File::create(&gunluk_yolu)
            .map_err(|e| format!("sunucu günlüğü açılamadı: {e}"))?;
        let gunluk2 = gunluk
            .try_clone()
            .map_err(|e| format!("sunucu günlüğü açılamadı: {e}"))?;
        let mut cmd = Command::new(ikili);
        cmd.arg("-m")
            .arg(self.dosya())
            .args(["--embedding", "--pooling", "mean"])
            // Resmî llama.cpp `bilge` token bölme kuralını henüz tanımıyor; en yakın kural.
            .args(["--override-kv", "tokenizer.ggml.pre=str:llama-bpe"])
            .args(["-c", "8192", "-b", "2048", "-ub", "2048", "-np", "1"])
            .args(["--host", "127.0.0.1", "--port", &port.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::from(gunluk))
            .stderr(Stdio::from(gunluk2))
            .kill_on_drop(true);
        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let mut surec = cmd
            .spawn()
            .map_err(|e| format!("llama-server başlatılamadı: {e}"))?;
        let adres = format!("http://127.0.0.1:{port}");
        let baslangic = Instant::now();
        loop {
            if let Ok(Some(durum)) = surec.try_wait() {
                let gunluk = std::fs::read_to_string(&gunluk_yolu).unwrap_or_default();
                return Err(analyze_server_log(&gunluk, &durum.to_string()));
            }
            if crate::llm::client::health_ok(&self.http, &adres).await {
                break;
            }
            if baslangic.elapsed() > ACILIS_SURESI {
                let _ = surec.start_kill();
                return Err("Anlamsal arama sunucusu zamanında açılmadı.".into());
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
        *sunucu = Some(Sunucu {
            surec,
            adres: adres.clone(),
        });
        Ok(adres)
    }

    async fn gom(&self, ikili: &str, metinler: &[String]) -> Result<Vec<Vec<f32>>, String> {
        let adres = self.sunucu_adresi(ikili).await?;
        let girdi: Vec<&str> = metinler.iter().map(|m| kirp(m)).collect();
        let yanit = self
            .http
            .post(format!("{adres}/v1/embeddings"))
            .json(&serde_json::json!({ "input": girdi }))
            .send()
            .await
            .map_err(|e| format!("anlamsal arama sunucusuna ulaşılamadı: {e}"))?;
        if !yanit.status().is_success() {
            let durum = yanit.status();
            let govde = yanit.text().await.unwrap_or_default();
            return Err(format!(
                "anlamsal arama sunucusu hata verdi ({durum}): {govde}"
            ));
        }
        let mut veri = yanit
            .json::<GommeYaniti>()
            .await
            .map_err(|e| format!("anlamsal arama yanıtı okunamadı: {e}"))?
            .data;
        if veri.len() != metinler.len() {
            return Err("anlamsal arama yanıtı eksik geldi".into());
        }
        veri.sort_by_key(|o| o.index);
        Ok(veri.into_iter().map(|o| normalle(o.embedding)).collect())
    }

    /// Önbellekte olmayan paragrafları gömer; yeni işlenen paragraf sayısını döndürür.
    pub async fn dizinle(&self, ikili: &str, paragraflar: &[String]) -> Result<usize, String> {
        self.sira.fetch_add(1, Ordering::AcqRel);
        let mut eksik: Vec<(u64, String)> = self.onbellekle(|ob| {
            paragraflar
                .iter()
                .map(|p| (ozet(kirp(p)), p))
                .filter(|(h, _)| !ob.vektorler.contains_key(h))
                .map(|(h, p)| (h, p.clone()))
                .collect()
        });
        eksik.sort_by_key(|(h, _)| *h);
        eksik.dedup_by_key(|(h, _)| *h);
        let mut yeni = 0;
        for parti in eksik.chunks(PARTI) {
            let metinler: Vec<String> = parti.iter().map(|(_, p)| p.clone()).collect();
            let vektorler = self.gom(ikili, &metinler).await?;
            let kayitlar: Vec<(u64, Vec<f32>)> =
                parti.iter().map(|(h, _)| *h).zip(vektorler).collect();
            yeni += kayitlar.len();
            let dosya = self.dizin.join(ONBELLEK_DOSYASI);
            self.onbellekle(|ob| onbellege_ekle(ob, &dosya, kayitlar));
        }
        Ok(yeni)
    }

    /// Paragrafları sorguya anlamca yakınlığına göre sıralar (en çok `en_cok` sonuç).
    pub async fn ara(
        &self,
        ikili: &str,
        sorgu: &str,
        paragraflar: &[String],
        en_cok: usize,
    ) -> Result<Vec<AnlamSonucu>, String> {
        let sorgu = sorgu.trim();
        if sorgu.is_empty() {
            return Ok(Vec::new());
        }
        self.dizinle(ikili, paragraflar).await?;
        let q = self
            .gom(ikili, &[format!("{SORGU_ONEKI}{sorgu}")])
            .await?
            .pop()
            .ok_or("sorgu gömülemedi")?;
        let mut sonuclar: Vec<AnlamSonucu> = self.onbellekle(|ob| {
            paragraflar
                .iter()
                .enumerate()
                .filter_map(|(indeks, p)| {
                    let v = ob.vektorler.get(&ozet(kirp(p)))?;
                    Some(AnlamSonucu {
                        indeks,
                        puan: v.iter().zip(&q).map(|(a, b)| a * b).sum(),
                    })
                })
                .collect()
        });
        sonuclar.sort_by(|a, b| b.puan.total_cmp(&a.puan));
        sonuclar.truncate(en_cok);
        Ok(sonuclar)
    }

    /// `sira`dan sonra kullanılmadıysa sunucuyu kapatır (~1 GB bellek geri döner).
    pub async fn bosta_birak(&self, sira: u64) {
        if self.sira() != sira {
            return;
        }
        if let Some(mut s) = self.sunucu.lock().await.take() {
            let _ = s.surec.kill().await;
        }
    }

    /// Uygulama kapanırken çağrılır.
    pub fn kapat_hemen(&self) {
        if let Ok(mut sunucu) = self.sunucu.try_lock() {
            if let Some(s) = sunucu.as_mut() {
                let _ = s.surec.start_kill();
            }
        }
    }

    /// Modeli ve önbelleği siler.
    pub async fn sil(&self) -> Result<(), String> {
        if let Some(mut s) = self.sunucu.lock().await.take() {
            let _ = s.surec.kill().await;
        }
        *self.onbellek() = None;
        let dosya = self.dosya();
        let _ = std::fs::remove_file(part_path(&dosya));
        let _ = std::fs::remove_file(self.dizin.join(ONBELLEK_DOSYASI));
        match std::fs::remove_file(&dosya) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("model silinemedi: {e}"))
            }
            _ => Ok(()),
        }
    }
}

fn normalle(mut v: Vec<f32>) -> Vec<f32> {
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if n > 0.0 {
        v.iter_mut().for_each(|x| *x /= n);
    }
    v
}

/// Kayıt: 8 bayt özet + `boyut` adet f32 (küçük sonlu). Dosyanın ilk 4 baytı boyuttur.
fn onbellegi_oku(dosya: &Path) -> Onbellek {
    let oku = || -> std::io::Result<Onbellek> {
        if std::fs::metadata(dosya)?.len() > EN_BUYUK_ONBELLEK {
            let _ = std::fs::remove_file(dosya);
            return Ok(Onbellek::default());
        }
        let mut veri = Vec::new();
        std::fs::File::open(dosya)?.read_to_end(&mut veri)?;
        let boyut = u32::from_le_bytes(
            veri.get(..4)
                .ok_or(std::io::ErrorKind::InvalidData)?
                .try_into()
                .unwrap(),
        ) as usize;
        let kayit = 8 + 4 * boyut;
        let mut ob = Onbellek {
            boyut,
            vektorler: HashMap::new(),
        };
        for k in veri[4..].chunks_exact(kayit) {
            let h = u64::from_le_bytes(k[..8].try_into().unwrap());
            let v = k[8..]
                .chunks_exact(4)
                .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
                .collect();
            ob.vektorler.insert(h, v);
        }
        Ok(ob)
    };
    oku().unwrap_or_default()
}

fn onbellege_ekle(ob: &mut Onbellek, dosya: &Path, kayitlar: Vec<(u64, Vec<f32>)>) {
    let Some(boyut) = kayitlar.first().map(|(_, v)| v.len()) else {
        return;
    };
    if ob.boyut != boyut {
        // Boyut değiştiyse (başka model) eski kayıtlar geçersizdir.
        ob.vektorler.clear();
        ob.boyut = boyut;
        let _ = std::fs::remove_file(dosya);
    }
    let mut tampon = Vec::new();
    if !dosya.exists() {
        tampon.extend_from_slice(&(boyut as u32).to_le_bytes());
    }
    for (h, v) in &kayitlar {
        tampon.extend_from_slice(&h.to_le_bytes());
        for x in v {
            tampon.extend_from_slice(&x.to_le_bytes());
        }
    }
    // Disk hatası aramayı durdurmaz; vektörler bellekte kalır.
    let _ = std::fs::create_dir_all(dosya.parent().unwrap_or(Path::new(".")));
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dosya)
        .and_then(|mut f| f.write_all(&tampon));
    ob.vektorler.extend(kayitlar);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn onbellek_diske_yazilir_ve_okunur() {
        let tmp = tempfile::tempdir().unwrap();
        let dosya = tmp.path().join("v.bin");
        let mut ob = Onbellek::default();
        onbellege_ekle(
            &mut ob,
            &dosya,
            vec![(1, vec![0.5, -1.0]), (2, vec![2.0, 3.0])],
        );
        onbellege_ekle(&mut ob, &dosya, vec![(3, vec![4.0, 5.0])]);
        let okunan = onbellegi_oku(&dosya);
        assert_eq!(okunan.boyut, 2);
        assert_eq!(okunan.vektorler.len(), 3);
        assert_eq!(okunan.vektorler[&1], vec![0.5, -1.0]);
        assert_eq!(okunan.vektorler[&3], vec![4.0, 5.0]);
        // Boyut değişirse eski kayıtlar atılır.
        onbellege_ekle(&mut ob, &dosya, vec![(9, vec![1.0, 2.0, 3.0])]);
        let okunan = onbellegi_oku(&dosya);
        assert_eq!((okunan.boyut, okunan.vektorler.len()), (3, 1));
    }

    #[test]
    fn kirpma_ve_normalleme() {
        let uzun = "ş".repeat(EN_UZUN_KARAKTER + 10);
        assert_eq!(kirp(&uzun).chars().count(), EN_UZUN_KARAKTER);
        assert_eq!(kirp("kısa"), "kısa");
        let v = normalle(vec![3.0, 4.0]);
        assert!((v[0] - 0.6).abs() < 1e-6 && (v[1] - 0.8).abs() < 1e-6);
    }

    #[tokio::test]
    async fn kurulu_degilken() {
        let tmp = tempfile::tempdir().unwrap();
        let a = Anlam::new(tmp.path().join("anlam"));
        assert!(!a.durum().kurulu);
        let hata = a
            .ara("", "sorgu", &["Paragraf.".into()], 5)
            .await
            .unwrap_err();
        assert!(hata.contains("Ayarlar"), "{hata}");
        assert!(a.ara("", "  ", &[], 5).await.unwrap().is_empty());
        a.sil().await.unwrap();
    }

    /// `KATIP_ANLAM_MODEL` (GGUF) ve `KATIP_LLAMA_SERVER` verilince gerçek modelle dener.
    #[tokio::test]
    async fn gercek_model() {
        let (Ok(model), Ok(ikili)) = (
            std::env::var("KATIP_ANLAM_MODEL"),
            std::env::var("KATIP_LLAMA_SERVER"),
        ) else {
            return;
        };
        let tmp = tempfile::tempdir().unwrap();
        let dizin = tmp.path().join("anlam");
        std::fs::create_dir_all(&dizin).unwrap();
        std::fs::hard_link(&model, dizin.join(ANLAM_MODELI.ad))
            .or_else(|_| std::fs::copy(&model, dizin.join(ANLAM_MODELI.ad)).map(|_| ()))
            .unwrap();
        let a = Anlam::new(dizin);
        let paragraflar: Vec<String> = [
            "Kedi masanın altında uyuyordu, güneş pencereden içeri vuruyordu.",
            "Sadrazam elçiyi Üsküdar'daki evinden çağırttı.",
            "Borsada hisse senetleri bugün sert düştü.",
        ]
        .map(String::from)
        .to_vec();
        let s = a
            .ara(&ikili, "Hayvan uyuyor", &paragraflar, 3)
            .await
            .unwrap();
        assert_eq!(s[0].indeks, 0, "{s:?}");
        let s = a
            .ara(&ikili, "Piyasalarda kayıp", &paragraflar, 3)
            .await
            .unwrap();
        assert_eq!(s[0].indeks, 2, "{s:?}");
        // İkinci aramada paragraflar önbellekten gelir.
        assert_eq!(a.dizinle(&ikili, &paragraflar).await.unwrap(), 0);
        a.sil().await.unwrap();
    }
}
