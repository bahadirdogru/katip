//! llama-server indirme/kurulum ve devam ettirilebilir (HTTP Range) dosya indirme.

use std::io::Read;
use std::path::{Path, PathBuf};

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;

use super::{error_chain, HTTP};
use crate::{hardware, paths};

const GITHUB_API_LATEST: &str = "https://api.github.com/repos/ggml-org/llama.cpp/releases/latest";
const GITHUB_API_TAGS: &str = "https://api.github.com/repos/ggml-org/llama.cpp/releases/tags/";
/// Kararlı sürümlerde ikili dosyalar yerine, onları barındıran derleme etiketini
/// (ör. `b12774`) içeren bu küçük dosya yayımlanır.
const NIGHTLY_TAG_ASSET: &str = "nightly-tag.txt";

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct GithubRelease {
    pub tag_name: String,
    pub assets: Vec<GithubAsset>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct GithubAsset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub status: String,
    /// 0-100; hata durumunda -1.
    pub percent: i32,
    pub downloaded: u64,
    pub total: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error: String,
}

impl DownloadProgress {
    pub fn new(status: impl Into<String>, percent: i32, downloaded: u64, total: u64) -> Self {
        Self {
            status: status.into(),
            percent,
            downloaded,
            total,
            error: String::new(),
        }
    }

    pub fn starting() -> Self {
        Self::new("Başlatılıyor...", 0, 0, 0)
    }

    pub fn failed(error: &str) -> Self {
        Self {
            status: format!("Hata: {error}"),
            percent: -1,
            downloaded: 0,
            total: 0,
            error: error.to_owned(),
        }
    }
}

pub type ProgressFn = dyn Fn(DownloadProgress) + Send + Sync;

pub fn is_llama_server_installed() -> bool {
    paths::llama_server_path().is_file()
}

fn is_supported_archive(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".zip") || lower.ends_with(".tar.gz") || lower.ends_with(".tgz")
}

fn is_cuda_runtime(name: &str) -> bool {
    name.starts_with("cudart-")
}

/// llama-server dizininde daha önce indirilmiş arşivler (en yenisi başta).
fn existing_archives(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .filter(|e| is_supported_archive(&e.file_name().to_string_lossy()))
        .map(|e| {
            let modified = e
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            (modified, e.path())
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    found.into_iter().map(|(_, path)| path).collect()
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Yeniden açılabilecek llama-server arşivi (CUDA çalışma zamanı arşivleri hariç).
pub fn find_existing_archive_in(dir: &Path) -> Option<PathBuf> {
    existing_archives(dir)
        .into_iter()
        .find(|p| !is_cuda_runtime(&file_name_of(p)))
}

pub fn find_existing_archive() -> Option<PathBuf> {
    find_existing_archive_in(&paths::llama_server_dir())
}

/// Daha önce indirilmiş arşivi yeniden açar (ağ gerekmez).
pub fn reextract_existing() -> Result<(), String> {
    let dir = paths::llama_server_dir();
    let main = find_existing_archive_in(&dir)
        .ok_or_else(|| "indirilen zip dosyası bulunamadı, önce indirmeniz gerekiyor".to_string())?;
    extract_llama_archive(&main, &dir, true).map_err(|e| format!("arşiv açılamadı: {e}"))?;
    if file_name_of(&main).contains("-cuda-") {
        for runtime in existing_archives(&dir)
            .into_iter()
            .filter(|p| is_cuda_runtime(&file_name_of(p)))
        {
            extract_llama_archive(&runtime, &dir, false)
                .map_err(|e| format!("arşiv açılamadı: {e}"))?;
        }
    }
    Ok(())
}

/// Sürüm dosyası adında aranacak platform kalıbı. `os`/`arch` Go adlandırmasıyladır
/// (`windows`/`linux`/`darwin`, `amd64`/`arm64`).
pub fn find_asset_name(backend: &str, os: &str, arch: &str) -> &'static str {
    match (backend, os, arch) {
        ("cuda", "windows", "amd64") => return "win-cuda-x64",
        ("cuda", "linux", "amd64") => return "ubuntu-cuda-x64",
        ("vulkan", "windows", "amd64") => return "win-vulkan-x64",
        ("vulkan", "linux", "amd64") => return "ubuntu-vulkan-x64",
        ("metal", "darwin", "arm64") => return "macos-arm64",
        _ => {}
    }

    // CPU fallback
    match (os, arch) {
        ("windows", "amd64") => "win-cpu-x64",
        ("windows", "arm64") => "win-cpu-arm64",
        ("darwin", "arm64") => "macos-arm64",
        ("darwin", "amd64") => "macos-x64",
        ("linux", "amd64") => "ubuntu-x64",
        ("linux", "arm64") => "ubuntu-arm64",
        _ => "win-cpu-x64",
    }
}

fn asset_matches(name: &str, pattern: &str) -> bool {
    if name.contains(pattern) {
        return true;
    }
    // CUDA dosyaları sürüm numarası taşır: `win-cuda-x64` → `win-cuda-12.4-x64`.
    if let Some((os_part, arch_part)) = pattern.split_once("-cuda-") {
        return name.contains(&format!("{os_part}-cuda-"))
            && (name.contains(&format!("-{arch_part}.")) || name.ends_with(arch_part));
    }
    false
}

/// Verilen backend için sürümdeki uygun arşivi seçer.
pub fn select_asset<'a>(
    assets: &'a [GithubAsset],
    backend: &str,
    os: &str,
    arch: &str,
) -> Option<&'a GithubAsset> {
    let pattern = find_asset_name(backend, os, arch);
    let cpu_build = backend == "cpu" || backend.is_empty();
    assets.iter().find(|asset| {
        let name = asset.name.as_str();
        if !is_supported_archive(name) || is_cuda_runtime(name) || !asset_matches(name, pattern) {
            return false;
        }
        // CPU build: exclude GPU variants
        !(cpu_build
            && [
                "cuda", "vulkan", "sycl", "hip", "rocm", "opencl", "openvino",
            ]
            .iter()
            .any(|gpu| name.contains(gpu)))
    })
}

