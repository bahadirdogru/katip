//! Donanım profili: RAM, CPU çekirdekleri, GPU'lar ve bunlardan türetilen öneriler.
//!
//! `get_profile` engelleyici (blocking) çalışır — `nvidia-smi` sürecini başlatabilir.
//! Async bağlamdan `spawn_blocking` ile çağrılmalıdır.

use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

const GIB: u64 = 1024 * 1024 * 1024;
const CACHE_TTL: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GpuInfo {
    pub id: String,
    pub name: String,
    #[serde(rename = "vramMB")]
    pub vram_mb: u64,
    pub backend: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    #[serde(rename = "totalRAMBytes")]
    pub total_ram_bytes: u64,
    #[serde(rename = "availableRAMBytes")]
    pub available_ram_bytes: u64,
    #[serde(rename = "usedRAMBytes")]
    pub used_ram_bytes: u64,
    #[serde(rename = "cpuCores")]
    pub cpu_cores: i32,
    pub gpus: Vec<GpuInfo>,
    #[serde(rename = "recommendedBackend")]
    pub recommended_backend: String,
    #[serde(rename = "hasGPUAcceleration")]
    pub has_gpu_acceleration: bool,
    pub platform: String,
    pub arch: String,
}

static CACHE: Mutex<Option<(Instant, Profile)>> = Mutex::new(None);

/// 30 saniyelik önbellekli donanım profili. Kilit algılama boyunca tutulur; böylece
/// eşzamanlı çağrılar aynı anda birden fazla `nvidia-smi` başlatmaz.
pub fn get_profile() -> Profile {
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, profile)) = cache.as_ref() {
        if at.elapsed() < CACHE_TTL {
            return profile.clone();
        }
    }
    let profile = detect_profile();
    *cache = Some((Instant::now(), profile.clone()));
    profile
}

pub fn refresh_profile() -> Profile {
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    get_profile()
}

/// Mantıksal CPU sayısı (Go'daki `runtime.NumCPU()` karşılığı).
pub fn cpu_cores() -> i32 {
    std::thread::available_parallelism()
        .map(|n| n.get() as i32)
        .unwrap_or(1)
}

/// Go'daki `runtime.GOOS` adlandırması (arayüz bu değerleri bekler).
pub fn platform_name() -> &'static str {
    match std::env::consts::OS {
        "macos" => "darwin",
        other => other,
    }
}

/// Go'daki `runtime.GOARCH` adlandırması.
pub fn arch_name() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        "x86" => "386",
        other => other,
    }
}

fn detect_profile() -> Profile {
    let (total, avail, used) = read_memory();
    let detected = detect_nvidia_gpus();
    build_profile(
        total,
        avail,
        used,
        cpu_cores(),
        detected,
        platform_name(),
        arch_name(),
    )
}

fn build_profile(
    total: u64,
    avail: u64,
    used: u64,
    cores: i32,
    mut gpus: Vec<GpuInfo>,
    platform: &str,
    arch: &str,
) -> Profile {
    let mut backend = "cpu".to_string();
    let mut has_gpu = false;

    if let Some(first) = gpus.first() {
        has_gpu = true;
        backend = first.backend.clone();
    } else if platform == "darwin" && arch == "arm64" {
        has_gpu = true;
        backend = "metal".into();
        gpus = vec![GpuInfo {
            id: "0".into(),
            name: "Apple Silicon (Metal)".into(),
            vram_mb: total / 1024 / 1024 / 2,
            backend: "metal".into(),
        }];
    }

    Profile {
        total_ram_bytes: total,
        available_ram_bytes: avail,
        used_ram_bytes: used,
        cpu_cores: cores,
        gpus,
        recommended_backend: backend,
        has_gpu_acceleration: has_gpu,
        platform: platform.into(),
        arch: arch.into(),
    }
}

/// (toplam, kullanılabilir, kullanılan) bayt. Okunamazsa Go'daki varsayılanlar döner.
fn read_memory() -> (u64, u64, u64) {
    let mut sys = sysinfo::System::new();
    sys.refresh_memory();
    let total = sys.total_memory();
    if total == 0 {
        return (8 * GIB, 4 * GIB, 4 * GIB);
    }
    let mut avail = sys.available_memory();
    if avail == 0 || avail > total {
        avail = total / 2;
    }
    (total, avail, total - avail)
}

