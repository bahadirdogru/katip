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
/// Ölçüm (`esik_olcumu`, 8 Ömer Seyfettin hikâyesi + Pembe İncili Kaftan, 382 paragraf):
/// farklı hikâyelerin paragrafları p50 0,35 / p99 0,52 / en çok 0,64; aynı hikâyenin uzak
/// paragrafları p50 0,40 / p99 0,66 / en çok 0,71; aynı türden alakasız sahneler 0,33–0,53;
/// başka sözcüklerle yeniden anlatılmış sahne 0,79–0,84; hafifçe düzeltilmiş tekrar 0,84–0,95.
///
/// "Benzeyenler" listesine girmek için en düşük kosinüs: alakasız paragrafların %99'unun üstü.
pub const BENZER_ALT_SINIRI: f32 = 0.55;
/// Tekrarlanan sahne sayılmak için en düşük kosinüs: metnin kendi uzak paragraflarının en
/// benzeri (0,71) ile yeniden anlatımların en düşüğü (0,79) arasında.
pub const TEKRAR_ESIGI: f32 = 0.75;
/// Tekrar aramasında bundan kısa paragraflar ("— Evet, efendim.") dışarıda kalır.
const TEKRAR_EN_AZ_KELIME: usize = 8;
/// Tekrar çiftinin paragrafları arasında en az bu kadar sıra farkı olmalı (komşular sayılmaz).
const TEKRAR_EN_AZ_ARALIK: usize = 3;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnlamSonucu {
    /// Gönderilen paragraf listesindeki sıra
    pub indeks: usize,
    /// Kosinüs benzerliği (-1…1)
    pub puan: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TekrarCifti {
    /// Çiftin öndeki paragrafı (gönderilen listedeki sıra)
    pub a: usize,
    /// Çiftin arkadaki paragrafı (`b - a >= 3`)
    pub b: usize,
    pub puan: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BolumBenzerligi {
    /// Gönderilen bölüm listesindeki sıra
    pub bolum: usize,
    /// En çok benzeyen öteki bölüm
    pub benzer: usize,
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

    /// Paragrafların (önbellekteki) vektörlerini art arda dizilmiş bir matrise kopyalar.
    fn matris(&self, paragraflar: &[String]) -> Matris {
        self.onbellekle(|ob| {
            Matris::yeni(
                paragraflar
                    .iter()
                    .map(|p| ob.vektorler.get(&ozet(kirp(p))).map(Vec::as_slice)),
            )
        })
    }

    /// `hedef` paragrafa anlamca en yakın paragraflar (kendisi ve hemen komşuları hariç).
    pub async fn benzerler(
        &self,
        ikili: &str,
        paragraflar: &[String],
        hedef: usize,
        en_cok: usize,
    ) -> Result<Vec<AnlamSonucu>, String> {
        if hedef >= paragraflar.len() {
            return Err("Hedef paragraf bulunamadı.".into());
        }
        self.dizinle(ikili, paragraflar).await?;
        let m = self.matris(paragraflar);
        Ok(benzerleri_bul(&m, hedef, en_cok, BENZER_ALT_SINIRI))
    }

    /// Metnin birbirinden uzak yerlerinde anlamca çok benzeyen paragraf çiftleri.
    pub async fn tekrarlar(
        &self,
        ikili: &str,
        paragraflar: &[String],
        en_cok: usize,
    ) -> Result<Vec<TekrarCifti>, String> {
        self.dizinle(ikili, paragraflar).await?;
        let m = self.matris(paragraflar);
        let uygun: Vec<bool> = paragraflar
            .iter()
            .map(|p| kelime_sayisi(p) >= TEKRAR_EN_AZ_KELIME)
            .collect();
        tokio::task::spawn_blocking(move || tekrarlari_bul(&m, &uygun, TEKRAR_ESIGI, en_cok))
            .await
            .map_err(|e| format!("tekrar araması yarıda kaldı: {e}"))?
    }

    /// Her bölüm için anlamca en çok benzeyen öteki bölüm. `bolumler`: paragraf dizinleriyle
    /// [bas, son) aralıkları.
    pub async fn bolum_benzerligi(
        &self,
        ikili: &str,
        paragraflar: &[String],
        bolumler: &[(usize, usize)],
    ) -> Result<Vec<BolumBenzerligi>, String> {
        if bolumler.len() < 2 {
            return Ok(Vec::new());
        }
        self.dizinle(ikili, paragraflar).await?;
        let m = self.matris(paragraflar);
        let agirliklar: Vec<f32> = paragraflar
            .iter()
            .map(|p| kirp(p).chars().count() as f32)
            .collect();
        Ok(bolum_benzerligi_hesapla(&m, &agirliklar, bolumler))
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

/// Harf içeren kelimelerin sayısı (ön yüzdeki paragraf süzgeciyle aynı ölçü).
fn kelime_sayisi(metin: &str) -> usize {
    metin
        .split_whitespace()
        .filter(|k| k.chars().any(char::is_alphabetic))
        .count()
}

/// Paragraf vektörleri, satır satır tek bir dizide (önbellekte vektörü olmayan satır sıfırdır).
struct Matris {
    boyut: usize,
    veri: Vec<f32>,
    var: Vec<bool>,
}

impl Matris {
    fn yeni<'a>(vektorler: impl Iterator<Item = Option<&'a [f32]>>) -> Self {
        let vektorler: Vec<Option<&[f32]>> = vektorler.collect();
        let boyut = vektorler
            .iter()
            .flatten()
            .map(|v| v.len())
            .max()
            .unwrap_or(0);
        let mut veri = vec![0.0; boyut * vektorler.len()];
        let mut var = Vec::with_capacity(vektorler.len());
        for (satir, v) in veri.chunks_exact_mut(boyut.max(1)).zip(&vektorler) {
            match v {
                Some(v) if v.len() == boyut => {
                    satir.copy_from_slice(v);
                    var.push(true);
                }
                _ => var.push(false),
            }
        }
        var.resize(vektorler.len(), false);
        Self { boyut, veri, var }
    }

    fn len(&self) -> usize {
        self.var.len()
    }

    fn satir(&self, i: usize) -> Option<&[f32]> {
        self.var[i].then(|| &self.veri[i * self.boyut..(i + 1) * self.boyut])
    }
}

/// Nokta çarpımı; 16 ayrı toplayıcı derleyicinin SIMD kullanmasına izin verir
/// (tek toplayıcıda kayan nokta sırası korunmak zorunda olduğundan vektörleştirilemez).
fn nokta(a: &[f32], b: &[f32]) -> f32 {
    const N: usize = 16;
    let mut t = [0.0f32; N];
    let (ap, bp) = (a.chunks_exact(N), b.chunks_exact(N));
    let kalan: f32 = ap
        .remainder()
        .iter()
        .zip(bp.remainder())
        .map(|(x, y)| x * y)
        .sum();
    for (x, y) in ap.zip(bp) {
        let (x, y): (&[f32; N], &[f32; N]) = (x.try_into().unwrap(), y.try_into().unwrap());
        for k in 0..N {
            t[k] += x[k] * y[k];
        }
    }
    t.iter().sum::<f32>() + kalan
}

fn benzerleri_bul(m: &Matris, hedef: usize, en_cok: usize, alt_sinir: f32) -> Vec<AnlamSonucu> {
    let Some(q) = (hedef < m.len()).then(|| m.satir(hedef)).flatten() else {
        return Vec::new();
    };
    let mut sonuclar: Vec<AnlamSonucu> = (0..m.len())
        .filter(|&i| i.abs_diff(hedef) > 1)
        .filter_map(|indeks| {
            let puan = nokta(m.satir(indeks)?, q);
            (puan >= alt_sinir).then_some(AnlamSonucu { indeks, puan })
        })
        .collect();
    sonuclar.sort_by(|a, b| b.puan.total_cmp(&a.puan));
    sonuclar.truncate(en_cok);
    sonuclar
}

/// Yığında en küçük puan üstte dursun diye sıralaması ters çevrilmiş aday.
struct Aday(TekrarCifti);

impl PartialEq for Aday {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o).is_eq()
    }
}
impl Eq for Aday {}
impl PartialOrd for Aday {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Aday {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        o.0.puan
            .total_cmp(&self.0.puan)
            .then((self.0.a, self.0.b).cmp(&(o.0.a, o.0.b)))
    }
}

/// `|i - j| >= 3` olan uygun paragraf çiftlerinden kosinüsü `esik`in üstündekiler, en yüksekten.
///
/// Bütün çiftler denenir (O(n²)): 5.000 paragrafta 12,5 M çift × 2.048 boyut. Uygulama boyut
/// için ("s") derlendiğinden elle yazılmış döngü yavaş kalır (~5 sn); benzerlik matrisi bu
/// yüzden hıza göre derlenen candle/gemm matris çarpımıyla, satır dilimleri hâlinde hesaplanır
/// ve yalnızca en iyi `en_cok` çift bir yığında tutulur.
fn tekrarlari_bul(
    m: &Matris,
    uygun: &[bool],
    esik: f32,
    en_cok: usize,
) -> Result<Vec<TekrarCifti>, String> {
    use candle_core::{Device, Tensor};
    use std::collections::BinaryHeap;
    /// Bir dilimde çarpılan satır sayısı (5.000 paragrafta dilim sonucu ~5 MB).
    const DILIM: usize = 256;
    let hata = |e: candle_core::Error| format!("tekrar araması hesaplanamadı: {e}");
    let indeksler: Vec<usize> = (0..m.len())
        .filter(|&i| uygun.get(i).copied().unwrap_or(false) && m.var[i])
        .collect();
    let k = indeksler.len();
    if en_cok == 0 || k < 2 || m.boyut == 0 {
        return Ok(Vec::new());
    }
    let mut veri = Vec::with_capacity(k * m.boyut);
    for &i in &indeksler {
        veri.extend_from_slice(m.satir(i).unwrap_or_default());
    }
    let u = Tensor::from_vec(veri, (k, m.boyut), &Device::Cpu).map_err(hata)?;
    let mut yigin: BinaryHeap<Aday> = BinaryHeap::with_capacity(en_cok.min(4096) + 1);
    let mut alt = esik;
    for bas in (0..k).step_by(DILIM) {
        let uzunluk = DILIM.min(k - bas);
        // Dilimdeki satırlar yalnızca kendilerinden sonrakilerle karşılaştırılır.
        let sag = u.narrow(0, bas, k - bas).map_err(hata)?;
        let puanlar: Vec<f32> = u
            .narrow(0, bas, uzunluk)
            .and_then(|sol| sol.matmul(&sag.t()?))
            .and_then(|s| s.flatten_all()?.to_vec1())
            .map_err(hata)?;
        let genislik = k - bas;
        for x in 0..uzunluk {
            let a = indeksler[bas + x];
            let satir = &puanlar[x * genislik..(x + 1) * genislik];
            for (y, &puan) in satir.iter().enumerate().skip(x + 1) {
                if puan < alt {
                    continue;
                }
                let b = indeksler[bas + y];
                if b - a < TEKRAR_EN_AZ_ARALIK {
                    continue;
                }
                yigin.push(Aday(TekrarCifti { a, b, puan }));
                if yigin.len() > en_cok {
                    yigin.pop();
                    alt = alt.max(yigin.peek().map_or(esik, |e| e.0.puan));
                }
            }
        }
    }
    let mut hepsi: Vec<TekrarCifti> = yigin.into_vec().into_iter().map(|a| a.0).collect();
    hepsi.sort_by(|x, y| y.puan.total_cmp(&x.puan).then((x.a, x.b).cmp(&(y.a, y.b))));
    Ok(hepsi)
}

/// Bölüm vektörü: paragraf vektörlerinin uzunluk ağırlıklı ortalaması (normalleştirilmiş).
fn bolum_benzerligi_hesapla(
    m: &Matris,
    agirliklar: &[f32],
    bolumler: &[(usize, usize)],
) -> Vec<BolumBenzerligi> {
    let vektorler: Vec<Option<Vec<f32>>> = bolumler
        .iter()
        .map(|&(bas, son)| {
            let mut toplam = vec![0.0f32; m.boyut];
            let mut dolu = false;
            for i in bas..son.min(m.len()) {
                let (Some(v), w) = (m.satir(i), agirliklar.get(i).copied().unwrap_or(1.0)) else {
                    continue;
                };
                toplam.iter_mut().zip(v).for_each(|(t, x)| *t += w * x);
                dolu = true;
            }
            let v = normalle(toplam);
            (dolu && v.iter().any(|x| *x != 0.0)).then_some(v)
        })
        .collect();
    vektorler
        .iter()
        .enumerate()
        .filter_map(|(bolum, v)| {
            let v = v.as_ref()?;
            vektorler
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != bolum)
                .filter_map(|(j, o)| Some((j, nokta(v, o.as_ref()?))))
                .max_by(|x, y| x.1.total_cmp(&y.1))
                .map(|(benzer, puan)| BolumBenzerligi {
                    bolum,
                    benzer,
                    puan,
                })
        })
        .collect()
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

    fn tekrar_bul(m: &Matris, uygun: &[bool], esik: f32, en_cok: usize) -> Vec<TekrarCifti> {
        tekrarlari_bul(m, uygun, esik, en_cok).unwrap()
    }

    fn matris(v: &[Option<Vec<f32>>]) -> Matris {
        Matris::yeni(v.iter().map(|v| v.as_deref()))
    }

    /// Birim vektör: `a` ekseninden `b` eksenine `t` kadar dönmüş (kosinüs = cos t).
    fn yon(boyut: usize, a: usize, b: usize, t: f32) -> Vec<f32> {
        let mut v = vec![0.0; boyut];
        v[a] = t.cos();
        v[b] += t.sin();
        v
    }

    #[test]
    fn nokta_carpimi_her_uzunlukta_dogru() {
        for n in [0, 1, 15, 16, 17, 40, 2048] {
            let a: Vec<f32> = (0..n).map(|i| (i % 7) as f32 - 3.0).collect();
            let b: Vec<f32> = (0..n).map(|i| (i % 5) as f32 * 0.5).collect();
            let beklenen: f32 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
            assert!((nokta(&a, &b) - beklenen).abs() < 1e-3, "{n}");
        }
    }

    #[test]
    fn matris_eksik_ve_bos_vektorler() {
        let m = matris(&[]);
        assert_eq!((m.len(), m.boyut), (0, 0));
        let m = matris(&[None, None]);
        assert_eq!(m.len(), 2);
        assert!(m.satir(0).is_none() && m.satir(1).is_none());
        let m = matris(&[Some(vec![1.0, 2.0]), None, Some(vec![3.0, 4.0])]);
        assert_eq!(m.satir(2), Some(&[3.0, 4.0][..]));
        assert!(m.satir(1).is_none());
    }

    #[test]
    fn benzerler_komsulari_ve_kendini_haric_tutar() {
        // Hepsi aynı yönde; yalnızca uzaklık süzgeci ayırır.
        let v = Some(vec![1.0, 0.0]);
        let m = matris(&[v.clone(), v.clone(), v.clone(), v.clone(), v.clone()]);
        let s = benzerleri_bul(&m, 2, 10, 0.5);
        let mut indeksler: Vec<usize> = s.iter().map(|s| s.indeks).collect();
        indeksler.sort();
        assert_eq!(indeksler, [0, 4]);
        // Baştaki ve sondaki paragraf
        let s: Vec<usize> = benzerleri_bul(&m, 0, 10, 0.5)
            .iter()
            .map(|s| s.indeks)
            .collect();
        assert!(!s.contains(&0) && !s.contains(&1) && s.len() == 3);
        assert_eq!(benzerleri_bul(&m, 4, 10, 0.5).len(), 3);
        // Sınır dışı hedef, boş matris
        assert!(benzerleri_bul(&m, 5, 10, 0.5).is_empty());
        assert!(benzerleri_bul(&matris(&[]), 0, 10, 0.5).is_empty());
    }

    #[test]
    fn benzerler_puana_gore_siralanir_ve_alt_siniri_uygular() {
        let d = 4;
        let m = matris(&[
            Some(yon(d, 0, 1, 0.0)), // hedef
            Some(yon(d, 0, 1, 0.1)), // komşu: sayılmaz
            Some(yon(d, 0, 1, 1.2)), // cos ≈ 0,36: alt sınırın altında
            Some(yon(d, 0, 1, 0.3)), // ≈ 0,955
            None,                    // vektörü yok
            Some(yon(d, 0, 1, 0.6)), // ≈ 0,825
            Some(yon(d, 0, 1, 0.2)), // ≈ 0,98
        ]);
        let s = benzerleri_bul(&m, 0, 10, 0.7);
        assert_eq!(s.iter().map(|s| s.indeks).collect::<Vec<_>>(), [6, 3, 5]);
        assert!((s[0].puan - 0.2f32.cos()).abs() < 1e-5);
        assert_eq!(benzerleri_bul(&m, 0, 2, 0.7).len(), 2);
        assert!(benzerleri_bul(&m, 4, 10, 0.0).is_empty(), "vektörsüz hedef");
    }

    #[test]
    fn tekrarlar_esik_aralik_ve_uygunluk() {
        let d = 8;
        let mut v: Vec<Option<Vec<f32>>> = (0..10)
            .map(|i| Some(yon(d, i % 8, (i + 1) % 8, 0.0)))
            .collect();
        // 1 ile 7 aynı sahne (cos ≈ 0,995), 2 ile 3 de aynı ama komşu.
        v[7] = Some(yon(d, 1, 2, 0.1));
        v[3] = Some(yon(d, 2, 3, 0.05));
        // 0 ile 9 benzer (cos ≈ 0,9); 8'in 0 ile aynı ekseni var ama (i % 8) yüzünden: 8 → eksen 0.
        v[9] = Some(yon(d, 0, 5, 0.45));
        let uygun = vec![true; 10];
        let s = tekrar_bul(&matris(&v), &uygun, 0.85, 10);
        let ciftler: Vec<(usize, usize)> = s.iter().map(|c| (c.a, c.b)).collect();
        // 0 ile 8 aynı (cos 1), 1–7 ≈ 0,995, 0–9 ve 8–9 ≈ 0,9; 2–3 komşu olduğundan yok.
        assert_eq!(ciftler, [(0, 8), (1, 7), (0, 9)]);
        assert!(s.windows(2).all(|w| w[0].puan >= w[1].puan));
        assert!(s
            .iter()
            .all(|c| c.b - c.a >= TEKRAR_EN_AZ_ARALIK && c.puan >= 0.85));
        // 8–9 ikilisi |i-j| = 1 olduğu için sayılmadı. En çok sınırı:
        assert_eq!(tekrar_bul(&matris(&v), &uygun, 0.85, 1).len(), 1);
        // Kısa paragraf (uygun değil) çiftlere girmez.
        let mut uygun2 = uygun.clone();
        uygun2[8] = false;
        let ciftler: Vec<(usize, usize)> = tekrar_bul(&matris(&v), &uygun2, 0.85, 10)
            .iter()
            .map(|c| (c.a, c.b))
            .collect();
        assert_eq!(ciftler, [(1, 7), (0, 9)]);
        // Eşik yükselince yalnızca neredeyse aynılar kalır.
        assert_eq!(tekrar_bul(&matris(&v), &uygun, 0.99, 10).len(), 2);
    }

    #[test]
    fn tekrarlar_bos_ve_kisa_girdi() {
        assert!(tekrar_bul(&matris(&[]), &[], 0.5, 10).is_empty());
        let v = Some(vec![1.0, 0.0]);
        let ucu = [v.clone(), v.clone(), v.clone()];
        assert!(tekrar_bul(&matris(&ucu), &[true; 3], 0.5, 10).is_empty());
        let dort = [v.clone(), v.clone(), v.clone(), v.clone()];
        assert_eq!(tekrar_bul(&matris(&dort), &[true; 4], 0.5, 10).len(), 1);
        assert!(tekrar_bul(&matris(&dort), &[true; 4], 0.5, 0).is_empty());
        assert!(tekrar_bul(&matris(&dort), &[], 0.5, 10).is_empty());
    }

    /// Dilim sınırları (son dilimde tek satır, tam dilim) ve çok büyük `en_cok`.
    #[test]
    fn tekrarlar_dilim_sinirlari_ve_buyuk_en_cok() {
        let d = 8;
        for n in [256usize, 257, 258, 512, 513] {
            let mut v: Vec<Vec<f32>> = (0..n).map(|i| yon(d, i % 4, 4 + i % 4, 1.2)).collect();
            // Her satır öncekilerden farklı olsun diye küçük kaydırma; son satır ilkinin tekrarı.
            for (i, x) in v.iter_mut().enumerate() {
                x[(i / 4) % d] += 0.01 * (i as f32 / n as f32);
                *x = normalle(x.clone());
            }
            v[n - 1] = v[0].clone();
            let m = Matris::yeni(v.iter().map(|v| Some(v.as_slice())));
            let uygun = vec![true; n];
            let s = tekrar_bul(&m, &uygun, 0.9999, usize::MAX);
            assert!(s.iter().any(|c| (c.a, c.b) == (0, n - 1)), "{n}");
            let mut kaba = 0;
            for i in 0..n {
                for j in i + 3..n {
                    if nokta(&v[i], &v[j]) >= 0.9999 {
                        kaba += 1;
                    }
                }
            }
            // gemm ile toplama sırası farklı; eşiğe çok yakın çiftler oynayabilir.
            assert!(
                s.len().abs_diff(kaba) <= kaba / 100 + 2,
                "{n}: {} / {kaba}",
                s.len()
            );
        }
    }

    #[test]
    fn tekrarlar_kaba_hesapla_ayni() {
        // Sözde rastgele vektörler; birkaç gömülü tekrar.
        let d = 32;
        let mut tohum = 12345u64;
        let mut rastgele = || {
            tohum = tohum
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((tohum >> 33) as f32 / (1u64 << 31) as f32) - 0.5
        };
        let mut v: Vec<Vec<f32>> = (0..700)
            .map(|_| normalle((0..d).map(|_| rastgele()).collect()))
            .collect();
        for (a, b) in [(5, 600), (100, 101), (250, 690)] {
            v[b] = v[a].clone();
        }
        let m = Matris::yeni(v.iter().map(|v| Some(v.as_slice())));
        let uygun = vec![true; v.len()];
        let s = tekrar_bul(&m, &uygun, 0.99, 50);
        let mut ciftler: Vec<(usize, usize)> = s.iter().map(|c| (c.a, c.b)).collect();
        ciftler.sort();
        assert_eq!(ciftler, [(5, 600), (250, 690)]);
        // En iyi k: düşük eşikte de en yüksek puanlılar seçilir.
        let s = tekrar_bul(&m, &uygun, -1.0, 20);
        assert_eq!(s.len(), 20);
        let mut kaba: Vec<f32> = Vec::new();
        for i in 0..v.len() {
            for j in i + 3..v.len() {
                kaba.push(nokta(&v[i], &v[j]));
            }
        }
        kaba.sort_by(|a, b| b.total_cmp(a));
        for (c, k) in s.iter().zip(&kaba) {
            assert!((c.puan - k).abs() < 1e-6);
        }
    }

    /// 5.000 paragraf × 2.048 boyut (12,5 M çarpım) süresi:
    /// `cargo test --release --lib tekrar_suresi -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn tekrar_suresi() {
        let (n, d) = (5000, 2048);
        let mut tohum = 1u64;
        let veri: Vec<Vec<f32>> = (0..n)
            .map(|_| {
                normalle(
                    (0..d)
                        .map(|_| {
                            tohum = tohum.wrapping_mul(6364136223846793005).wrapping_add(1);
                            ((tohum >> 40) as f32 / (1u64 << 24) as f32) - 0.5
                        })
                        .collect(),
                )
            })
            .collect();
        let m = Matris::yeni(veri.iter().map(|v| Some(v.as_slice())));
        let uygun = vec![true; n];
        let bas = Instant::now();
        let s = tekrar_bul(&m, &uygun, -1.0, 50);
        eprintln!(
            "{n} paragraf, {d} boyut: {:?} ({} çift)",
            bas.elapsed(),
            s.len()
        );
    }

    #[test]
    fn bolum_benzerligi_agirlikli_ortalama() {
        let d = 4;
        let m = matris(&[
            Some(yon(d, 0, 1, 0.0)), // bölüm 0
            Some(yon(d, 1, 0, 0.0)), // bölüm 0 (kısa)
            Some(yon(d, 2, 3, 0.0)), // bölüm 1
            Some(yon(d, 0, 1, 0.0)), // bölüm 2
            None,                    // bölüm 2 (vektörsüz)
            None,                    // bölüm 3: hiç vektör yok
        ]);
        // Bölüm 0'da uzun paragraf (eksen 0) ağır basar → bölüm 2'ye (eksen 0) benzer.
        let agirlik = [100.0, 1.0, 50.0, 30.0, 10.0, 5.0];
        let s = bolum_benzerligi_hesapla(&m, &agirlik, &[(0, 2), (2, 3), (3, 5), (5, 6)]);
        assert_eq!(s.len(), 3, "{s:?}");
        assert_eq!((s[0].bolum, s[0].benzer), (0, 2));
        let beklenen = 100.0 / (100.0f32 * 100.0 + 1.0).sqrt();
        assert!((s[0].puan - beklenen).abs() < 1e-5, "{s:?}");
        assert_eq!((s[2].bolum, s[2].benzer), (2, 0));
        // Bölüm 1 hepsine dik: yine de en yakını (puan 0) döner.
        assert_eq!(s[1].bolum, 1);
        assert!(s[1].puan.abs() < 1e-6);
        // Ağırlıklar tersine dönünce bölüm 0 eksen 1'e kayar.
        let s = bolum_benzerligi_hesapla(&m, &[1.0, 100.0, 1.0, 1.0, 1.0, 1.0], &[(0, 2), (3, 4)]);
        assert!(s[0].puan < 0.05, "{s:?}");
    }

    #[test]
    fn bolum_benzerligi_tek_bolum_ve_bos() {
        let m = matris(&[Some(vec![1.0, 0.0]), Some(vec![0.0, 1.0])]);
        assert!(bolum_benzerligi_hesapla(&m, &[1.0, 1.0], &[(0, 2)]).is_empty());
        assert!(bolum_benzerligi_hesapla(&m, &[1.0, 1.0], &[]).is_empty());
        assert!(bolum_benzerligi_hesapla(&matris(&[]), &[], &[(0, 0), (0, 0)]).is_empty());
        // Ters ya da taşan aralıklar paniğe yol açmaz.
        let s = bolum_benzerligi_hesapla(&m, &[1.0, 1.0], &[(0, 1), (1, 9), (2, 1)]);
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn kelime_sayimi() {
        assert_eq!(kelime_sayisi(""), 0);
        assert_eq!(kelime_sayisi("— Evet, efendim."), 2);
        assert_eq!(kelime_sayisi("İğne ıslık 1923 — çığlık"), 3);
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

    /// Aynı sahnenin başka sözcüklerle anlatımı, hafif düzeltilmiş hâli ve aynı türden ama
    /// başka bir sahne. (asıl, yeniden anlatım, alakasız)
    const SAHNELER: [(&str, &str, &str); 5] = [
        (
            "Gece yarısı hapishanenin demir kapısı gıcırdayarak açıldı. İki jandarma, elleri arkasından bağlanmış zayıf bir adamı dışarı çıkardı ve onu kollarından tutup siyah arabanın dar kapısından içeri itti. Gökte tek bir yıldız parlıyordu.",
            "Karanlıkta cezaevinin ağır kapısı gürültüyle aralandı. Bilekleri sırtında bağlı, çelimsiz bir mahkûmu iki asker koltuk altlarından kaldırıp kara bir arabaya bindirdiler. Göğün ortasında yalnızca bir yıldız ışıldıyordu.",
            "Sabah erkenden mahkeme salonunun kapıları açıldı. Avukat, dosyalarını koltuğunun altına sıkıştırmış, merdivenleri koşarak çıktı; hâkim henüz gelmemişti ve kâtip pencereden sokağı seyrediyordu.",
        ),
        (
            "İhtiyar esir duvarın dibindeki taşlara çöktü, başını ellerinin arasına aldı. Sırtında yırtık bir çuval, ayakları çıplaktı. Uzun uzun ufka, denizle göğün birleştiği yere baktı; ama görünürde hiçbir gemi yoktu.",
            "Yaşlı tutsak, sur dibindeki moloz yığınına oturup yüzünü avuçlarına gömdü. Üstünde delik deşik bir çul vardı, yalınayaktı. Gözlerini suyun gökle kavuştuğu çizgiye dikti, fakat ufukta tek bir yelken bile seçemedi.",
            "Balıkçılar akşamüstü ağlarını kıyıya serdiler. Çocuklar kumda koşuşuyor, kadınlar sepetlere doldurdukları istavritleri pazara taşımak için eşeklere yüklüyordu.",
        ),
        (
            "Çam ormanının önünde bembeyaz, zarif bir köşk duruyordu. Güneşte mermer gibi parlıyordu. Bahçesini yabani otlar sarmıştı, demir kapısında büyük bir 'Kiralıktır' levhası asılıydı. Sermet Bey gözlerini binadan alamadı.",
            "Sermet Bey, küçük çamlığın önündeki ak, şık yalıya hayranlıkla bakakaldı. Duvarları göz alacak kadar ışıl ışıldı. Tarhları ot basmıştı; bahçe kapısında kocaman bir kiralık ilanı sallanıyordu.",
            "Ahmet Efendi yeni taşındığı apartman dairesinin dar balkonundan sokağı seyrediyordu. Karşı binanın pencerelerinde çamaşırlar asılıydı, aşağıda bir simitçi bağırıyordu.",
        ),
        (
            "Bir sonbahar akşamı küçük yemek odamızda sessizce yemek yiyorduk. Karım billur yemişlikten iri, kırmızı bir elma aldı ve bıçağıyla yavaş yavaş soymaya başladı. Ben de gazetemi bir kenara bırakıp onu seyrettim.",
            "Güz akşamlarından birinde dar sofra odamızda hiç konuşmadan akşam yemeğimizi bitiriyorduk. Eşim kristal meyveliğin içinden kıpkırmızı, iri bir elma seçti, bıçakla ağır ağır kabuğunu çıkardı. Ben gazeteyi bırakıp onu izledim.",
            "Kahvede oturan ihtiyarlar tavla oynuyor, garson tepsideki çay bardaklarını masalara dağıtıyordu. Dışarıda yağmur başlamıştı; yoldan geçenler saçakların altına sığınıyordu.",
        ),
        (
            "Donanma limana girdi. Birkaç bölük asker kasabaya giden yola çıkarıldı. Al bayrak uzaktan dalgalanıyor, yatağanlar ve kalkanlar güneşte parıldıyordu. Halk evlerine kaçışırken davullar gümbürdemeye başladı.",
            "Gemiler koya demir attı ve askerler bölük bölük karaya çıkıp kasaba yoluna dizildi. Kırmızı sancak ta uzaktan görünüyordu; kılıçlarla kalkanlar güneş ışığında parlıyordu. Davullar vurulurken ahali kapılarını kapatıp saklandı.",
            "Okulun bahçesinde öğrenciler bayram için tören provası yapıyordu. Öğretmen düdüğünü çaldı, sıralar düzeldi ve bayrak direğe doğru ağır ağır çekildi.",
        ),
    ];

    fn yuzdelik(puanlar: &mut [f32]) -> String {
        if puanlar.is_empty() {
            return "—".into();
        }
        puanlar.sort_by(|a, b| a.total_cmp(b));
        let p = |q: f64| puanlar[((puanlar.len() - 1) as f64 * q).round() as usize];
        format!(
            "n={} en az={:.3} p50={:.3} p90={:.3} p99={:.3} p99.9={:.3} en çok={:.3}",
            puanlar.len(),
            puanlar[0],
            p(0.5),
            p(0.9),
            p(0.99),
            p(0.999),
            puanlar[puanlar.len() - 1]
        )
    }

    /// Eşik ölçümü (gerçek modelle). `KATIP_ANLAM_MODEL`, `KATIP_LLAMA_SERVER`; isteğe bağlı
    /// `KATIP_ANLAM_DENEME` (`;` ile ayrılmış .txt/.md dosyaları ya da klasörleri, paragraf =
    /// satır) ve `KATIP_ANLAM_DIZIN` (vektör önbelleği kalıcı olsun diye çalışma klasörü).
    /// `cargo test --release --lib esik_olcumu -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn esik_olcumu() {
        let (Ok(model), Ok(ikili)) = (
            std::env::var("KATIP_ANLAM_MODEL"),
            std::env::var("KATIP_LLAMA_SERVER"),
        ) else {
            eprintln!("KATIP_ANLAM_MODEL ve KATIP_LLAMA_SERVER verilmedi");
            return;
        };
        let tmp = tempfile::tempdir().unwrap();
        let dizin = std::env::var("KATIP_ANLAM_DIZIN")
            .map(PathBuf::from)
            .unwrap_or_else(|_| tmp.path().join("anlam"));
        std::fs::create_dir_all(&dizin).unwrap();
        let hedef = dizin.join(ANLAM_MODELI.ad);
        if !hedef.exists() {
            std::fs::hard_link(&model, &hedef)
                .or_else(|_| std::fs::copy(&model, &hedef).map(|_| ()))
                .unwrap();
        }
        let a = Anlam::new(dizin);

        // 1) Yapay çiftler: yeniden anlatım, hafif düzeltme, aynı türden alakasız sahne.
        let mut metinler: Vec<String> = Vec::new();
        for (asil, yeni, alakasiz) in SAHNELER {
            metinler.push(asil.into());
            metinler.push(yeni.into());
            metinler.push(alakasiz.into());
            // Hafif düzeltme: birkaç kelime değişmiş, bir cümle çıkarılmış.
            let mut cumleler: Vec<&str> = asil.split_inclusive(". ").collect();
            cumleler.pop();
            metinler.push(cumleler.concat().replace("bir ", "").replace(" ve ", ", "));
        }
        a.dizinle(&ikili, &metinler).await.unwrap();
        let m = a.matris(&metinler);
        let p = |i: usize, j: usize| nokta(m.satir(i).unwrap(), m.satir(j).unwrap());
        let (mut yeniden, mut hafif, mut alakasiz, mut sahneler_arasi) =
            (vec![], vec![], vec![], vec![]);
        for s in 0..SAHNELER.len() {
            let b = 4 * s;
            yeniden.push(p(b, b + 1));
            alakasiz.push(p(b, b + 2));
            alakasiz.push(p(b + 1, b + 2));
            hafif.push(p(b, b + 3));
            for t in 0..SAHNELER.len() {
                if t != s {
                    sahneler_arasi.push(p(b, 4 * t));
                }
            }
        }
        eprintln!("yeniden anlatım      : {yeniden:.3?}");
        eprintln!("hafif düzeltme       : {hafif:.3?}");
        eprintln!("aynı tür, alakasız   : {alakasiz:.3?}");
        eprintln!("başka sahneler       : {}", yuzdelik(&mut sahneler_arasi));
        assert!(yeniden.iter().all(|&p| p >= TEKRAR_ESIGI), "{yeniden:?}");
        assert!(hafif.iter().all(|&p| p >= TEKRAR_ESIGI), "{hafif:?}");
        assert!(
            alakasiz.iter().all(|&p| p < BENZER_ALT_SINIRI),
            "{alakasiz:?}"
        );
        assert!(sahneler_arasi.iter().all(|&p| p < BENZER_ALT_SINIRI));

        // 2) Gerçek metinlerde doğal dağılım ve ekilmiş tekrarların bulunması.
        let Ok(deneme) = std::env::var("KATIP_ANLAM_DENEME") else {
            return;
        };
        let mut dosyalar: Vec<PathBuf> = Vec::new();
        for yol in deneme
            .split(';')
            .filter(|y| !y.is_empty())
            .map(PathBuf::from)
        {
            if yol.is_dir() {
                let mut d: Vec<PathBuf> = std::fs::read_dir(&yol)
                    .unwrap()
                    .flatten()
                    .map(|e| e.path())
                    .collect();
                d.sort();
                dosyalar.extend(d);
            } else {
                dosyalar.push(yol);
            }
        }
        let mut hikayeler: Vec<Vec<String>> = Vec::new();
        for dosya in &dosyalar {
            let metin = std::fs::read_to_string(dosya).unwrap_or_default();
            let satirlar: Vec<String> = metin
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty() && !s.starts_with('#'))
                .map(String::from)
                .collect();
            if !satirlar.is_empty() {
                hikayeler.push(satirlar);
            }
        }
        let mut kitap: Vec<String> = Vec::new();
        let mut hikaye_no: Vec<usize> = Vec::new();
        for (h, satirlar) in hikayeler.iter().enumerate() {
            kitap.extend(satirlar.iter().cloned());
            hikaye_no.extend(std::iter::repeat_n(h, satirlar.len()));
        }
        a.dizinle(&ikili, &kitap).await.unwrap();
        let m = a.matris(&kitap);
        let uygun: Vec<bool> = kitap
            .iter()
            .map(|p| kelime_sayisi(p) >= TEKRAR_EN_AZ_KELIME)
            .collect();
        let (mut ayni_hikaye, mut farkli_hikaye) = (vec![], vec![]);
        for i in 0..kitap.len() {
            for j in i + TEKRAR_EN_AZ_ARALIK..kitap.len() {
                if !(uygun[i] && uygun[j]) {
                    continue;
                }
                let puan = nokta(m.satir(i).unwrap(), m.satir(j).unwrap());
                if hikaye_no[i] == hikaye_no[j] {
                    ayni_hikaye.push(puan);
                } else {
                    farkli_hikaye.push(puan);
                }
            }
        }
        eprintln!("aynı hikâye (uzak)   : {}", yuzdelik(&mut ayni_hikaye));
        eprintln!("farklı hikâyeler     : {}", yuzdelik(&mut farkli_hikaye));
        let en_iyi = tekrar_bul(&m, &uygun, -1.0, 8);
        for c in &en_iyi {
            let ozet = |i: usize| kitap[i].chars().take(60).collect::<String>();
            eprintln!(
                "  {:.3}  [{}] {}  ~  [{}] {}",
                c.puan,
                c.a,
                ozet(c.a),
                c.b,
                ozet(c.b)
            );
        }

        // Yapay sahneleri kitabın uzak yerlerine ek: asıl başa yakın, yeniden anlatım sona yakın.
        let mut ekli = kitap.clone();
        let n = ekli.len();
        let mut beklenen = Vec::new();
        for (s, (asil, yeni, _)) in SAHNELER.iter().enumerate().rev() {
            ekli.insert(n * (s + 1) / 12, asil.to_string());
            ekli.insert(n * (s + 7) / 12 + 1, yeni.to_string());
        }
        for (s, (asil, yeni, _)) in SAHNELER.iter().enumerate() {
            let i = ekli.iter().position(|p| p == asil).unwrap();
            let j = ekli.iter().position(|p| p == yeni).unwrap();
            beklenen.push((i.min(j), i.max(j), s));
        }
        let bas = Instant::now();
        let bulunan = a.tekrarlar(&ikili, &ekli, 50).await.unwrap();
        eprintln!(
            "eşik {TEKRAR_ESIGI}: {} çift ({:?}); ekilen {} çiftten bulunan:",
            bulunan.len(),
            bas.elapsed(),
            beklenen.len()
        );
        for c in &bulunan {
            let ekilen = beklenen.iter().find(|(i, j, _)| (*i, *j) == (c.a, c.b));
            eprintln!(
                "  {:.3} [{}–{}] {}",
                c.puan,
                c.a,
                c.b,
                ekilen.map_or(
                    "(özgün paragraf ya da kitabın kendi metni)".to_string(),
                    |e| format!("sahne {}", e.2)
                )
            );
        }
        let bulunan_ekli = beklenen
            .iter()
            .filter(|(i, j, _)| bulunan.iter().any(|c| (c.a, c.b) == (*i, *j)))
            .count();
        // Ekilen asıllar hikâyelerdeki özgün paragrafların yeniden yazımıdır; onlarla
        // eşleşmeleri de doğrudur. Yanlış: iki ucu da kitabın kendi metni olan çift.
        let ekli_mi = |i: usize| beklenen.iter().any(|(x, y, _)| *x == i || *y == i);
        let yanlis = bulunan
            .iter()
            .filter(|c| !ekli_mi(c.a) && !ekli_mi(c.b))
            .count();
        eprintln!(
            "ekilenlerden bulunan {bulunan_ekli}/{}, fazladan {yanlis}",
            beklenen.len()
        );
        // Benzeyenler alt sınırı: yeniden anlatım listede, alakasız sahneler dışarıda olmalı.
        for (i, _, s) in &beklenen {
            let b = a.benzerler(&ikili, &ekli, *i, 5).await.unwrap();
            let (_, j, _) = beklenen.iter().find(|(x, _, _)| x == i).unwrap();
            assert!(b.iter().take(3).any(|b| b.indeks == *j), "sahne {s}: {b:?}");
            eprintln!(
                "  benzerler sahne {s}: {:?}",
                b.iter()
                    .map(|b| (b.indeks, (b.puan * 1000.0).round() / 1000.0))
                    .collect::<Vec<_>>()
            );
        }
    }
}