/// CUDA derlemesinin ihtiyaç duyduğu çalışma zamanı DLL arşivi
/// (`cudart-llama-bin-win-cuda-12.4-x64.zip`).
pub fn select_cuda_runtime<'a>(
    assets: &'a [GithubAsset],
    main: &GithubAsset,
) -> Option<&'a GithubAsset> {
    let start = main.name.find("-bin-")? + 1;
    let suffix = &main.name[start..];
    if !suffix.contains("-cuda-") {
        return None;
    }
    assets.iter().find(|a| {
        is_cuda_runtime(&a.name) && is_supported_archive(&a.name) && a.name.ends_with(suffix)
    })
}

/// `auto`/boş tercih için donanıma göre backend seçer. Engelleyicidir
/// (`hardware::get_profile`).
pub fn resolve_backend(preferred: &str) -> String {
    if !preferred.is_empty() && preferred != "auto" {
        return preferred.to_owned();
    }
    let profile = hardware::get_profile();
    if profile.has_gpu_acceleration {
        profile.recommended_backend
    } else {
        "cpu".into()
    }
}

async fn fetch_release(url: &str) -> Result<GithubRelease, String> {
    let resp = HTTP
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("GitHub API'ye bağlanılamadı: {}", error_chain(&e)))?;
    let status = resp.status().as_u16();
    if status == 403 || status == 429 {
        // Kimliksiz GitHub API çağrıları IP başına saatte 60 ile sınırlıdır.
        return Err(format!(
            "GitHub API istek sınırı aşıldı, lütfen bir süre sonra tekrar deneyin (HTTP {status})"
        ));
    }
    if !resp.status().is_success() {
        return Err(format!("GitHub API hatası: HTTP {status}"));
    }
    resp.json()
        .await
        .map_err(|e| format!("sürüm bilgisi okunamadı: {}", error_chain(&e)))
}

/// Kararlı sürümün işaret ettiği ikili derleme sürümünü getirir (varsa).
async fn fetch_nightly_release(latest: &GithubRelease) -> Option<GithubRelease> {
    let pointer = latest.assets.iter().find(|a| a.name == NIGHTLY_TAG_ASSET)?;
    let resp = HTTP.get(&pointer.browser_download_url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let text = resp.text().await.ok()?;
    let tag = text.trim();
    let valid = !tag.is_empty()
        && tag.len() <= 64
        && tag
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if !valid {
        return None;
    }
    fetch_release(&format!("{GITHUB_API_TAGS}{tag}")).await.ok()
}

/// Dosya aranacak sürümler: en son kararlı sürüm ve — ikili dosyaları kendisi
/// taşımıyorsa — işaret ettiği derleme sürümü.
async fn fetch_candidate_releases(
    backend: &str,
    os: &str,
    arch: &str,
) -> Result<Vec<GithubRelease>, String> {
    let latest = fetch_release(GITHUB_API_LATEST).await?;
    let mut releases = vec![latest];
    if select_asset(&releases[0].assets, backend, os, arch).is_none() {
        if let Some(nightly) = fetch_nightly_release(&releases[0]).await {
            releases.push(nightly);
        }
    }
    Ok(releases)
}

struct Selection<'a> {
    release: &'a GithubRelease,
    main: &'a GithubAsset,
    runtime: Option<&'a GithubAsset>,
}

/// İstenen backend için, yoksa CPU için uygun dosyayı arar.
fn select_from_releases<'a>(
    releases: &'a [GithubRelease],
    backend: &str,
    os: &str,
    arch: &str,
) -> Option<Selection<'a>> {
    let mut backends = vec![backend];
    if backend != "cpu" {
        backends.push("cpu");
    }
    for wanted in backends {
        for release in releases {
            if let Some(main) = select_asset(&release.assets, wanted, os, arch) {
                return Some(Selection {
                    release,
                    main,
                    runtime: select_cuda_runtime(&release.assets, main),
                });
            }
        }
    }
    None
}

/// llama-server'ı GitHub'dan indirip veri dizinine kurar.
pub async fn download_llama_server(backend: &str, report: &ProgressFn) -> Result<(), String> {
    report(DownloadProgress::new("Sürüm bilgisi alınıyor...", 0, 0, 0));

    let os = hardware::platform_name();
    let arch = hardware::arch_name();

    let releases = fetch_candidate_releases(backend, os, arch).await?;

    let Some(selection) = select_from_releases(&releases, backend, os, arch) else {
        return Err(format!(
            "platformunuz için uygun binary bulunamadı ({})",
            find_asset_name(backend, os, arch)
        ));
    };

    let assets: Vec<&GithubAsset> = std::iter::once(selection.main)
        .chain(selection.runtime)
        .collect();
    let total: u64 = assets.iter().map(|a| a.size).sum();
    report(DownloadProgress::new(
        format!(
            "{} indiriliyor ({} MB)...",
            selection.release.tag_name,
            total / 1024 / 1024
        ),
        5,
        0,
        total,
    ));

    let dest_dir = paths::llama_server_dir();
    tokio::fs::create_dir_all(&dest_dir)
        .await
        .map_err(|e| format!("dizin oluşturulamadı: {e}"))?;

    let mut archives = Vec::new();
    let mut done_before: u64 = 0;
    for asset in &assets {
        // Dosya adı uzaktan gelir; yalnızca son bileşeni kullanılır.
        let name = Path::new(&asset.name)
            .file_name()
            .ok_or_else(|| format!("geçersiz dosya adı: {}", asset.name))?;
        let archive_path = dest_dir.join(name);
        let base = done_before;
        download_to_file(&asset.browser_download_url, &archive_path, &|downloaded| {
            let so_far = base + downloaded;
            let pct = if total > 0 {
                ((so_far as f64 / total as f64) * 80.0) as i32
            } else {
                0
            };
            report(DownloadProgress::new(
                "İndiriliyor...",
                5 + pct.clamp(0, 80),
                so_far,
                total,
            ));
        })
        .await?;
        done_before += asset.size;
        archives.push(archive_path);
    }

    report(DownloadProgress::new("Arşiv açılıyor...", 88, total, total));

    tokio::task::spawn_blocking(move || {
        for (index, archive) in archives.iter().enumerate() {
            extract_llama_archive(archive, &dest_dir, index == 0)?;
        }
        Ok::<(), String>(())
    })
    .await
    .map_err(|e| format!("arşiv açılamadı: {e}"))?
    .map_err(|e| format!("arşiv açılamadı: {e}"))?;

    report(DownloadProgress::new("Tamamlandı!", 100, total, total));
    Ok(())
}

