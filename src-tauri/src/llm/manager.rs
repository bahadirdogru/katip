//! llama-server alt sürecinin yaşam döngüsü: başlatma, çıktıyı halka arabelleğe
//! alma, sağlık denetimi, hata sınıflandırma ve durdurma.

use std::path::Path;
use std::process::{ExitStatus, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::{Child, Command};

use super::client::health_ok;

const LOG_CAPACITY: usize = 8192;
/// Büyük modeller soğuk diskten bir dakikadan uzun sürede yüklenir (Gemma 4 12B: 64 sn ölçüldü).
const STARTUP_TIMEOUT: Duration = Duration::from_secs(180);
const STARTUP_POLL: Duration = Duration::from_secs(2);
const EXIT_POLL: Duration = Duration::from_millis(200);
const STOP_TIMEOUT: Duration = Duration::from_secs(5);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Son `max` baytı tutan arabellek (llama-server çıktısı için).
pub struct RingBuffer {
    buf: Mutex<Vec<u8>>,
    max: usize,
}

impl RingBuffer {
    pub fn new(max: usize) -> Self {
        Self {
            buf: Mutex::new(Vec::with_capacity(max)),
            max,
        }
    }

    pub fn write(&self, data: &[u8]) {
        let mut buf = lock(&self.buf);
        buf.extend_from_slice(data);
        if buf.len() > self.max {
            let excess = buf.len() - self.max;
            buf.drain(..excess);
        }
    }

    /// İçerik; baştaki yarım kalmış UTF-8 karakteri yer tutucuyla değiştirilir.
    pub fn contents(&self) -> String {
        String::from_utf8_lossy(&lock(&self.buf)).into_owned()
    }

    pub fn reset(&self) {
        lock(&self.buf).clear();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub binary_path: String,
    pub model_path: String,
    pub host: String,
    pub port: u16,
    pub ctx_size: u32,
    pub threads: i32,
    /// 0 = GPU kullanma, negatif = tüm katmanlar.
    pub gpu_layers: i32,
}

/// llama-server komut satırı argümanları.
pub fn build_args(cfg: &ServerConfig) -> Vec<String> {
    let mut args = vec![
        "-m".to_string(),
        cfg.model_path.clone(),
        "--host".to_string(),
        cfg.host.clone(),
        "--port".to_string(),
        cfg.port.to_string(),
        "-c".to_string(),
        cfg.ctx_size.to_string(),
        "-t".to_string(),
        cfg.threads.to_string(),
        // Düşünen modeller (Qwen3 tabanlılar, ör. Trendyol-LLM-8B-T1) düşünmeye ayrılan
        // belirteçleri tüketip boş yanıt döndürebiliyor; düzeltme işinde düşünme kapatılır.
        "--reasoning-budget".to_string(),
        "0".to_string(),
    ];
    if cfg.gpu_layers != 0 {
        let ngl = if cfg.gpu_layers < 0 {
            999
        } else {
            cfg.gpu_layers
        };
        args.push("-ngl".to_string());
        args.push(ngl.to_string());
    }
    args
}

/// Go'daki `exec.ExitError` metnine benzer çıkış açıklaması.
fn describe_exit(status: ExitStatus) -> String {
    match status.code() {
        Some(code) => format!("exit status {code}"),
        None => status.to_string(),
    }
}

/// Süreç beklenmedik biçimde kapandığında günlüğe bakıp kullanıcıya anlamlı,
/// arayüzün tanıdığı kod önekli bir hata üretir.
pub fn analyze_server_log(log: &str, exit: &str) -> String {
    let log = log.to_lowercase();
    let has = |needle: &str| log.contains(needle);

    if has("failed to allocate")
        || has("unable to allocate")
        || has("out of memory")
        || has("alloc_tensor_range: failed")
    {
        return "BELLEK_YETERSIZ: Model için yeterli RAM yok. Açık programları kapatıp yeniden deneyin ya da daha küçük bir model seçin.".into();
    }

    if has("failed to load model") {
        if has("not a valid gguf file") || has("invalid magic") {
            return "MODEL_BOZUK: Model dosyası bozuk veya geçersiz. Modeli silip yeniden indirin."
                .into();
        }
        return "MODEL_YÜKLENEMEDI: Model dosyası yüklenemedi. Dosyanın doğru bir GGUF model olduğundan emin olun.".into();
    }

    if has("address already in use") || has("bind failed") {
        return "PORT_KULLANILIYOR: Sunucu portu zaten başka bir uygulama tarafından kullanılıyor. Portu değiştirin veya diğer uygulamayı kapatın.".into();
    }

    if has("model file not found") || has("no such file") {
        return "MODEL_BULUNAMADI: Model dosyası belirtilen yolda bulunamadı. Dosya yolunu kontrol edin.".into();
    }

    format!("Süreç sonlandı: {exit}")
}

#[derive(Default)]
struct State {
    child: Option<Child>,
    running: bool,
    /// Kullanıcı durdurmayı istedi; çıkış hata sayılmaz.
    stopping: bool,
    last_error: String,
    /// Her başlatmada artar; eski izleme görevleri yeni süreci etkilemez.
    generation: u64,
}

struct Inner {
    state: Mutex<State>,
    log: RingBuffer,
}

#[derive(Clone)]
pub struct Manager {
    inner: Arc<Inner>,
}

impl Default for Manager {
    fn default() -> Self {
        Self::new()
    }
}

impl Manager {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Inner {
                state: Mutex::new(State::default()),
                log: RingBuffer::new(LOG_CAPACITY),
            }),
        }
    }

    pub fn is_running(&self) -> bool {
        lock(&self.inner.state).running
    }

    pub fn last_error(&self) -> String {
        lock(&self.inner.state).last_error.clone()
    }

    pub fn log(&self) -> String {
        self.inner.log.contents()
    }

    /// llama-server'ı başlatır. Tokio çalışma zamanı içinde çağrılmalıdır.
    pub fn start(&self, cfg: ServerConfig) -> Result<(), String> {
        let mut state = lock(&self.inner.state);

        if state.running {
            return Err("llama-server zaten çalışıyor".into());
        }
        if !Path::new(&cfg.binary_path).is_file() {
            return Err(format!(
                "llama-server binary bulunamadı: {}",
                cfg.binary_path
            ));
        }
        if !Path::new(&cfg.model_path).is_file() {
            return Err(format!("model dosyası bulunamadı: {}", cfg.model_path));
        }

        state.last_error.clear();
        state.stopping = false;
        self.inner.log.reset();

        let mut cmd = Command::new(&cfg.binary_path);
        cmd.args(build_args(&cfg))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = match cmd.spawn() {
            Ok(child) => child,
            Err(e) => {
                state.last_error = e.to_string();
                return Err(format!("llama-server başlatılamadı: {e}"));
            }
        };

        if let Some(stdout) = child.stdout.take() {
            self.pump_output(stdout);
        }
        if let Some(stderr) = child.stderr.take() {
            self.pump_output(stderr);
        }

        state.generation += 1;
        let generation = state.generation;
        state.child = Some(child);
        state.running = true;
        drop(state);

        self.watch_exit(generation);
        self.wait_for_startup(generation, &cfg.host, cfg.port);
        Ok(())
    }

    fn pump_output(&self, mut reader: impl AsyncRead + Unpin + Send + 'static) {
        let inner = self.inner.clone();
        tokio::spawn(async move {
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf).await {
                    Ok(0) | Err(_) => break,
                    Ok(n) => inner.log.write(&buf[..n]),
                }
            }
        });
    }

    /// Sürecin kendiliğinden kapanmasını izler ve hatayı sınıflandırır.
    fn watch_exit(&self, generation: u64) {
        let inner = self.inner.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(EXIT_POLL).await;
                let status = {
                    let mut state = lock(&inner.state);
                    if state.generation != generation {
                        return;
                    }
                    let Some(child) = state.child.as_mut() else {
                        return;
                    };
                    match child.try_wait() {
                        Ok(Some(status)) => status,
                        Ok(None) => continue,
                        Err(_) => return,
                    }
                };

                // Çıktı okuyucularının son satırları arabelleğe yazmasına fırsat ver.
                tokio::time::sleep(Duration::from_millis(150)).await;

                let mut state = lock(&inner.state);
                if state.generation != generation {
                    return;
                }
                state.child = None;
                state.running = false;
                if !state.stopping && !status.success() {
                    state.last_error =
                        analyze_server_log(&inner.log.contents(), &describe_exit(status));
                }
                return;
            }
        });
    }

    /// Sunucu `/health` 200 dönene kadar bekler; süre dolarsa hata kaydeder.
    fn wait_for_startup(&self, generation: u64, host: &str, port: u16) {
        let inner = self.inner.clone();
        let endpoint = format!("http://{host}:{port}");
        tokio::spawn(async move {
            let http = reqwest::Client::builder()
                .timeout(Duration::from_secs(2))
                .no_proxy()
                .build()
                .unwrap_or_default();
            let deadline = Instant::now() + STARTUP_TIMEOUT;
            let still_ours = |inner: &Inner| {
                let state = lock(&inner.state);
                state.generation == generation && state.running
            };

            while Instant::now() < deadline {
                if !still_ours(&inner) {
                    return;
                }
                if health_ok(&http, &endpoint).await {
                    return;
                }
                tokio::time::sleep(STARTUP_POLL).await;
            }

            let mut state = lock(&inner.state);
            if state.generation == generation && state.running {
                state.last_error = "Sunucu 3 dakika içinde hazır olmadı".into();
            }
        });
    }

    /// Süreci durdurur: Unix'te önce SIGTERM, 5 saniye içinde kapanmazsa (ve
    /// Windows'ta doğrudan) zorla sonlandırır.
    pub async fn stop(&self) -> Result<(), String> {
        let generation = {
            let mut state = lock(&self.inner.state);
            let running = state.running;
            let Some(child) = state.child.as_mut() else {
                return Ok(());
            };
            if !running {
                return Ok(());
            }
            if !terminate(child) {
                if let Err(e) = child.start_kill() {
                    // Süreç zaten bitmişse hata değildir.
                    if !matches!(child.try_wait(), Ok(Some(_))) {
                        return Err(format!("süreç sonlandırılamadı: {e}"));
                    }
                }
            }
            state.stopping = true;
            state.generation
        };

        let deadline = Instant::now() + STOP_TIMEOUT;
        loop {
            {
                let mut state = lock(&self.inner.state);
                if state.generation != generation {
                    return Ok(());
                }
                let exited = match state.child.as_mut() {
                    None => true,
                    Some(child) => !matches!(child.try_wait(), Ok(None)),
                };
                if exited || Instant::now() >= deadline {
                    if let Some(mut child) = state.child.take() {
                        if !exited {
                            let _ = child.start_kill();
                        }
                        // `kill_on_drop` kalan süreci temizler.
                    }
                    state.running = false;
                    return Ok(());
                }
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// Uygulama kapanırken eşzamanlı (async olmayan) zorla sonlandırma.
    pub fn kill_blocking(&self) {
        let mut state = lock(&self.inner.state);
        state.stopping = true;
        state.running = false;
        state.generation += 1;
        if let Some(mut child) = state.child.take() {
            let _ = child.start_kill();
            let deadline = Instant::now() + Duration::from_secs(2);
            while Instant::now() < deadline {
                if !matches!(child.try_wait(), Ok(None)) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

/// Nazik sonlandırma isteği gönderir; gönderilemediyse `false` döner.
#[cfg(unix)]
fn terminate(child: &mut Child) -> bool {
    match child.id() {
        // SAFETY: `kill` yalnızca henüz beklenmemiş (reap edilmemiş) kendi alt
        // sürecimizin PID'sine sinyal gönderir.
        Some(pid) => unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) == 0 },
        None => false,
    }
}

/// Windows'ta SIGTERM karşılığı yoktur; Go sürümü gibi doğrudan sonlandırılır.
#[cfg(not(unix))]
fn terminate(child: &mut Child) -> bool {
    child.start_kill().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> ServerConfig {
        ServerConfig {
            binary_path: "llama-server".into(),
            model_path: "model.gguf".into(),
            host: "127.0.0.1".into(),
            port: 8089,
            ctx_size: 4096,
            threads: 6,
            gpu_layers: -1,
        }
    }

    #[test]
    fn args_match_go() {
        assert_eq!(
            build_args(&cfg()),
            [
                "-m",
                "model.gguf",
                "--host",
                "127.0.0.1",
                "--port",
                "8089",
                "-c",
                "4096",
                "-t",
                "6",
                "--reasoning-budget",
                "0",
                "-ngl",
                "999"
            ]
        );
        let cpu = ServerConfig {
            gpu_layers: 0,
            ..cfg()
        };
        assert_eq!(build_args(&cpu).len(), 12);
        assert!(!build_args(&cpu).contains(&"-ngl".to_string()));
        let partial = ServerConfig {
            gpu_layers: 20,
            ..cfg()
        };
        assert_eq!(build_args(&partial)[12..], ["-ngl", "20"]);
    }

    #[test]
    fn ring_buffer_keeps_tail() {
        let ring = RingBuffer::new(8);
        ring.write(b"abc");
        assert_eq!(ring.contents(), "abc");
        ring.write(b"defgh");
        assert_eq!(ring.contents(), "abcdefgh");
        ring.write(b"ij");
        assert_eq!(ring.contents(), "cdefghij");
        ring.write(b"0123456789ABCDEF");
        assert_eq!(ring.contents(), "89ABCDEF");
        ring.reset();
        assert_eq!(ring.contents(), "");
    }

    #[test]
    fn ring_buffer_tolerates_cut_utf8() {
        let ring = RingBuffer::new(5);
        ring.write("çğışö".as_bytes()); // 10 bayt → son 5 bayt, ilk karakter yarım
        let text = ring.contents();
        assert!(text.ends_with("şö"), "{text}");
    }

    #[test]
    fn log_analysis_classifies_errors() {
        let exit = "exit status 1";
        for log in [
            "ggml_backend: Failed to allocate buffer of size 5000000000",
            "error: unable to allocate memory",
            "CUDA error: out of memory",
            "alloc_tensor_range: failed to allocate CPU buffer",
        ] {
            assert!(
                analyze_server_log(log, exit).starts_with("BELLEK_YETERSIZ: "),
                "{log}"
            );
        }
        assert!(analyze_server_log(
            "gguf_init_from_file: invalid magic characters\nllama_model_load: error\nmain: Failed to load model",
            exit
        )
        .starts_with("MODEL_BOZUK: "));
        assert!(
            analyze_server_log("error: not a valid GGUF file\nfailed to load model", exit)
                .starts_with("MODEL_BOZUK: ")
        );
        assert!(
            analyze_server_log("srv load_model: failed to load model, 'x.gguf'", exit)
                .starts_with("MODEL_YÜKLENEMEDI: ")
        );
        assert!(analyze_server_log("bind: Address already in use", exit)
            .starts_with("PORT_KULLANILIYOR: "));
        assert!(
            analyze_server_log("couldn't bind HTTP server socket, bind failed", exit)
                .starts_with("PORT_KULLANILIYOR: ")
        );
        assert!(analyze_server_log("error: model file not found", exit)
            .starts_with("MODEL_BULUNAMADI: "));
        assert!(
            analyze_server_log("open x.gguf: No such file or directory", exit)
                .starts_with("MODEL_BULUNAMADI: ")
        );
        assert_eq!(
            analyze_server_log("sıradan çıktı", exit),
            "Süreç sonlandı: exit status 1"
        );
        assert_eq!(
            analyze_server_log("", "exit status 3"),
            "Süreç sonlandı: exit status 3"
        );
        // Öncelik: bellek hatası, model yükleme hatasından önce gelir.
        assert!(
            analyze_server_log("out of memory\nfailed to load model", exit)
                .starts_with("BELLEK_YETERSIZ: ")
        );
    }

    #[test]
    fn start_validates_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let manager = Manager::new();
        let missing_bin = tmp.path().join("yok.exe");
        let err = manager
            .start(ServerConfig {
                binary_path: missing_bin.to_string_lossy().into_owned(),
                ..cfg()
            })
            .unwrap_err();
        assert!(err.starts_with("llama-server binary bulunamadı: "), "{err}");

        let bin = tmp.path().join("llama-server.exe");
        std::fs::write(&bin, "x").unwrap();
        let err = manager
            .start(ServerConfig {
                binary_path: bin.to_string_lossy().into_owned(),
                model_path: tmp.path().join("yok.gguf").to_string_lossy().into_owned(),
                ..cfg()
            })
            .unwrap_err();
        assert!(err.starts_with("model dosyası bulunamadı: "), "{err}");
        assert!(!manager.is_running());
        assert_eq!(manager.last_error(), "");
    }

    /// Gerçek bir alt süreçle (sahte "llama-server" olarak kabuk) yaşam döngüsü.
    fn fake_server(dir: &Path, script_body: &str) -> ServerConfig {
        let model = dir.join("model.gguf");
        std::fs::write(&model, "gguf").unwrap();
        #[cfg(windows)]
        let binary = {
            let path = dir.join("fake-llama.cmd");
            std::fs::write(&path, format!("@echo off\r\n{script_body}\r\n")).unwrap();
            path
        };
        #[cfg(unix)]
        let binary = {
            use std::os::unix::fs::PermissionsExt;
            let path = dir.join("fake-llama.sh");
            std::fs::write(&path, format!("#!/bin/sh\n{script_body}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            path
        };
        ServerConfig {
            binary_path: binary.to_string_lossy().into_owned(),
            model_path: model.to_string_lossy().into_owned(),
            // Sağlık denetimi kimseye ulaşmasın diye kapalı bir port.
            port: 1,
            ..cfg()
        }
    }

    async fn wait_until(what: &str, cond: impl Fn() -> bool) {
        let started = Instant::now();
        while !cond() {
            assert!(
                started.elapsed() < Duration::from_secs(15),
                "zaman aşımı: {what}"
            );
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    }

    #[tokio::test]
    async fn crash_is_detected_and_classified() {
        let tmp = tempfile::tempdir().unwrap();
        let script = if cfg!(windows) {
            "echo error: bind failed, Address already in use 1>&2\r\nexit /b 1"
        } else {
            "echo 'error: bind failed, Address already in use' 1>&2\nexit 1"
        };
        let manager = Manager::new();
        manager.start(fake_server(tmp.path(), script)).unwrap();
        wait_until("süreç kapanmalı", || !manager.is_running()).await;
        assert!(
            manager.last_error().starts_with("PORT_KULLANILIYOR: "),
            "{} / log: {}",
            manager.last_error(),
            manager.log()
        );
        assert!(manager.log().contains("bind failed"));
        // Kapanmış süreci durdurmak hata değildir.
        manager.stop().await.unwrap();
    }

    #[tokio::test]
    async fn unclassified_crash_reports_exit_status() {
        let tmp = tempfile::tempdir().unwrap();
        let script = if cfg!(windows) { "exit /b 3" } else { "exit 3" };
        let manager = Manager::new();
        manager.start(fake_server(tmp.path(), script)).unwrap();
        wait_until("süreç kapanmalı", || !manager.is_running()).await;
        assert_eq!(manager.last_error(), "Süreç sonlandı: exit status 3");
    }

    #[tokio::test]
    async fn stop_terminates_running_process_without_error() {
        let tmp = tempfile::tempdir().unwrap();
        let script = if cfg!(windows) {
            // Tek süreçte kalan döngü: alt süreç (ping vb.) başlatılırsa cmd.exe
            // öldürüldüğünde yetim kalır ve devralınan boruları açık tutar.
            "echo hazir\r\n:bekle\r\ngoto bekle"
        } else {
            "echo hazir\nexec sleep 60"
        };
        let manager = Manager::new();
        let cfg = fake_server(tmp.path(), script);
        manager.start(cfg.clone()).unwrap();
        assert!(manager.is_running());
        assert_eq!(
            manager.start(cfg.clone()).unwrap_err(),
            "llama-server zaten çalışıyor"
        );
        wait_until("çıktı okunmalı", || manager.log().contains("hazir")).await;

        let started = Instant::now();
        manager.stop().await.unwrap();
        assert!(started.elapsed() < Duration::from_secs(8));
        assert!(!manager.is_running());
        // Kullanıcının durdurması hata olarak kaydedilmez.
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert_eq!(manager.last_error(), "");

        // Yeniden başlatılabilir; kapanışta eşzamanlı sonlandırma çalışır.
        manager.start(cfg).unwrap();
        assert!(manager.is_running());
        manager.kill_blocking();
        assert!(!manager.is_running());
        assert_eq!(manager.last_error(), "");
    }
}