/// Yardımcı süreçler için komut; Windows'ta konsol penceresi açmaz.
fn helper_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    cmd.stdin(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn detect_nvidia_gpus() -> Vec<GpuInfo> {
    let output = helper_command("nvidia-smi")
        .args([
            "--query-gpu=index,name,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .output();
    match output {
        Ok(out) if out.status.success() => parse_nvidia_smi(&String::from_utf8_lossy(&out.stdout)),
        _ => Vec::new(),
    }
}

fn parse_nvidia_smi(output: &str) -> Vec<GpuInfo> {
    output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(|line| {
            let mut parts = line.splitn(3, ',');
            let id = parts.next()?.trim();
            let name = parts.next()?.trim();
            let vram = parts.next()?.trim();
            Some(GpuInfo {
                id: id.into(),
                name: name.into(),
                vram_mb: vram.parse().unwrap_or(0),
                backend: "cuda".into(),
            })
        })
        .collect()
}

/// Model boyutunun donanıma sığma durumu: `fits` | `may_be_slow` | `wont_fit`.
pub fn compute_fit_status(model_size_bytes: i64, profile: &Profile) -> &'static str {
    if model_size_bytes <= 0 {
        return "fits";
    }

    let ram_budget = (profile.total_ram_bytes as f64 * 0.80) as i64;
    let size = model_size_bytes;

    if size > ram_budget {
        return "wont_fit";
    }

    if profile.has_gpu_acceleration && !profile.gpus.is_empty() {
        let max_vram = highest_vram_mb(profile) * 1024 * 1024;
        let vram_budget = (max_vram as f64 * 0.80) as i64;
        if size > vram_budget {
            return "may_be_slow";
        }
        return "fits";
    }

    let slow_threshold = (profile.total_ram_bytes as f64 * 0.50) as i64;
    if size > slow_threshold {
        return "may_be_slow";
    }
    "fits"
}

/// Katalogda küçük model yoktur: denenen küçük modeller metni bozduğu için çıkarıldı.
/// Belleği az olan bilgisayarda öneri yine en küçük katalog modelidir; sığıp sığmadığını
/// `compute_fit_status` ayrıca bildirir.
pub fn recommended_model_id(profile: &Profile) -> &'static str {
    let total_gb = profile.total_ram_bytes as f64 / GIB as f64;
    // 16 GB'lik bilgisayarlar 15 GB dolayında bellek bildirir.
    if total_gb < 14.0 {
        "trendyol-8b-t1-q4km"
    } else {
        "gemma4-12b-qat-q4"
    }
}

pub fn optimal_threads_for(cores: i32) -> i32 {
    cores.clamp(1, 8)
}

pub fn optimal_threads(profile: &Profile) -> i32 {
    optimal_threads_for(profile.cpu_cores)
}

pub fn highest_vram_mb(profile: &Profile) -> u64 {
    profile.gpus.iter().map(|g| g.vram_mb).max().unwrap_or(0)
}

/// Kurulum ekranındaki kısa donanım özeti.
pub fn format_hardware_summary(p: &Profile) -> String {
    let total_gb = p.total_ram_bytes as f64 / GIB as f64;
    if p.has_gpu_acceleration {
        if let Some(gpu) = p.gpus.first() {
            return format!(
                "{total_gb:.0} GB RAM, {} ({} MB VRAM)",
                gpu.name, gpu.vram_mb
            );
        }
    }
    if p.recommended_backend == "metal" {
        return format!("{total_gb:.0} GB RAM, Apple Silicon (Metal)");
    }
    format!("{total_gb:.0} GB RAM, CPU modu")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu_profile() -> Profile {
        Profile {
            total_ram_bytes: 16 * GIB,
            available_ram_bytes: 12 * GIB,
            gpus: vec![GpuInfo {
                vram_mb: 8192,
                backend: "cuda".into(),
                ..GpuInfo::default()
            }],
            has_gpu_acceleration: true,
            recommended_backend: "cuda".into(),
            ..Profile::default()
        }
    }

    // --- Go testlerinin karşılıkları ---

    #[test]
    fn compute_fit_status_go_cases() {
        let profile = gpu_profile();
        assert_eq!(compute_fit_status(2 * GIB as i64, &profile), "fits");
        assert_eq!(compute_fit_status(20 * GIB as i64, &profile), "wont_fit");
    }

    #[test]
    fn recommended_model_id_go_cases() {
        let low = Profile {
            total_ram_bytes: 4 * GIB,
            ..Profile::default()
        };
        assert_eq!(recommended_model_id(&low), "trendyol-8b-t1-q4km");
        let high = Profile {
            total_ram_bytes: 32 * GIB,
            ..Profile::default()
        };
        assert_eq!(recommended_model_id(&high), "gemma4-12b-qat-q4");
    }

    #[test]
    fn get_profile_reports_real_hardware() {
        let p = get_profile();
        assert!(p.cpu_cores > 0, "cpu cores should be positive");
        assert!(p.total_ram_bytes > 0, "total ram should be positive");
        assert_eq!(p.used_ram_bytes, p.total_ram_bytes - p.available_ram_bytes);
        assert_eq!(p.has_gpu_acceleration, !p.gpus.is_empty());
        assert_eq!(get_profile(), p, "ikinci çağrı önbellekten gelmeli");
    }

    // --- Ek testler ---

    #[test]
    fn fit_status_boundaries() {
        let gpu = gpu_profile();
        // 8 GB VRAM'in %80'i = 6.4 GB; üstü RAM'e taşar.
        assert_eq!(compute_fit_status(7 * GIB as i64, &gpu), "may_be_slow");
        assert_eq!(compute_fit_status(6 * GIB as i64, &gpu), "fits");
        assert_eq!(compute_fit_status(0, &gpu), "fits");
        assert_eq!(compute_fit_status(-5, &gpu), "fits");

        let cpu = Profile {
            total_ram_bytes: 16 * GIB,
            ..Profile::default()
        };
        assert_eq!(compute_fit_status(4 * GIB as i64, &cpu), "fits");
        assert_eq!(compute_fit_status(9 * GIB as i64, &cpu), "may_be_slow");
        assert_eq!(compute_fit_status(13 * GIB as i64, &cpu), "wont_fit");
    }

    #[test]
    fn fit_status_uses_largest_gpu() {
        let mut p = gpu_profile();
        p.gpus.insert(
            0,
            GpuInfo {
                vram_mb: 2048,
                backend: "cuda".into(),
                ..GpuInfo::default()
            },
        );
        assert_eq!(highest_vram_mb(&p), 8192);
        assert_eq!(compute_fit_status(6 * GIB as i64, &p), "fits");
    }

    #[test]
    fn recommended_model_mid_tier() {
        let mid = Profile {
            total_ram_bytes: 8 * GIB,
            ..Profile::default()
        };
        assert_eq!(recommended_model_id(&mid), "trendyol-8b-t1-q4km");
        let on_alti = Profile {
            total_ram_bytes: 15 * GIB + GIB / 2,
            ..Profile::default()
        };
        assert_eq!(recommended_model_id(&on_alti), "gemma4-12b-qat-q4");
    }

    #[test]
    fn optimal_threads_clamps() {
        assert_eq!(optimal_threads_for(0), 1);
        assert_eq!(optimal_threads_for(1), 1);
        assert_eq!(optimal_threads_for(6), 6);
        assert_eq!(optimal_threads_for(8), 8);
        assert_eq!(optimal_threads_for(32), 8);
    }

    #[test]
    fn parses_nvidia_smi_csv() {
        let out = "0, NVIDIA GeForce RTX 3060, 12288\r\n1, Tesla T4, 15360\n\nbozuk satır\n";
        let gpus = parse_nvidia_smi(out);
        assert_eq!(gpus.len(), 2);
        assert_eq!(
            gpus[0],
            GpuInfo {
                id: "0".into(),
                name: "NVIDIA GeForce RTX 3060".into(),
                vram_mb: 12288,
                backend: "cuda".into(),
            }
        );
        assert_eq!(gpus[1].name, "Tesla T4");
        assert!(parse_nvidia_smi("").is_empty());
    }

    #[test]
    fn build_profile_backends() {
        let cpu = build_profile(16 * GIB, 8 * GIB, 8 * GIB, 8, vec![], "windows", "amd64");
        assert_eq!(cpu.recommended_backend, "cpu");
        assert!(!cpu.has_gpu_acceleration);
        assert!(cpu.gpus.is_empty());

        let mac = build_profile(16 * GIB, 8 * GIB, 8 * GIB, 8, vec![], "darwin", "arm64");
        assert_eq!(mac.recommended_backend, "metal");
        assert!(mac.has_gpu_acceleration);
        assert_eq!(mac.gpus[0].vram_mb, 8192);
        assert_eq!(mac.gpus[0].name, "Apple Silicon (Metal)");

        let nv = build_profile(
            16 * GIB,
            8 * GIB,
            8 * GIB,
            8,
            parse_nvidia_smi("0, RTX 4090, 24564"),
            "linux",
            "amd64",
        );
        assert_eq!(nv.recommended_backend, "cuda");
        assert!(nv.has_gpu_acceleration);
    }

    #[test]
    fn hardware_summary_texts() {
        assert_eq!(
            format_hardware_summary(&build_profile(
                16 * GIB,
                0,
                0,
                8,
                parse_nvidia_smi("0, RTX 3060, 12288"),
                "windows",
                "amd64"
            )),
            "16 GB RAM, RTX 3060 (12288 MB VRAM)"
        );
        assert_eq!(
            format_hardware_summary(&build_profile(8 * GIB, 0, 0, 8, vec![], "linux", "amd64")),
            "8 GB RAM, CPU modu"
        );
        let metal_without_gpu_list = Profile {
            total_ram_bytes: 8 * GIB,
            recommended_backend: "metal".into(),
            ..Profile::default()
        };
        assert_eq!(
            format_hardware_summary(&metal_without_gpu_list),
            "8 GB RAM, Apple Silicon (Metal)"
        );
    }

    #[test]
    fn profile_json_keys_match_contract() {
        let v = serde_json::to_value(gpu_profile()).unwrap();
        let mut keys: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "arch",
                "availableRAMBytes",
                "cpuCores",
                "gpus",
                "hasGPUAcceleration",
                "platform",
                "recommendedBackend",
                "totalRAMBytes",
                "usedRAMBytes"
            ]
        );
        let mut gpu_keys: Vec<_> = v["gpus"][0].as_object().unwrap().keys().cloned().collect();
        gpu_keys.sort();
        assert_eq!(gpu_keys, ["backend", "id", "name", "vramMB"]);
    }
}