/// Dosyayı baştan indirir; hata olursa yarım dosyayı siler.
async fn download_to_file(
    url: &str,
    dest: &Path,
    on_progress: &(dyn Fn(u64) + Send + Sync),
) -> Result<(), String> {
    let resp = HTTP
        .get(url)
        .send()
        .await
        .map_err(|e| format!("indirme başlatılamadı: {}", error_chain(&e)))?;
    if !resp.status().is_success() {
        return Err(format!("sunucu hatası: HTTP {}", resp.status().as_u16()));
    }

    let mut file = tokio::fs::File::create(dest)
        .await
        .map_err(|e| format!("dosya oluşturulamadı: {e}"))?;

    let result: Result<(), String> = async {
        let mut downloaded: u64 = 0;
        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| format!("indirme hatası: {}", error_chain(&e)))?;
            file.write_all(&chunk)
                .await
                .map_err(|e| format!("yazma hatası: {e}"))?;
            downloaded += chunk.len() as u64;
            on_progress(downloaded);
        }
        file.flush().await.map_err(|e| format!("yazma hatası: {e}"))
    }
    .await;

    drop(file);
    if result.is_err() {
        let _ = tokio::fs::remove_file(dest).await;
    }
    result
}

/// Arşivden çıkarılacak dosyalar: çalıştırılabilirler, paylaşımlı kütüphaneler, lisans.
fn should_keep(name: &str) -> bool {
    let ext = Path::new(name)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    matches!(ext.as_str(), "exe" | "dll" | "so" | "dylib" | "metal")
        || name == "LICENSE"
        || name == "llama-server"
        || name.contains(".so.")
}

fn is_server_binary(name: &str) -> bool {
    name == "llama-server.exe" || name == "llama-server"
}

fn write_extracted(dest_dir: &Path, name: &str, reader: &mut dyn Read) -> Result<(), String> {
    let out_path = dest_dir.join(name);
    // Önceki kurulumdan kalan sembolik bağın hedefine yazmamak için önce kaldır.
    let _ = std::fs::remove_file(&out_path);
    let mut out = std::fs::File::create(&out_path).map_err(|e| format!("{name}: {e}"))?;
    std::io::copy(reader, &mut out).map_err(|e| format!("{name}: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&out_path, std::fs::Permissions::from_mode(0o755));
    }
    Ok(())
}

/// llama-server arşivini (`.zip` veya `.tar.gz`) açar. Yalnızca gerekli dosyalar
/// çıkarılır ve her zaman doğrudan `dest_dir` içine, dosyanın yalın adıyla yazılır;
/// arşivdeki yol bileşenleri (`../` dahil) hiçbir zaman kullanılmaz (zip-slip koruması).
pub fn extract_llama_archive(
    archive: &Path,
    dest_dir: &Path,
    require_server: bool,
) -> Result<(), String> {
    std::fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let lower = file_name_of(archive).to_ascii_lowercase();
    let found_server = if lower.ends_with(".zip") {
        extract_zip(archive, dest_dir)?
    } else {
        extract_tar_gz(archive, dest_dir)?
    };
    if require_server && !found_server {
        return Err("arşivde llama-server bulunamadı".into());
    }
    Ok(())
}

fn extract_zip(archive: &Path, dest_dir: &Path) -> Result<bool, String> {
    let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;

    let mut found_server = false;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        // Dizin dışına çıkmaya çalışan girdiler tümüyle atlanır.
        let Some(enclosed) = entry.enclosed_name() else {
            continue;
        };
        let Some(name) = enclosed
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_owned)
        else {
            continue;
        };
        if !should_keep(&name) {
            continue;
        }
        write_extracted(dest_dir, &name, &mut entry)?;
        found_server |= is_server_binary(&name);
    }
    Ok(found_server)
}

fn extract_tar_gz(archive: &Path, dest_dir: &Path) -> Result<bool, String> {
    let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));

    let mut found_server = false;
    for entry in tar.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path().map_err(|e| e.to_string())?.into_owned();
        if path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()).map(str::to_owned) else {
            continue;
        };
        if !should_keep(&name) {
            continue;
        }
        let kind = entry.header().entry_type();
        if kind.is_file() {
            write_extracted(dest_dir, &name, &mut entry)?;
            found_server |= is_server_binary(&name);
        } else if kind.is_symlink() {
            // Sürümlü kütüphane bağları (libllama.so → libllama.so.0). Yalnızca aynı
            // dizindeki yalın bir dosya adına işaret eden bağlar oluşturulur.
            let target = entry.link_name().map_err(|e| e.to_string())?;
            let target_name = target.as_deref().and_then(plain_file_name);
            if let Some(target_name) = target_name {
                create_symlink(dest_dir, &name, &target_name);
            }
        }
    }
    Ok(found_server)
}

/// Yol tek bir normal bileşenden oluşuyorsa (dizin içermiyorsa) o adı döndürür.
fn plain_file_name(path: &Path) -> Option<String> {
    let mut components = path.components();
    match (components.next(), components.next()) {
        (Some(std::path::Component::Normal(name)), None) => name.to_str().map(str::to_owned),
        _ => None,
    }
}

#[cfg(unix)]
fn create_symlink(dest_dir: &Path, name: &str, target_name: &str) {
    let link = dest_dir.join(name);
    let _ = std::fs::remove_file(&link);
    let _ = std::os::unix::fs::symlink(target_name, &link);
}

#[cfg(not(unix))]
fn create_symlink(_dest_dir: &Path, _name: &str, _target_name: &str) {}

/// Devam ettirilebilir indirme ayarları.
pub struct ResumableDownload<'a> {
    pub url: &'a str,
    /// Nihai dosya yolu; indirme sırasında `<dest>.part` kullanılır.
    pub dest: &'a Path,
    /// Boş değilse `Authorization: Bearer` olarak gönderilir.
    pub token: &'a str,
    /// Bilinen toplam boyut (0 = bilinmiyor, `Content-Length` kullanılır).
    pub expected_total: u64,
    /// HTTP hata mesajının öneki (ör. `sunucu hatası`).
    pub http_error_label: &'a str,
}

pub fn part_path(dest: &Path) -> PathBuf {
    let mut name = dest.as_os_str().to_os_string();
    name.push(".part");
    PathBuf::from(name)
}

/// Dosyayı `<dest>.part` üzerinden indirir; yarım kalmış `.part` dosyası varsa
/// HTTP Range ile kaldığı yerden devam eder. Bitince `(indirilen, toplam)` döner.
/// Akış sırasında yüzde en fazla 99 olur; 100'ü çağıran bildirir.
pub async fn download_resumable(
    opts: &ResumableDownload<'_>,
    report: &ProgressFn,
) -> Result<(u64, u64), String> {
    let part = part_path(opts.dest);
    let mut resume_from = tokio::fs::metadata(&part)
        .await
        .map(|m| m.len())
        .unwrap_or(0);

    let resp = loop {
        let mut req = HTTP.get(opts.url);
        if !opts.token.is_empty() {
            req = req.bearer_auth(opts.token);
        }
        if resume_from > 0 {
            req = req.header("Range", format!("bytes={resume_from}-"));
            report(DownloadProgress::new(
                format!(
                    "Kaldığı yerden devam ediliyor ({} MB)...",
                    resume_from / 1024 / 1024
                ),
                percent_of(resume_from, opts.expected_total),
                resume_from,
                opts.expected_total,
            ));
        }
        let resp = req
            .send()
            .await
            .map_err(|e| format!("indirme başlatılamadı: {}", error_chain(&e)))?;

        // 416: `.part` dosyası sunucudaki dosyadan uzun ya da zaten tam.
        if resp.status() == reqwest::StatusCode::RANGE_NOT_SATISFIABLE && resume_from > 0 {
            if opts.expected_total > 0 && resume_from == opts.expected_total {
                tokio::fs::rename(&part, opts.dest)
                    .await
                    .map_err(|e| format!("dosya taşınamadı: {e}"))?;
                return Ok((resume_from, opts.expected_total));
            }
            let _ = tokio::fs::remove_file(&part).await;
            resume_from = 0;
            continue;
        }
        break resp;
    };

    let status = resp.status();
    if status != reqwest::StatusCode::OK && status != reqwest::StatusCode::PARTIAL_CONTENT {
        return Err(format!(
            "{}: HTTP {}",
            opts.http_error_label,
            status.as_u16()
        ));
    }

    let mut open = tokio::fs::OpenOptions::new();
    open.create(true);
    if resume_from > 0 && status == reqwest::StatusCode::PARTIAL_CONTENT {
        open.append(true);
    } else {
        open.write(true).truncate(true);
        resume_from = 0;
    }
    let mut file = open
        .open(&part)
        .await
        .map_err(|e| format!("dosya oluşturulamadı: {e}"))?;

    let total = if opts.expected_total > 0 {
        opts.expected_total
    } else {
        resp.content_length()
            .map(|len| len + resume_from)
            .unwrap_or(0)
    };

    let mut downloaded = resume_from;
    let mut last_pct = -1;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("indirme hatası: {}", error_chain(&e)))?;
        file.write_all(&chunk)
            .await
            .map_err(|e| format!("yazma hatası: {e}"))?;
        downloaded += chunk.len() as u64;
        let pct = percent_of(downloaded, total);
        if pct != last_pct {
            last_pct = pct;
            report(DownloadProgress::new(
                "İndiriliyor...",
                pct,
                downloaded,
                total,
            ));
        }
    }
    file.flush()
        .await
        .map_err(|e| format!("yazma hatası: {e}"))?;
    drop(file);

    tokio::fs::rename(&part, opts.dest)
        .await
        .map_err(|e| format!("dosya taşınamadı: {e}"))?;
    Ok((downloaded, total))
}

/// Akış sırasındaki yüzde: 0-99 (100 yalnızca tamamlanınca bildirilir).
fn percent_of(downloaded: u64, total: u64) -> i32 {
    if total == 0 {
        return 0;
    }
    (((downloaded as f64 / total as f64) * 100.0) as i32).clamp(0, 99)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::test_http::{self, Reply};
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    fn asset(name: &str) -> GithubAsset {
        GithubAsset {
            name: name.into(),
            browser_download_url: format!("https://example.invalid/{name}"),
            size: 1,
        }
    }

    /// Gerçek bir llama.cpp derleme sürümündeki dosya adları.
    fn real_assets() -> Vec<GithubAsset> {
        [
            "cudart-llama-b12892-bin-ubuntu-cuda-12.8-x64.tar.gz",
            "cudart-llama-bin-win-cuda-12.4-x64.zip",
            "cudart-llama-bin-win-cuda-13.5-x64.zip",
            "llama-b12892-bin-android-arm64.tar.gz",
            "llama-b12892-bin-linux-arm64-snapdragon.tar.gz",
            "llama-b12892-bin-macos-arm64.tar.gz",
            "llama-b12892-bin-macos-x64.tar.gz",
            "llama-b12892-bin-ubuntu-arm64.tar.gz",
            "llama-b12892-bin-ubuntu-cuda-12.8-x64.tar.gz",
            "llama-b12892-bin-ubuntu-cuda-13.5-x64.tar.gz",
            "llama-b12892-bin-ubuntu-rocm-10.0-x64.tar.gz",
            "llama-b12892-bin-ubuntu-sycl-fp16-x64.tar.gz",
            "llama-b12892-bin-ubuntu-vulkan-arm64.tar.gz",
            "llama-b12892-bin-ubuntu-vulkan-x64.tar.gz",
            "llama-b12892-bin-ubuntu-x64.tar.gz",
            "llama-b12892-bin-win-cpu-arm64.zip",
            "llama-b12892-bin-win-cpu-x64.zip",
            "llama-b12892-bin-win-cuda-12.4-x64.zip",
            "llama-b12892-bin-win-cuda-13.5-arm64.zip",
            "llama-b12892-bin-win-cuda-13.5-x64.zip",
            "llama-b12892-bin-win-sycl-x64.zip",
            "llama-b12892-bin-win-vulkan-arm64.zip",
            "llama-b12892-bin-win-vulkan-x64.zip",
            "llama-b12892-ui.tar.gz",
            "llama-b12892-xcframework.zip",
        ]
        .into_iter()
        .map(asset)
        .collect()
    }

    fn pick(backend: &str, os: &str, arch: &str) -> Option<String> {
        let assets = real_assets();
        select_asset(&assets, backend, os, arch).map(|a| a.name.clone())
    }

    #[test]
    fn asset_name_patterns() {
        assert_eq!(find_asset_name("cuda", "windows", "amd64"), "win-cuda-x64");
        assert_eq!(find_asset_name("cuda", "linux", "amd64"), "ubuntu-cuda-x64");
        assert_eq!(
            find_asset_name("vulkan", "windows", "amd64"),
            "win-vulkan-x64"
        );
        assert_eq!(
            find_asset_name("vulkan", "linux", "amd64"),
            "ubuntu-vulkan-x64"
        );
        assert_eq!(find_asset_name("metal", "darwin", "arm64"), "macos-arm64");
        assert_eq!(find_asset_name("cpu", "windows", "amd64"), "win-cpu-x64");
        assert_eq!(find_asset_name("cpu", "windows", "arm64"), "win-cpu-arm64");
        assert_eq!(find_asset_name("cpu", "darwin", "arm64"), "macos-arm64");
        assert_eq!(find_asset_name("cpu", "darwin", "amd64"), "macos-x64");
        assert_eq!(find_asset_name("cpu", "linux", "amd64"), "ubuntu-x64");
        assert_eq!(find_asset_name("cpu", "linux", "arm64"), "ubuntu-arm64");
        // Desteklenmeyen birleşimler CPU kalıbına düşer.
        assert_eq!(find_asset_name("cuda", "darwin", "arm64"), "macos-arm64");
        assert_eq!(find_asset_name("metal", "windows", "amd64"), "win-cpu-x64");
        assert_eq!(find_asset_name("", "freebsd", "riscv64"), "win-cpu-x64");
    }

    #[test]
    fn selects_assets_per_platform_and_backend() {
        let p = |b, o, a| pick(b, o, a).unwrap();
        assert_eq!(
            p("cpu", "windows", "amd64"),
            "llama-b12892-bin-win-cpu-x64.zip"
        );
        assert_eq!(
            p("", "windows", "amd64"),
            "llama-b12892-bin-win-cpu-x64.zip"
        );
        assert_eq!(
            p("cpu", "windows", "arm64"),
            "llama-b12892-bin-win-cpu-arm64.zip"
        );
        assert_eq!(
            p("vulkan", "windows", "amd64"),
            "llama-b12892-bin-win-vulkan-x64.zip"
        );
        assert_eq!(
            p("cuda", "windows", "amd64"),
            "llama-b12892-bin-win-cuda-12.4-x64.zip"
        );
        assert_eq!(
            p("cpu", "linux", "amd64"),
            "llama-b12892-bin-ubuntu-x64.tar.gz"
        );
        assert_eq!(
            p("cpu", "linux", "arm64"),
            "llama-b12892-bin-ubuntu-arm64.tar.gz"
        );
        assert_eq!(
            p("vulkan", "linux", "amd64"),
            "llama-b12892-bin-ubuntu-vulkan-x64.tar.gz"
        );
        assert_eq!(
            p("cuda", "linux", "amd64"),
            "llama-b12892-bin-ubuntu-cuda-12.8-x64.tar.gz"
        );
        assert_eq!(
            p("metal", "darwin", "arm64"),
            "llama-b12892-bin-macos-arm64.tar.gz"
        );
        assert_eq!(
            p("cpu", "darwin", "arm64"),
            "llama-b12892-bin-macos-arm64.tar.gz"
        );
        assert_eq!(
            p("cpu", "darwin", "amd64"),
            "llama-b12892-bin-macos-x64.tar.gz"
        );
    }

    #[test]
    fn cpu_selection_excludes_gpu_variants_and_non_archives() {
        let assets = vec![
            asset("llama-b1-bin-win-cpu-x64.txt"),
            asset("llama-b1-bin-win-cpu-x64-vulkan.zip"),
            asset("cudart-llama-bin-win-cuda-12.4-x64.zip"),
        ];
        assert!(select_asset(&assets, "cpu", "windows", "amd64").is_none());
        assert!(select_asset(&assets, "cuda", "windows", "amd64").is_none());
        assert!(select_asset(&[], "cpu", "windows", "amd64").is_none());
    }

    #[test]
    fn cuda_runtime_companion() {
        let assets = real_assets();
        let main = select_asset(&assets, "cuda", "windows", "amd64").unwrap();
        assert_eq!(
            select_cuda_runtime(&assets, main).unwrap().name,
            "cudart-llama-bin-win-cuda-12.4-x64.zip"
        );
        let cpu = select_asset(&assets, "cpu", "windows", "amd64").unwrap();
        assert!(select_cuda_runtime(&assets, cpu).is_none());
    }

    #[test]
    fn falls_back_to_cpu_and_to_nightly_release() {
        let stable = GithubRelease {
            tag_name: "v1.1.0".into(),
            assets: vec![asset("nightly-tag.txt")],
        };
        let nightly = GithubRelease {
            tag_name: "b12892".into(),
            assets: real_assets(),
        };
        let releases = [stable, nightly];

        let s = select_from_releases(&releases, "cpu", "windows", "amd64").unwrap();
        assert_eq!(s.release.tag_name, "b12892");
        assert_eq!(s.main.name, "llama-b12892-bin-win-cpu-x64.zip");
        assert!(s.runtime.is_none());

        // Windows arm64 için Vulkan kalıbı tanımlı değil → CPU derlemesi.
        let s = select_from_releases(&releases, "vulkan", "windows", "arm64").unwrap();
        assert_eq!(s.main.name, "llama-b12892-bin-win-cpu-arm64.zip");

        let s = select_from_releases(&releases, "cuda", "windows", "amd64").unwrap();
        assert!(s.runtime.is_some());

        assert!(select_from_releases(&releases[..1], "cuda", "windows", "amd64").is_none());
    }

    /// Gerçek GitHub API'sine karşı: `cargo test -- --ignored live_`
    #[tokio::test]
    #[ignore = "ağ erişimi gerektirir"]
    async fn live_release_has_assets_for_supported_platforms() {
        for (backend, os, arch) in [
            ("cpu", "windows", "amd64"),
            ("cuda", "windows", "amd64"),
            ("vulkan", "windows", "amd64"),
            ("cpu", "linux", "amd64"),
            ("metal", "darwin", "arm64"),
        ] {
            let releases = fetch_candidate_releases(backend, os, arch).await.unwrap();
            let selection = select_from_releases(&releases, backend, os, arch)
                .unwrap_or_else(|| panic!("{backend}/{os}/{arch} için dosya yok"));
            println!(
                "{backend}/{os}/{arch}: {} → {} (+{:?})",
                selection.release.tag_name,
                selection.main.name,
                selection.runtime.map(|a| a.name.as_str())
            );
            assert!(selection.main.browser_download_url.starts_with("https://"));
            assert!(selection.main.size > 1_000_000);
            assert_eq!(selection.runtime.is_some(), backend == "cuda");
        }
    }

    #[test]
    fn github_release_json_parses() {
        let rel: GithubRelease = serde_json::from_str(
            r#"{"tag_name":"b1","assets":[{"name":"a.zip","browser_download_url":"https://x/a.zip","size":42,"label":""}],"draft":false}"#,
        )
        .unwrap();
        assert_eq!(rel.tag_name, "b1");
        assert_eq!(rel.assets[0].size, 42);
    }

    #[test]
    fn download_progress_json_shape() {
        let v = serde_json::to_value(DownloadProgress::new("İndiriliyor...", 42, 10, 100)).unwrap();
        assert_eq!(
            v,
            serde_json::json!({"status": "İndiriliyor...", "percent": 42, "downloaded": 10, "total": 100})
        );
        let v = serde_json::to_value(DownloadProgress::failed("ağ yok")).unwrap();
        assert_eq!(
            v,
            serde_json::json!({"status": "Hata: ağ yok", "percent": -1, "downloaded": 0, "total": 0, "error": "ağ yok"})
        );
        assert_eq!(DownloadProgress::starting().status, "Başlatılıyor...");
    }

    fn make_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        for (name, data) in entries {
            if name.ends_with('/') {
                zip.add_directory(*name, opts).unwrap();
            } else {
                zip.start_file(*name, opts).unwrap();
                zip.write_all(data).unwrap();
            }
        }
        zip.finish().unwrap();
    }

    fn list_dir(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn zip_extraction_flattens_and_filters() {
        let tmp = tempfile::tempdir().unwrap();
        let archive = tmp.path().join("llama-b1-bin-win-cpu-x64.zip");
        make_zip(
            &archive,
            &[
                ("build/", b""),
                ("build/bin/llama-server.exe", b"MZ-server"),
                ("build/bin/llama.dll", b"dll"),
                ("build/bin/ggml-base.DLL", b"dll2"),
                ("build/bin/llama-cli.exe", b"cli"),
                ("build/bin/README.md", b"readme"),
                ("LICENSE", b"MIT"),
                ("lib/libllama.so", b"so"),
                ("lib/libllama.so.0", b"so0"),
                ("default.metal", b"metal"),
                ("llama-server", b"elf"),
            ],
        );
        let dest = tmp.path().join("out");
        extract_llama_archive(&archive, &dest, true).unwrap();
        assert_eq!(
            list_dir(&dest),
            [
                "LICENSE",
                "default.metal",
                "ggml-base.DLL",
                "libllama.so",
                "libllama.so.0",
                "llama-cli.exe",
                "llama-server",
                "llama-server.exe",
                "llama.dll",
            ]
        );
        assert_eq!(
            std::fs::read(dest.join("llama-server.exe")).unwrap(),
            b"MZ-server"
        );
    }

    #[test]
    fn zip_slip_entries_never_escape_destination() {
        let tmp = tempfile::tempdir().unwrap();
        let archive = tmp.path().join("kotu.zip");
        make_zip(
            &archive,
            &[
                ("../evil.dll", b"x"),
                ("../../evil2.exe", b"x"),
                ("a/../../evil3.dll", b"x"),
                ("/abs/evil4.dll", b"x"),
                ("ok/llama-server.exe", b"ok"),
            ],
        );
        let dest = tmp.path().join("deep").join("out");
        extract_llama_archive(&archive, &dest, true).unwrap();

        assert!(!tmp.path().join("evil.dll").exists());
        assert!(!tmp.path().join("deep").join("evil.dll").exists());
        assert!(!tmp.path().join("evil2.exe").exists());
        assert!(!tmp.path().join("deep").join("evil3.dll").exists());
        assert_eq!(list_dir(&tmp.path().join("deep")), ["out"]);
        // Çıkarılan her şey hedef dizinin doğrudan içinde.
        let extracted = list_dir(&dest);
        assert!(extracted.contains(&"llama-server.exe".to_string()));
        assert!(!extracted
            .iter()
            .any(|n| n.starts_with("evil") && n != "evil4.dll"));
    }

    #[test]
    fn extraction_requires_server_binary() {
        let tmp = tempfile::tempdir().unwrap();
        let archive = tmp.path().join("cudart-llama-bin-win-cuda-12.4-x64.zip");
        make_zip(&archive, &[("cublas64_12.dll", b"dll")]);
        let dest = tmp.path().join("out");
        assert_eq!(
            extract_llama_archive(&archive, &dest, true).unwrap_err(),
            "arşivde llama-server bulunamadı"
        );
        extract_llama_archive(&archive, &dest, false).unwrap();
        assert_eq!(list_dir(&dest), ["cublas64_12.dll"]);

        let bogus = tmp.path().join("bozuk.zip");
        std::fs::write(&bogus, "zip değil").unwrap();
        assert!(extract_llama_archive(&bogus, &dest, true).is_err());
    }

    #[test]
    fn tar_gz_extraction() {
        let tmp = tempfile::tempdir().unwrap();
        let archive = tmp.path().join("llama-b1-bin-ubuntu-x64.tar.gz");
        {
            let gz = flate2::write::GzEncoder::new(
                std::fs::File::create(&archive).unwrap(),
                flate2::Compression::fast(),
            );
            let mut builder = tar::Builder::new(gz);
            let mut add = |name: &str, data: &[u8]| {
                let mut header = tar::Header::new_gnu();
                header.set_size(data.len() as u64);
                header.set_mode(0o755);
                header.set_cksum();
                builder.append_data(&mut header, name, data).unwrap();
            };
            add("llama-b1/llama-server", b"elf-server");
            add("llama-b1/libllama.so.0.9", b"lib");
            add("llama-b1/llama-cli", b"cli");
            add("llama-b1/LICENSE", b"MIT");
            let mut link = tar::Header::new_gnu();
            link.set_entry_type(tar::EntryType::Symlink);
            link.set_size(0);
            link.set_cksum();
            builder
                .append_link(&mut link, "llama-b1/libllama.so", "libllama.so.0.9")
                .unwrap();
            builder.into_inner().unwrap().finish().unwrap();
        }
        let dest = tmp.path().join("out");
        extract_llama_archive(&archive, &dest, true).unwrap();
        let names = list_dir(&dest);
        assert!(names.contains(&"llama-server".to_string()));
        assert!(names.contains(&"libllama.so.0.9".to_string()));
        assert!(names.contains(&"LICENSE".to_string()));
        assert!(!names.contains(&"llama-cli".to_string()));
        assert_eq!(names.contains(&"libllama.so".to_string()), cfg!(unix));
        assert_eq!(
            std::fs::read(dest.join("llama-server")).unwrap(),
            b"elf-server"
        );
    }

    #[test]
    fn existing_archive_lookup_skips_cuda_runtime() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(find_existing_archive_in(&tmp.path().join("yok")).is_none());
        std::fs::write(tmp.path().join("llama-server.exe"), "x").unwrap();
        std::fs::write(
            tmp.path().join("cudart-llama-bin-win-cuda-12.4-x64.zip"),
            "x",
        )
        .unwrap();
        assert!(find_existing_archive_in(tmp.path()).is_none());
        std::fs::write(tmp.path().join("llama-b1-bin-win-cuda-12.4-x64.zip"), "x").unwrap();
        assert_eq!(
            file_name_of(&find_existing_archive_in(tmp.path()).unwrap()),
            "llama-b1-bin-win-cuda-12.4-x64.zip"
        );
    }

    #[test]
    fn percent_is_capped_while_streaming() {
        assert_eq!(percent_of(0, 0), 0);
        assert_eq!(percent_of(50, 100), 50);
        assert_eq!(percent_of(100, 100), 99);
        assert_eq!(percent_of(500, 100), 99);
    }

    fn collecting_reporter() -> (Arc<Mutex<Vec<DownloadProgress>>>, Box<ProgressFn>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        (seen, Box::new(move |p| sink.lock().unwrap().push(p)))
    }

    #[tokio::test]
    async fn resumable_download_fresh_and_resumed() {
        const DATA: &[u8] = b"0123456789abcdefghij";
        let requests = Arc::new(Mutex::new(Vec::<String>::new()));
        let log = requests.clone();
        let base = test_http::serve(move |req| {
            log.lock().unwrap().push(req.to_owned());
            match test_http::header(req, "range") {
                Some(range) => {
                    let from: usize = range
                        .trim_start_matches("bytes=")
                        .trim_end_matches('-')
                        .parse()
                        .unwrap();
                    if from >= DATA.len() {
                        return Reply::full("416 Range Not Satisfiable", "", b"");
                    }
                    Reply::full(
                        "206 Partial Content",
                        &format!("Content-Range: bytes {from}-19/20\r\n"),
                        &DATA[from..],
                    )
                }
                None => Reply::full("200 OK", "", DATA),
            }
        })
        .await;
        let url = format!("{base}/model.gguf");
        let tmp = tempfile::tempdir().unwrap();

        // 1) Baştan indirme (toplam boyut Content-Length'ten).
        let dest = tmp.path().join("a.gguf");
        let (seen, report) = collecting_reporter();
        let opts = ResumableDownload {
            url: &url,
            dest: &dest,
            token: "hf_gizli",
            expected_total: 0,
            http_error_label: "indirme hatası",
        };
        assert_eq!(download_resumable(&opts, &*report).await.unwrap(), (20, 20));
        assert_eq!(std::fs::read(&dest).unwrap(), DATA);
        assert!(!part_path(&dest).exists());
        assert!(seen
            .lock()
            .unwrap()
            .iter()
            .all(|p| (0..=99).contains(&p.percent)));
        {
            let reqs = requests.lock().unwrap();
            assert_eq!(
                test_http::header(&reqs[0], "authorization"),
                Some("Bearer hf_gizli")
            );
            assert_eq!(test_http::header(&reqs[0], "user-agent"), Some("Katip"));
            assert!(test_http::header(&reqs[0], "range").is_none());
        }

        // 2) Yarım `.part` dosyasından devam.
        let dest = tmp.path().join("b.gguf");
        std::fs::write(part_path(&dest), &DATA[..8]).unwrap();
        let (seen, report) = collecting_reporter();
        let opts = ResumableDownload {
            url: &url,
            dest: &dest,
            token: "",
            expected_total: 20,
            http_error_label: "sunucu hatası",
        };
        assert_eq!(download_resumable(&opts, &*report).await.unwrap(), (20, 20));
        assert_eq!(std::fs::read(&dest).unwrap(), DATA);
        {
            let reqs = requests.lock().unwrap();
            let last = reqs.last().unwrap();
            assert_eq!(test_http::header(last, "range"), Some("bytes=8-"));
            assert!(test_http::header(last, "authorization").is_none());
        }
        let first = seen.lock().unwrap()[0].clone();
        assert_eq!(first.status, "Kaldığı yerden devam ediliyor (0 MB)...");
        assert_eq!((first.percent, first.downloaded, first.total), (40, 8, 20));

        // 3) `.part` zaten tam: 416 → doğrudan yerine taşınır.
        let dest = tmp.path().join("c.gguf");
        std::fs::write(part_path(&dest), DATA).unwrap();
        let (_, report) = collecting_reporter();
        let opts = ResumableDownload {
            url: &url,
            dest: &dest,
            token: "",
            expected_total: 20,
            http_error_label: "sunucu hatası",
        };
        assert_eq!(download_resumable(&opts, &*report).await.unwrap(), (20, 20));
        assert_eq!(std::fs::read(&dest).unwrap(), DATA);

        // 4) `.part` sunucudaki dosyadan uzun: 416 → baştan indirilir.
        let dest = tmp.path().join("d.gguf");
        std::fs::write(part_path(&dest), [b'x'; 64]).unwrap();
        let (_, report) = collecting_reporter();
        let opts = ResumableDownload {
            url: &url,
            dest: &dest,
            token: "",
            expected_total: 0,
            http_error_label: "sunucu hatası",
        };
        assert_eq!(download_resumable(&opts, &*report).await.unwrap(), (20, 20));
        assert_eq!(std::fs::read(&dest).unwrap(), DATA);
    }

    #[tokio::test]
    async fn resumable_download_ignores_range_when_server_sends_200() {
        let base = test_http::serve(|_| Reply::full("200 OK", "", b"TAMAMI")).await;
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("m.gguf");
        std::fs::write(part_path(&dest), b"eski-yarim-veri").unwrap();
        let (_, report) = collecting_reporter();
        let url = format!("{base}/m.gguf");
        let opts = ResumableDownload {
            url: &url,
            dest: &dest,
            token: "",
            expected_total: 6,
            http_error_label: "sunucu hatası",
        };
        assert_eq!(download_resumable(&opts, &*report).await.unwrap(), (6, 6));
        assert_eq!(std::fs::read(&dest).unwrap(), b"TAMAMI");
    }

    #[tokio::test]
    async fn resumable_download_reports_http_errors() {
        let base = test_http::serve(|_| Reply::full("404 Not Found", "", b"yok")).await;
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("m.gguf");
        let (_, report) = collecting_reporter();
        let url = format!("{base}/m.gguf");
        let opts = ResumableDownload {
            url: &url,
            dest: &dest,
            token: "",
            expected_total: 0,
            http_error_label: "sunucu hatası",
        };
        assert_eq!(
            download_resumable(&opts, &*report).await.unwrap_err(),
            "sunucu hatası: HTTP 404"
        );
        assert!(!dest.exists());
    }
}
