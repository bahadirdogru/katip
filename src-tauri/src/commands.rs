//! Arayüzün çağırdığı Tauri komutları. Adlar ve argümanlar
//! `src/lib/api/commands.ts`, dönüş şekilleri `src/lib/api/types.ts` ile birebirdir;
//! `dil_*` komutlarının sözleşmesi `src/lib/api/dil.ts`, `sozluk_*` komutlarınınki
//! `src/lib/api/sozluk.ts`, `dilbilgisi_*` ve `baglam_*` komutlarınınki `src/lib/api/dilbilgisi.ts` dosyasıdır.

use std::future::Future;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use katip_sozluk::{
    Bulmaca, Duzeltme, Girdi, Iliskili, Istatistik, KaynakKaydi, OzelAd, Soz, SozTipi, Sozluk,
    Yazim,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager as _, State};

use crate::diff::{self, DiffChunk, DiffType};
use crate::dil;
use crate::dilbilgisi::{self, DilBilgisiBulgusu, DilBilgisiDurumu, SiraliAday};
use crate::hardware::{self, GpuInfo, Profile};
use crate::kitap;
use crate::llm::client::{StreamProgress, MODE_FIX};
use crate::llm::downloader::{self, DownloadProgress, ProgressFn};
use crate::llm::fit;
use crate::llm::manager::ServerConfig;
use crate::llm::model_manage::{self, DiskUsage, HfRepoFile};
use crate::llm::models::{self, ModelInfo};
use crate::paths;
use crate::sozluk;
use crate::state::{AppState, DownloadSlot};
use crate::tarz::{self, StyleViolation};

pub const EVENT_IMPROVE_STREAM: &str = "improve-stream";
pub const EVENT_DOWNLOAD_PROGRESS: &str = "download-progress";

type CmdResult<T> = Result<T, String>;

/// Engelleyici işi (dosya sistemi, yardımcı süreçler) async çalışma zamanının
/// dışında yürütür.
async fn blocking<T, F>(work: F) -> CmdResult<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| format!("iç hata: {e}"))
}

// ---------------------------------------------------------------------------
// Dönüş tipleri
// ---------------------------------------------------------------------------

fn str_is_empty(s: &&'static str) -> bool {
    s.is_empty()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffResult {
    pub paragraph_id: String,
    pub summary: String,
    pub original: String,
    pub improved: String,
    pub diffs: Vec<DiffChunk>,
    #[serde(skip_serializing_if = "str_is_empty")]
    pub change_type: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub rule_name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmStatus {
    pub running: bool,
    pub healthy: bool,
    pub endpoint: String,
    pub model_path: String,
    pub last_error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupStatus {
    pub status: &'static str,
    pub llama_installed: bool,
    pub llama_path: String,
    pub zip_exists: bool,
    pub model_installed: bool,
    pub model_path: String,
    pub model_partial_bytes: u64,
    #[serde(rename = "recommendedModelID")]
    pub recommended_model_id: String,
    pub default_model_name: String,
    pub default_model_size: String,
    #[serde(rename = "defaultModelID")]
    pub default_model_id: String,
    pub hardware_summary: String,
    pub recommended_backend: String,
    #[serde(rename = "hasGPU")]
    pub has_gpu: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LlamaServerInfo {
    pub installed: bool,
    pub path: String,
    pub zip_exists: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemMonitor {
    #[serde(rename = "totalRAMBytes")]
    pub total_ram_bytes: u64,
    #[serde(rename = "availableRAMBytes")]
    pub available_ram_bytes: u64,
    #[serde(rename = "usedRAMBytes")]
    pub used_ram_bytes: u64,
    #[serde(rename = "cpuCores")]
    pub cpu_cores: i32,
    pub gpus: Vec<GpuInfo>,
    #[serde(rename = "llmRunning")]
    pub llm_running: bool,
    #[serde(rename = "llmHealthy")]
    pub llm_healthy: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloadProgressEvent {
    pub kind: &'static str,
    pub progress: DownloadProgress,
}

// ---------------------------------------------------------------------------
// AI metin işlemleri
// ---------------------------------------------------------------------------

fn truncate_preview(text: &str) -> String {
    const MAX_CHARS: usize = 15;
    match text.char_indices().nth(MAX_CHARS) {
        Some((cut, _)) => format!("{}...", &text[..cut]),
        None => text.to_owned(),
    }
}

fn format_change_summary(items: &[DiffChunk], count: usize) -> String {
    if count == 1 {
        let deleted = items.iter().find(|d| d.kind == DiffType::Delete);
        let inserted = items.iter().find(|d| d.kind == DiffType::Insert);
        if let (Some(del), Some(ins)) = (deleted, inserted) {
            return format!(
                "\"{}\" → \"{}\"",
                truncate_preview(&del.text),
                truncate_preview(&ins.text)
            );
        }
        return "1 düzeltme önerildi.".into();
    }
    format!("{count} düzeltme önerildi.")
}

fn infer_change_type(items: &[DiffChunk]) -> &'static str {
    if items.iter().any(|d| d.kind != DiffType::Equal) {
        "grammar"
    } else {
        "style"
    }
}

/// Özgün ve iyileştirilmiş metinden arayüze dönen sonucu kurar.
pub fn build_diff_result(id: String, original: String, improved: String) -> DiffResult {
    let diffs = diff::compute_word_diff(&original, &improved);
    let change_count = diffs.iter().filter(|d| d.kind != DiffType::Equal).count();
    let summary = if change_count == 0 {
        "Değişiklik önerilmedi.".to_owned()
    } else {
        format_change_summary(&diffs, change_count)
    };
    DiffResult {
        paragraph_id: id,
        summary,
        change_type: infer_change_type(&diffs),
        original,
        improved,
        diffs,
        rule_name: String::new(),
    }
}

async fn improve_text(
    app: &AppHandle,
    state: &AppState,
    id: String,
    text: String,
    plot_summary: Option<String>,
    mode: Option<String>,
) -> CmdResult<DiffResult> {
    let mode = mode.filter(|m| !m.is_empty());
    let improved = state
        .client
        .improve_with_options(
            &text,
            plot_summary.as_deref().unwrap_or(""),
            mode.as_deref().unwrap_or(MODE_FIX),
            &|progress: StreamProgress| {
                let _ = app.emit(EVENT_IMPROVE_STREAM, progress);
            },
        )
        .await?;
    Ok(build_diff_result(id, text, improved))
}

#[tauri::command]
pub async fn improve_paragraph(
    app: AppHandle,
    state: State<'_, AppState>,
    paragraph_id: String,
    text: String,
    plot_summary: Option<String>,
    mode: Option<String>,
) -> CmdResult<DiffResult> {
    improve_text(&app, &state, paragraph_id, text, plot_summary, mode).await
}

#[tauri::command]
pub async fn improve_selection(
    app: AppHandle,
    state: State<'_, AppState>,
    selection_id: String,
    text: String,
    plot_summary: Option<String>,
    mode: Option<String>,
) -> CmdResult<DiffResult> {
    improve_text(&app, &state, selection_id, text, plot_summary, mode).await
}

#[tauri::command]
pub async fn cancel_improvement(state: State<'_, AppState>) -> CmdResult<()> {
    state.client.cancel();
    Ok(())
}

#[tauri::command]
pub async fn get_improve_stream_progress(state: State<'_, AppState>) -> CmdResult<StreamProgress> {
    Ok(state.client.stream_progress())
}

#[tauri::command]
pub async fn generate_plot_summary(
    state: State<'_, AppState>,
    full_text: String,
) -> CmdResult<String> {
    state.client.generate_summary(&full_text).await
}

#[tauri::command]
pub async fn check_consistency(
    state: State<'_, AppState>,
    text: String,
    plot_summary: Option<String>,
) -> CmdResult<String> {
    state
        .client
        .check_consistency(&text, plot_summary.as_deref().unwrap_or(""))
        .await
}

// ---------------------------------------------------------------------------
// .tarz profilleri
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn get_tarz_profiles() -> CmdResult<Vec<String>> {
    blocking(|| {
        let _ = tarz::ensure_default_profile();
        tarz::list_profiles()
    })
    .await?
}

#[tauri::command]
pub async fn check_tarz_style(
    profile_name: Option<String>,
    text: String,
) -> CmdResult<Vec<StyleViolation>> {
    blocking(move || {
        let _ = tarz::ensure_default_profile();
        let name = profile_name
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| tarz::DEFAULT_PROFILE_NAME.to_owned());
        let profile = tarz::load_profile(&name)?;
        Ok(tarz::check_text(&profile, &text))
    })
    .await?
}

// ---------------------------------------------------------------------------
// Ayarlar
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn get_config(state: State<'_, AppState>) -> CmdResult<crate::config::AppConfig> {
    Ok(state.config())
}

#[tauri::command]
pub async fn update_config(
    state: State<'_, AppState>,
    cfg: crate::config::AppConfig,
) -> CmdResult<()> {
    state.replace_config(cfg)
}

// ---------------------------------------------------------------------------
// llama-server yaşam döngüsü
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn get_llm_status(state: State<'_, AppState>) -> CmdResult<LlmStatus> {
    Ok(LlmStatus {
        running: state.manager.is_running(),
        healthy: state.client.is_healthy().await,
        endpoint: state.client.endpoint(),
        model_path: state.config().model_path,
        last_error: state.manager.last_error(),
    })
}

#[tauri::command]
pub async fn get_server_log(state: State<'_, AppState>) -> CmdResult<String> {
    Ok(state.manager.log())
}

/// Ayarlar ve donanım profilinden llama-server başlatma ayarlarını üretir.
pub fn server_config_from(
    config: &crate::config::AppConfig,
    profile: &Profile,
) -> CmdResult<ServerConfig> {
    if config.server_binary.is_empty() {
        return Err("llama-server binary yolu ayarlanmamış".into());
    }
    if config.model_path.is_empty() {
        return Err("model dosyası yolu ayarlanmamış".into());
    }
    let threads = if config.threads <= 0 {
        hardware::optimal_threads(profile)
    } else {
        config.threads
    };
    let backend = if !config.backend.is_empty() && config.backend != "auto" {
        config.backend.as_str()
    } else if profile.has_gpu_acceleration {
        profile.recommended_backend.as_str()
    } else {
        "cpu"
    };
    let gpu_layers = if backend == "cpu" || !profile.has_gpu_acceleration {
        0
    } else if config.gpu_layers == 0 {
        -1
    } else {
        config.gpu_layers
    };
    Ok(ServerConfig {
        binary_path: config.server_binary.clone(),
        model_path: config.model_path.clone(),
        host: config.server_host.clone(),
        port: config.server_port,
        ctx_size: config.ctx_size,
        threads,
        gpu_layers,
    })
}

async fn start_server(state: &AppState) -> CmdResult<()> {
    let config = state.config();
    // Ucuz denetimler donanım algılamadan önce.
    if config.server_binary.is_empty() {
        return Err("llama-server binary yolu ayarlanmamış".into());
    }
    if config.model_path.is_empty() {
        return Err("model dosyası yolu ayarlanmamış".into());
    }
    let profile = blocking(hardware::get_profile).await?;
    state.manager.start(server_config_from(&config, &profile)?)
}

#[tauri::command]
pub async fn start_llm_server(state: State<'_, AppState>) -> CmdResult<()> {
    start_server(&state).await
}

#[tauri::command]
pub async fn stop_llm_server(state: State<'_, AppState>) -> CmdResult<()> {
    state.manager.stop().await
}

// ---------------------------------------------------------------------------
// Kurulum / llama-server indirme
// ---------------------------------------------------------------------------

fn setup_state(
    llama_installed: bool,
    zip_exists: bool,
    model_installed: bool,
    model_partial_bytes: u64,
) -> &'static str {
    if !llama_installed && zip_exists {
        "zip_found"
    } else if !llama_installed {
        "llama_missing"
    } else if !model_installed && model_partial_bytes > 0 {
        "model_partial"
    } else if !model_installed {
        "model_missing"
    } else {
        "ready"
    }
}

/// Ayarlardaki model yolu boş olmayan bir dosyayı gösteriyor mu?
fn secili_model_yerinde(model_path: &str) -> bool {
    !model_path.is_empty()
        && std::fs::metadata(model_path)
            .map(|m| m.is_file() && m.len() > 0)
            .unwrap_or(false)
}

#[tauri::command]
pub async fn check_setup_status(state: State<'_, AppState>) -> CmdResult<SetupStatus> {
    let profile = blocking(hardware::get_profile).await?;

    let llama_installed = downloader::is_llama_server_installed();
    let llama_path = paths::to_string(&paths::llama_server_path());
    let zip_exists = downloader::find_existing_archive().is_some();

    let recommended_id = hardware::recommended_model_id(&profile);
    let recommended = models::find_model_by_id(recommended_id).or_else(models::default_model);

    let mut model_installed = false;
    let mut model_path = String::new();
    let mut model_partial_bytes = 0;
    let mut recommended_model_id = recommended_id.to_owned();
    let mut recommended_model_name = String::new();
    let mut recommended_model_size = String::new();

    if let Some(model) = recommended {
        recommended_model_id = model.id.to_owned();
        recommended_model_name = model.name.to_owned();
        recommended_model_size = model.size_label.to_owned();
        if models::is_model_downloaded(model.filename) {
            model_installed = true;
            model_path = paths::to_string(&paths::model_path(model.filename));
        } else {
            model_partial_bytes = models::model_part_size(model.filename);
        }
    }

    // Kurulu bileşenleri ayarlara otomatik işle.
    let config = state.config();

    // Kullanıcının seçili modeli önerilen model olmayabilir: katalogdan çıkarılmış eski bir
    // model, önerilmeyen bir katalog modeli ya da Hugging Face'ten alınmış bir dosya. Dosya
    // yerindeyse kurulum tamamdır; yoksa açılışta sunucu başlamaz ve model "kurulu değil" görünür.
    if !model_installed && secili_model_yerinde(&config.model_path) {
        model_installed = true;
        model_path.clone_from(&config.model_path);
        model_partial_bytes = 0;
    }
    let fill_binary = llama_installed && config.server_binary.is_empty();
    let fill_model = model_installed && config.model_path.is_empty();
    let fill_threads = config.threads <= 0;
    if fill_binary || fill_model || fill_threads {
        let _ = state.update_config(|config| {
            if llama_installed && config.server_binary.is_empty() {
                config.server_binary.clone_from(&llama_path);
            }
            if model_installed && config.model_path.is_empty() {
                config.model_path.clone_from(&model_path);
            }
            if config.threads <= 0 {
                config.threads = hardware::optimal_threads(&profile);
            }
        });
    }

    Ok(SetupStatus {
        status: setup_state(
            llama_installed,
            zip_exists,
            model_installed,
            model_partial_bytes,
        ),
        llama_installed,
        llama_path,
        zip_exists,
        model_installed,
        model_path,
        model_partial_bytes,
        recommended_model_id: recommended_model_id.clone(),
        default_model_name: recommended_model_name,
        default_model_size: recommended_model_size,
        default_model_id: recommended_model_id,
        hardware_summary: hardware::format_hardware_summary(&profile),
        recommended_backend: profile.recommended_backend.clone(),
        has_gpu: profile.has_gpu_acceleration,
    })
}

#[tauri::command]
pub async fn check_llama_server() -> CmdResult<LlamaServerInfo> {
    blocking(|| LlamaServerInfo {
        installed: downloader::is_llama_server_installed(),
        path: paths::to_string(&paths::llama_server_path()),
        zip_exists: downloader::find_existing_archive().is_some(),
    })
    .await
}

fn publish_progress(app: &AppHandle, slot: &DownloadSlot, progress: DownloadProgress) {
    if slot.update(&progress) {
        let _ = app.emit(
            EVENT_DOWNLOAD_PROGRESS,
            DownloadProgressEvent {
                kind: slot.kind,
                progress,
            },
        );
    }
}

/// Arka planda bir indirme işi başlatır. `job`, ilerleme bildirim fonksiyonunu alır;
/// başarıyla bittiğinde ayarları güncellemiş olmalıdır. "Tamamlandı" (%100) bildirimi
/// iş tümüyle bitene (ayarlar kaydedilene) kadar bekletilir; böylece arayüz %100'ü
/// gördüğünde yeni durum hazırdır.
fn start_download<F, Fut>(
    app: &AppHandle,
    slot: Arc<DownloadSlot>,
    busy_message: &str,
    job: F,
) -> CmdResult<()>
where
    F: FnOnce(Arc<ProgressFn>) -> Fut + Send + 'static,
    Fut: Future<Output = CmdResult<()>> + Send,
{
    if !slot.try_begin() {
        return Err(busy_message.to_owned());
    }
    publish_progress(app, &slot, DownloadProgress::starting());

    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let completed: Arc<Mutex<Option<DownloadProgress>>> = Arc::default();
        let reporter: Arc<ProgressFn> = {
            let (app, slot, completed) = (app.clone(), slot.clone(), completed.clone());
            Arc::new(move |progress: DownloadProgress| {
                if progress.percent >= 100 {
                    *completed.lock().unwrap_or_else(|e| e.into_inner()) = Some(progress);
                } else {
                    publish_progress(&app, &slot, progress);
                }
            })
        };

        let result = job(reporter).await;
        slot.finish();
        let last = match result {
            Ok(()) => completed
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take()
                .unwrap_or_else(|| DownloadProgress::new("Tamamlandı!", 100, 0, 0)),
            Err(error) => DownloadProgress::failed(&error),
        };
        publish_progress(&app, &slot, last);
    });
    Ok(())
}

const LLAMA_BUSY: &str = "indirme zaten devam ediyor";
const MODEL_BUSY: &str = "model indirmesi zaten devam ediyor";

/// llama-server'ı indirir ve yolunu (istenirse backend'i) ayarlara yazar.
fn start_llama_download(
    app: AppHandle,
    state: &AppState,
    requested_backend: Option<String>,
) -> CmdResult<()> {
    let slot = state.llama_download.clone();
    start_download(&app.clone(), slot, LLAMA_BUSY, move |report| async move {
        let state = app.state::<AppState>();
        // `None`: otomatik seçim, ayarlardaki backend değişmez (Go: DownloadLlamaServer).
        let (preferred, remember) = match requested_backend {
            None => ("auto".to_owned(), false),
            Some(b) if b.is_empty() || b == "auto" => (state.config().backend, true),
            Some(b) => (b, true),
        };
        let backend = blocking(move || downloader::resolve_backend(&preferred)).await?;
        downloader::download_llama_server(&backend, &*report).await?;
        state.update_config(|config| {
            config.server_binary = paths::to_string(&paths::llama_server_path());
            if remember && backend != "cpu" {
                config.backend.clone_from(&backend);
            }
        })
    })
}

#[tauri::command]
pub async fn download_llama_server(app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    start_llama_download(app, &state, None)
}

#[tauri::command]
pub async fn download_llama_server_for_backend(
    app: AppHandle,
    state: State<'_, AppState>,
    backend: Option<String>,
) -> CmdResult<()> {
    start_llama_download(app, &state, Some(backend.unwrap_or_default()))
}

#[tauri::command]
pub async fn reextract_llama_server(state: State<'_, AppState>) -> CmdResult<()> {
    blocking(downloader::reextract_existing).await??;
    state.update_config(|config| {
        config.server_binary = paths::to_string(&paths::llama_server_path());
    })
}

#[tauri::command]
pub async fn get_download_progress(state: State<'_, AppState>) -> CmdResult<DownloadProgress> {
    Ok(state.llama_download.progress())
}

// ---------------------------------------------------------------------------
// Modeller
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn get_model_catalog() -> CmdResult<Vec<ModelInfo>> {
    let profile = blocking(hardware::get_profile).await?;
    Ok(fit::enrich_catalog_with_fit(&profile))
}

#[tauri::command]
pub async fn get_installed_models() -> CmdResult<Vec<String>> {
    blocking(models::installed_models).await
}

#[tauri::command]
pub async fn download_model(
    app: AppHandle,
    state: State<'_, AppState>,
    model_id: String,
) -> CmdResult<()> {
    let slot = state.model_download.clone();
    start_download(&app.clone(), slot, MODEL_BUSY, move |report| async move {
        models::download_model(&model_id, &*report).await?;
        if let Some(model) = models::find_model_by_id(&model_id) {
            app.state::<AppState>().update_config(|config| {
                config.model_path = paths::to_string(&paths::model_path(model.filename));
            })?;
        }
        Ok(())
    })
}

#[tauri::command]
pub async fn get_model_download_progress(
    state: State<'_, AppState>,
) -> CmdResult<DownloadProgress> {
    Ok(state.model_download.progress())
}

#[tauri::command]
pub async fn select_model(state: State<'_, AppState>, model_id: String) -> CmdResult<()> {
    let path: PathBuf = {
        let id = model_id.clone();
        blocking(move || model_manage::model_path_for_id(&id)).await??
    };
    let was_running = state.manager.is_running();
    if was_running {
        let _ = state.manager.stop().await;
    }
    state.update_config(|config| config.model_path = paths::to_string(&path))?;
    if was_running {
        return start_server(&state).await;
    }
    Ok(())
}

#[tauri::command]
pub async fn delete_model(state: State<'_, AppState>, model_id: String) -> CmdResult<()> {
    let current = state.config().model_path;
    if !current.is_empty() {
        if let Some(model) = models::find_model_by_id(&model_id) {
            if current == paths::to_string(&paths::model_path(model.filename)) {
                if state.manager.is_running() {
                    let _ = state.manager.stop().await;
                }
                let _ = state.update_config(|config| config.model_path.clear());
            }
        }
    }
    blocking(move || model_manage::delete_model(&model_id)).await?
}

#[tauri::command]
pub async fn get_disk_usage() -> CmdResult<DiskUsage> {
    blocking(model_manage::disk_usage).await?
}

#[tauri::command]
pub async fn list_hugging_face_gguf(
    state: State<'_, AppState>,
    repo_id: String,
) -> CmdResult<Vec<HfRepoFile>> {
    let token = state.config().hugging_face_token;
    model_manage::list_hugging_face_gguf(&repo_id, &token).await
}

#[tauri::command]
pub async fn download_hugging_face_model(
    app: AppHandle,
    state: State<'_, AppState>,
    repo_id: String,
    filename: String,
) -> CmdResult<()> {
    let token = state.config().hugging_face_token;
    let slot = state.model_download.clone();
    start_download(&app.clone(), slot, MODEL_BUSY, move |report| async move {
        let dest =
            model_manage::download_hugging_face_file(&repo_id, &filename, &token, &*report).await?;
        app.state::<AppState>()
            .update_config(|config| config.model_path = paths::to_string(&dest))
    })
}

// ---------------------------------------------------------------------------
// Donanım
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn get_hardware_profile() -> CmdResult<Profile> {
    blocking(hardware::get_profile).await
}

#[tauri::command]
pub async fn refresh_hardware_profile() -> CmdResult<Profile> {
    blocking(hardware::refresh_profile).await
}

#[tauri::command]
pub async fn get_system_monitor(state: State<'_, AppState>) -> CmdResult<SystemMonitor> {
    let profile = blocking(hardware::get_profile).await?;
    Ok(SystemMonitor {
        total_ram_bytes: profile.total_ram_bytes,
        available_ram_bytes: profile.available_ram_bytes,
        used_ram_bytes: profile.used_ram_bytes,
        cpu_cores: profile.cpu_cores,
        gpus: profile.gpus,
        llm_running: state.manager.is_running(),
        llm_healthy: state.client.is_healthy().await,
    })
}

// ---------------------------------------------------------------------------
// .kitap paketi
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn save_kitap(file_path: String, doc: kitap::Document) -> CmdResult<()> {
    blocking(move || kitap::write(&doc, &PathBuf::from(file_path))).await?
}

#[tauri::command]
pub async fn load_kitap(file_path: String) -> CmdResult<kitap::Document> {
    blocking(move || kitap::read(&PathBuf::from(file_path))).await?
}

// ---------------------------------------------------------------------------
// Dil: LLM'siz biçimbilim (sözleşme: src/lib/api/dil.ts)
// ---------------------------------------------------------------------------
// Çözümleyici ilk kullanımda kurulur (~¼ sn); hepsi engelleyici havuzda çalışır.

#[tauri::command]
pub async fn dil_cozumle(kelime: String) -> CmdResult<dil::KelimeAnalizi> {
    blocking(move || dil::cozumle(&kelime)).await
}

#[tauri::command]
pub async fn dil_cekimle(kelime: String, tur: Option<String>) -> CmdResult<dil::CekimTablosu> {
    blocking(move || dil::cekimle(&kelime, tur.as_deref())).await?
}

/// Yazım denetiminin bir çağrıda sorabileceği en çok kelime; arayüz daha uzun listeyi böler.
const YAZIM_SORGU_SINIRI: usize = 2000;

/// Yazım denetimi: verilen kelimelerden hangileri doğru yazılmış? Karar çözümleyiciye ve
/// sözlük veritabanındaki özel ad tablosuna dayanır (`dil::yazim`).
#[tauri::command]
pub async fn dil_yazim_denetle(
    app: AppHandle,
    state: State<'_, AppState>,
    kelimeler: Vec<String>,
) -> CmdResult<Vec<bool>> {
    let kelimeler: Vec<String> = kelimeler.into_iter().take(YAZIM_SORGU_SINIRI).collect();
    // Çözümleme sözlük kilidi tutulmadan yapılır; sözlüğe yalnızca çözümleyicinin tanımadığı
    // kelimeler için (özel ad tablosu) bakılır.
    let (kelimeler, mut kararlar) = blocking(move || {
        let kararlar: Vec<bool> = kelimeler.iter().map(|k| dil::yazim::gecerli(k)).collect();
        (kelimeler, kararlar)
    })
    .await?;
    let sorulacak: Vec<(usize, String)> = kelimeler
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !kararlar[*i])
        .collect();
    if sorulacak.is_empty() {
        return Ok(kararlar);
    }
    // Sözlük açılamazsa yalnızca çözümleyicinin kararı geçerlidir.
    let tabloda = sozluk_ile(&app, &state, move |s| {
        Ok(sorulacak
            .into_iter()
            .filter(|(_, k)| dil::yazim::ozel_ad_tabloda(k, s))
            .map(|(i, _)| i)
            .collect::<Vec<usize>>())
    })
    .await
    .unwrap_or_default();
    for i in tabloda {
        kararlar[i] = true;
    }
    Ok(kararlar)
}

/// Yanlış yazılmış kelime için arka ucun önerisi (bilinen yanlışın doğrusu ya da Türkçe
/// harfleri yerine konmuş biçim); yoksa `null`.
#[tauri::command]
pub async fn dil_yazim_onerisi(kelime: String) -> CmdResult<Option<String>> {
    blocking(move || dil::yazim::oneri(&kelime)).await
}

#[tauri::command]
pub async fn dil_hecele(kelime: String) -> CmdResult<Vec<String>> {
    blocking(move || dil::hecele(&kelime)).await
}

#[tauri::command]
pub async fn dil_deasciify(metin: String) -> CmdResult<String> {
    blocking(move || dil::deasciify(&metin)).await
}

#[tauri::command]
pub async fn dil_kok_sayimi(metin: String, limit: Option<usize>) -> CmdResult<Vec<dil::KokSayimi>> {
    blocking(move || dil::kok_sayimi(&metin, limit)).await
}

/// Kelimenin kökünü paylaşan, metindeki bütün biçimler (çekimli arama).
#[tauri::command]
pub async fn dil_kok_bicimleri(metin: String, kelime: String) -> CmdResult<dil::KokBicimleri> {
    blocking(move || dil::kok_bicimleri(&metin, &kelime)).await
}

#[tauri::command]
pub async fn dil_bolum_olcumleri(metinler: Vec<String>) -> CmdResult<Vec<dil::BolumOlcumu>> {
    blocking(move || dil::bolum_olcumleri(&metinler)).await
}

#[tauri::command]
pub async fn dil_uyarla(
    kelime: String,
    kok: String,
    yeniler: Vec<String>,
) -> CmdResult<Vec<Option<String>>> {
    blocking(move || dil::uyarla(&kelime, &kok, &yeniler)).await
}

// ---------------------------------------------------------------------------
// Kitap çözümlemesi modelleri: ad dizini, noktalama, duygu tonu
// (sözleşme: src/lib/api/cozumleme.ts)
// ---------------------------------------------------------------------------

/// Son kullanımdan bu kadar sonra model bellekten (~450 MB) bırakılır.
const COZUMLEME_BOSTA: std::time::Duration = std::time::Duration::from_secs(300);

/// `tur`: "varlik" | "noktalama" | "duygu" | "ocr" (metin tanıma).
fn kucuk_model(
    state: &AppState,
    tur: &str,
) -> CmdResult<(
    std::path::PathBuf,
    Arc<DownloadSlot>,
    &'static katip_dilbilgisi::ModelDosyasi,
)> {
    Ok(match tur {
        "varlik" => (
            state.adlar.model.dosya(),
            state.varlik_download.clone(),
            &katip_dilbilgisi::VARLIK_MODELI,
        ),
        "noktalama" => (
            state.noktalama.dosya(),
            state.noktalama_download.clone(),
            &katip_dilbilgisi::NOKTALAMA_MODELI,
        ),
        "duygu" => (
            state.duygu.model.dosya(),
            state.duygu_download.clone(),
            &katip_dilbilgisi::DUYGU_MODELI,
        ),
        "ocr" => (
            state.ocr.dosya(),
            state.ocr_download.clone(),
            &crate::ocr::OCR_MODELI,
        ),
        _ => return Err(format!("bilinmeyen model türü: {tur}")),
    })
}

#[tauri::command]
pub async fn kucuk_model_durumu(
    state: State<'_, AppState>,
    tur: String,
) -> CmdResult<DilBilgisiDurumu> {
    kucuk_model(&state, &tur)?;
    let (adlar, noktalama, duygu, ocr) = (
        state.adlar.clone(),
        state.noktalama.clone(),
        state.duygu.clone(),
        state.ocr.clone(),
    );
    blocking(move || match tur.as_str() {
        "varlik" => adlar.model.durum(),
        "noktalama" => noktalama.durum(),
        "ocr" => ocr.durum(),
        _ => duygu.model.durum(),
    })
    .await
}

#[tauri::command]
pub async fn kucuk_model_indir(
    app: AppHandle,
    state: State<'_, AppState>,
    tur: String,
) -> CmdResult<()> {
    let (hedef, slot, dosya) = kucuk_model(&state, &tur)?;
    start_download(&app, slot, MODEL_BUSY, move |report| async move {
        dilbilgisi::indir(hedef, dosya, &*report).await
    })
}

#[tauri::command]
pub async fn kucuk_model_indirme_durumu(
    state: State<'_, AppState>,
    tur: String,
) -> CmdResult<DownloadProgress> {
    Ok(kucuk_model(&state, &tur)?.1.progress())
}

#[tauri::command]
pub async fn kucuk_model_sil(state: State<'_, AppState>, tur: String) -> CmdResult<()> {
    if kucuk_model(&state, &tur)?.1.is_active() {
        return Err(MODEL_BUSY.to_owned());
    }
    let (adlar, noktalama, duygu, ocr) = (
        state.adlar.clone(),
        state.noktalama.clone(),
        state.duygu.clone(),
        state.ocr.clone(),
    );
    blocking(move || match tur.as_str() {
        "varlik" => adlar.sil(),
        "noktalama" => noktalama.sil(),
        "ocr" => ocr.sil(),
        _ => duygu.sil(),
    })
    .await?
}

/// `model` son kullanımdan `COZUMLEME_BOSTA` sonra hâlâ kullanılmadıysa bırakılır.
fn cozumleme_bosta_birak<T: dilbilgisi::YerelModelTuru + Send + 'static>(
    sahip: Arc<impl AsRef<dilbilgisi::YerelModel<T>> + Send + Sync + 'static>,
) {
    let sira = (*sahip).as_ref().sira();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(COZUMLEME_BOSTA).await;
        let _ = blocking(move || (*sahip).as_ref().bosta_birak(sira)).await;
    });
}

/// Önbellekte olmayan paragraflardaki adları bulur; işlenen paragraf sayısını döner.
#[tauri::command]
pub async fn adlar_tara(state: State<'_, AppState>, paragraflar: Vec<String>) -> CmdResult<usize> {
    let adlar = state.adlar.clone();
    let kasa = adlar.clone();
    let sonuc = blocking(move || kasa.tara(&paragraflar)).await?;
    cozumleme_bosta_birak(adlar);
    sonuc
}

/// Kitap boyunca kişi, yer ve kurum adları; kişilerin konuşmalarıyla.
#[tauri::command]
pub async fn adlar_dizini(
    state: State<'_, AppState>,
    paragraflar: Vec<String>,
) -> CmdResult<crate::cozumleme::AdDizini> {
    let adlar = state.adlar.clone();
    let kasa = adlar.clone();
    let sonuc = blocking(move || kasa.dizin(&paragraflar)).await?;
    cozumleme_bosta_birak(adlar);
    sonuc
}

/// Kurala dayalı noktalama denetimi; model gerekmez. Paragrafların hepsi birlikte
/// verilir: paragraf sonu kuralı komşularına bakar. `virgul`, TDK'nin virgül
/// koymadığı yerleri de arar.
#[tauri::command]
pub async fn noktalama_kurallari(
    metinler: Vec<String>,
    virgul: bool,
) -> CmdResult<Vec<Vec<DilBilgisiBulgusu>>> {
    blocking(move || crate::dil::noktalama_kurallari(&metinler, virgul)).await
}

/// Her metnin (paragrafın) modele dayalı noktalama önerilerini verilen sırayla döner.
#[tauri::command]
pub async fn noktalama_denetle(
    state: State<'_, AppState>,
    metinler: Vec<String>,
) -> CmdResult<Vec<Vec<DilBilgisiBulgusu>>> {
    let noktalama = state.noktalama.clone();
    let kasa = noktalama.clone();
    let sonuc = blocking(move || kasa.denetle(&metinler)).await?;
    let sira = noktalama.sira();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(COZUMLEME_BOSTA).await;
        let _ = blocking(move || noktalama.bosta_birak(sira)).await;
    });
    sonuc
}

/// Paragrafların duygu tonu (-1 olumsuz … +1 olumlu).
#[tauri::command]
pub async fn duygu_tara(
    state: State<'_, AppState>,
    paragraflar: Vec<String>,
) -> CmdResult<Vec<Option<f32>>> {
    let duygu = state.duygu.clone();
    let kasa = duygu.clone();
    let sonuc = blocking(move || kasa.tara(&paragraflar)).await?;
    cozumleme_bosta_birak(duygu);
    sonuc
}

// ---------------------------------------------------------------------------
// Dil bilgisi denetimi (sözleşme: src/lib/api/dilbilgisi.ts)
// ---------------------------------------------------------------------------

/// Son denetimden bu kadar sonra model bellekten (~450 MB) bırakılır.
const DILBILGISI_BOSTA: std::time::Duration = std::time::Duration::from_secs(120);

#[tauri::command]
pub async fn dilbilgisi_durumu(state: State<'_, AppState>) -> CmdResult<DilBilgisiDurumu> {
    let dilbilgisi = state.dilbilgisi.clone();
    blocking(move || dilbilgisi.durum()).await
}

#[tauri::command]
pub async fn dilbilgisi_indir(app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    let slot = state.dilbilgisi_download.clone();
    let hedef = state.dilbilgisi.dosya();
    start_download(&app, slot, MODEL_BUSY, move |report| async move {
        dilbilgisi::indir(hedef, &katip_dilbilgisi::MODEL, &*report).await
    })
}

#[tauri::command]
pub async fn dilbilgisi_indirme_durumu(state: State<'_, AppState>) -> CmdResult<DownloadProgress> {
    Ok(state.dilbilgisi_download.progress())
}

#[tauri::command]
pub async fn dilbilgisi_sil(state: State<'_, AppState>) -> CmdResult<()> {
    if state.dilbilgisi_download.is_active() {
        return Err(MODEL_BUSY.to_owned());
    }
    let dilbilgisi = state.dilbilgisi.clone();
    blocking(move || dilbilgisi.sil()).await?
}

/// Her metnin (paragrafın) bulgularını verilen sırayla döner.
#[tauri::command]
pub async fn dilbilgisi_denetle(
    state: State<'_, AppState>,
    metinler: Vec<String>,
    ayri_de: bool,
) -> CmdResult<Vec<Vec<DilBilgisiBulgusu>>> {
    let dilbilgisi = state.dilbilgisi.clone();
    let kasa = dilbilgisi.clone();
    let sonuc = blocking(move || kasa.denetle(&metinler, ayri_de)).await?;
    let sira = dilbilgisi.sira();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(DILBILGISI_BOSTA).await;
        let _ = blocking(move || dilbilgisi.bosta_birak(sira)).await;
    });
    sonuc
}

// ---------------------------------------------------------------------------
// Eş anlamlıları cümleye göre sıralama (sözleşme: src/lib/api/dilbilgisi.ts)
// ---------------------------------------------------------------------------

/// İmleç kelimeden kelimeye geçerken model yüklü kalsın; sonra (~450 MB) bırakılır.
const BAGLAM_BOSTA: std::time::Duration = std::time::Duration::from_secs(300);

#[tauri::command]
pub async fn baglam_durumu(state: State<'_, AppState>) -> CmdResult<DilBilgisiDurumu> {
    let baglam = state.baglam.clone();
    blocking(move || baglam.durum()).await
}

#[tauri::command]
pub async fn baglam_indir(app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    let slot = state.baglam_download.clone();
    let hedef = state.baglam.dosya();
    start_download(&app, slot, MODEL_BUSY, move |report| async move {
        dilbilgisi::indir(hedef, &katip_dilbilgisi::BAGLAM_MODELI, &*report).await
    })
}

#[tauri::command]
pub async fn baglam_indirme_durumu(state: State<'_, AppState>) -> CmdResult<DownloadProgress> {
    Ok(state.baglam_download.progress())
}

#[tauri::command]
pub async fn baglam_sil(state: State<'_, AppState>) -> CmdResult<()> {
    if state.baglam_download.is_active() {
        return Err(MODEL_BUSY.to_owned());
    }
    let baglam = state.baglam.clone();
    blocking(move || baglam.sil()).await?
}

/// Eş anlamlıları, hedefin cümlesindeki yerine ne kadar oturduklarına göre sıralar.
#[tauri::command]
pub async fn baglam_sirala(
    state: State<'_, AppState>,
    once: String,
    sonra: String,
    kelime: String,
    kok: Option<String>,
    adaylar: Vec<String>,
) -> CmdResult<Vec<SiraliAday>> {
    let baglam = state.baglam.clone();
    let kasa = baglam.clone();
    let sonuc =
        blocking(move || kasa.sirala(&once, &sonra, &kelime, kok.as_deref(), &adaylar)).await?;
    let sira = baglam.sira();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(BAGLAM_BOSTA).await;
        let _ = blocking(move || baglam.bosta_birak(sira)).await;
    });
    sonuc
}

// ---------------------------------------------------------------------------
// İçe ve dışa aktarma: Word, PDF, düz metin (sözleşme: src/lib/api/commands.ts)
// ---------------------------------------------------------------------------

/// Word (.docx), PDF ya da düz metin dosyasını düzenleyicinin HTML'ine çevirir.
#[tauri::command]
pub async fn belge_ice_aktar(yol: String) -> CmdResult<crate::ice_aktar::IceAktarilan> {
    blocking(move || crate::ice_aktar::ice_aktar(std::path::Path::new(&yol))).await?
}

/// Metin tanıma ilerlemesi olayı (`ocr-ilerleme`).
pub const EVENT_OCR_ILERLEME: &str = "ocr-ilerleme";

#[derive(Debug, Clone, Copy, Serialize)]
pub struct OcrIlerlemeOlayi {
    /// Tanınması biten sayfa sayısı
    pub sayfa: usize,
    /// Tanınacak sayfa sayısı
    pub toplam: usize,
}

/// Görüntü dosyasını ya da PDF'i metin tanıma (OCR) ile aktarır: PDF'in metinli sayfaları
/// olduğu gibi alınır, metinsiz sayfalar tanınır. İlerleme `ocr-ilerleme` olayıyla gelir.
#[tauri::command]
pub async fn ocr_ice_aktar(
    app: AppHandle,
    state: State<'_, AppState>,
    yol: String,
) -> CmdResult<crate::ice_aktar::IceAktarilan> {
    let ocr = state.ocr.clone();
    blocking(move || {
        ocr.ice_aktar(std::path::Path::new(&yol), &|sayfa, toplam| {
            let _ = app.emit(EVENT_OCR_ILERLEME, OcrIlerlemeOlayi { sayfa, toplam });
        })
    })
    .await?
}

/// Süren metin tanıma işini iptal eder (o anda tanınan sayfalar bitince durur).
#[tauri::command]
pub async fn ocr_iptal(state: State<'_, AppState>) -> CmdResult<()> {
    state.ocr.iptal_et();
    Ok(())
}

/// Belgeyi Word (.docx) ya da düz metin (.txt) olarak yazar; biçim uzantıdan seçilir.
/// `hecele` açıksa kelimelerin hece sınırlarına yumuşak tire konur (baskıda satır sonu bölmesi).
#[tauri::command]
pub async fn belge_disa_aktar(
    yol: String,
    bloklar: Vec<crate::disa_aktar::Blok>,
    hecele: bool,
) -> CmdResult<()> {
    blocking(move || crate::disa_aktar::disa_aktar(std::path::Path::new(&yol), &bloklar, hecele))
        .await?
}

// ---------------------------------------------------------------------------
// Anlamsal arama (sözleşme: src/lib/api/dilbilgisi.ts)
// ---------------------------------------------------------------------------

/// Arama ve dizinleme arasında sunucu açık kalsın; sonra (~1 GB) kapatılır.
const ANLAM_BOSTA: std::time::Duration = std::time::Duration::from_secs(600);

fn anlam_bosta_birak(anlam: Arc<crate::anlam::Anlam>) {
    let sira = anlam.sira();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(ANLAM_BOSTA).await;
        anlam.bosta_birak(sira).await;
    });
}

#[tauri::command]
pub async fn anlam_durumu(state: State<'_, AppState>) -> CmdResult<DilBilgisiDurumu> {
    let anlam = state.anlam.clone();
    blocking(move || anlam.durum()).await
}

#[tauri::command]
pub async fn anlam_indir(app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    let slot = state.anlam_download.clone();
    let hedef = state.anlam.dosya();
    start_download(&app, slot, MODEL_BUSY, move |report| async move {
        dilbilgisi::indir(hedef, &crate::anlam::ANLAM_MODELI, &*report).await
    })
}

#[tauri::command]
pub async fn anlam_indirme_durumu(state: State<'_, AppState>) -> CmdResult<DownloadProgress> {
    Ok(state.anlam_download.progress())
}

#[tauri::command]
pub async fn anlam_sil(state: State<'_, AppState>) -> CmdResult<()> {
    if state.anlam_download.is_active() {
        return Err(MODEL_BUSY.to_owned());
    }
    state.anlam.sil().await
}

/// Önbellekte olmayan paragrafları vektöre çevirir; yeni işlenenlerin sayısını döndürür.
#[tauri::command]
pub async fn anlam_dizinle(
    state: State<'_, AppState>,
    paragraflar: Vec<String>,
) -> CmdResult<usize> {
    let anlam = state.anlam.clone();
    let ikili = state.config().server_binary;
    let sonuc = anlam.dizinle(&ikili, &paragraflar).await;
    anlam_bosta_birak(anlam);
    sonuc
}

/// Paragrafları sorguya anlamca yakınlığına göre sıralar.
#[tauri::command]
pub async fn anlam_ara(
    state: State<'_, AppState>,
    sorgu: String,
    paragraflar: Vec<String>,
    en_cok: usize,
) -> CmdResult<Vec<crate::anlam::AnlamSonucu>> {
    let anlam = state.anlam.clone();
    let ikili = state.config().server_binary;
    let sonuc = anlam.ara(&ikili, &sorgu, &paragraflar, en_cok).await;
    anlam_bosta_birak(anlam);
    sonuc
}

/// `hedef` paragrafa anlamca en yakın paragraflar (kendisi ve hemen komşuları hariç).
#[tauri::command]
pub async fn anlam_benzerler(
    state: State<'_, AppState>,
    paragraflar: Vec<String>,
    hedef: usize,
    en_cok: usize,
) -> CmdResult<Vec<crate::anlam::AnlamSonucu>> {
    let anlam = state.anlam.clone();
    let ikili = state.config().server_binary;
    let sonuc = anlam.benzerler(&ikili, &paragraflar, hedef, en_cok).await;
    anlam_bosta_birak(anlam);
    sonuc
}

/// Metnin uzak yerlerinde anlamca çok benzeyen paragraf çiftleri (tekrarlanan sahneler).
#[tauri::command]
pub async fn anlam_tekrarlar(
    state: State<'_, AppState>,
    paragraflar: Vec<String>,
    en_cok: usize,
) -> CmdResult<Vec<crate::anlam::TekrarCifti>> {
    let anlam = state.anlam.clone();
    let ikili = state.config().server_binary;
    let sonuc = anlam.tekrarlar(&ikili, &paragraflar, en_cok).await;
    anlam_bosta_birak(anlam);
    sonuc
}

/// Her bölüm için en çok benzeyen öteki bölüm; `bolumler` paragraf dizinleriyle [bas, son).
#[tauri::command]
pub async fn anlam_bolum_benzerligi(
    state: State<'_, AppState>,
    paragraflar: Vec<String>,
    bolumler: Vec<(usize, usize)>,
) -> CmdResult<Vec<crate::anlam::BolumBenzerligi>> {
    let anlam = state.anlam.clone();
    let ikili = state.config().server_binary;
    let sonuc = anlam
        .bolum_benzerligi(&ikili, &paragraflar, &bolumler)
        .await;
    anlam_bosta_birak(anlam);
    sonuc
}

// ---------------------------------------------------------------------------
// Sözlük: çevrimdışı sözlük veritabanı (sözleşme: src/lib/api/sozluk.ts)
// ---------------------------------------------------------------------------
// Veritabanı ilk sorguda açılır; tüm sorgular engelleyici havuzda çalışır.
// Dönüş tipleri `katip-sozluk` kitaplığının yapılarıdır (camelCase JSON).

const ONERI_VARSAYILAN: usize = 8;
const ONERI_EN_COK: usize = 50;
const DEYIM_VARSAYILAN: usize = 50;
const DEYIM_EN_COK: usize = 200;
const BULMACA_VARSAYILAN: usize = 20;
const BULMACA_EN_COK: usize = 100;

fn sinirla(limit: Option<usize>, varsayilan: usize, en_cok: usize) -> usize {
    limit.unwrap_or(varsayilan).min(en_cok)
}

/// `tip` argümanı: yok/boş → hepsi; "deyim" | "atasozu" ("atasözü" de olur).
fn soz_tipi(tip: Option<&str>) -> CmdResult<Option<SozTipi>> {
    match tip.map(str::trim).filter(|t| !t.is_empty()) {
        None => Ok(None),
        Some(t) => SozTipi::coz(t)
            .map(Some)
            .ok_or_else(|| format!("Bilinmeyen söz tipi: {t}")),
    }
}

async fn sozluk_ile<T, F>(app: &AppHandle, state: &AppState, is: F) -> CmdResult<T>
where
    F: FnOnce(&Sozluk) -> Result<T, katip_sozluk::Hata> + Send + 'static,
    T: Send + 'static,
{
    let kasa = state.sozluk.clone();
    let adaylar = sozluk::aday_yollar(app.path().resource_dir().ok().as_deref());
    blocking(move || kasa.ile(&adaylar, is)).await?
}

#[tauri::command]
pub async fn sozluk_ara(
    app: AppHandle,
    state: State<'_, AppState>,
    kelime: String,
) -> CmdResult<Option<Girdi>> {
    sozluk_ile(&app, &state, move |s| s.ara(&kelime)).await
}

#[tauri::command]
pub async fn sozluk_onerile(
    app: AppHandle,
    state: State<'_, AppState>,
    onek: String,
    limit: Option<usize>,
) -> CmdResult<Vec<String>> {
    let limit = sinirla(limit, ONERI_VARSAYILAN, ONERI_EN_COK);
    sozluk_ile(&app, &state, move |s| s.onerile(&onek, limit)).await
}

#[tauri::command]
pub async fn sozluk_es_anlamlilar(
    app: AppHandle,
    state: State<'_, AppState>,
    kelime: String,
) -> CmdResult<Vec<Iliskili>> {
    sozluk_ile(&app, &state, move |s| s.es_anlamlilar(&kelime)).await
}

#[tauri::command]
pub async fn sozluk_zit_anlamlilar(
    app: AppHandle,
    state: State<'_, AppState>,
    kelime: String,
) -> CmdResult<Vec<Iliskili>> {
    sozluk_ile(&app, &state, move |s| s.zit_anlamlilar(&kelime)).await
}

#[tauri::command]
pub async fn sozluk_deyim_ara(
    app: AppHandle,
    state: State<'_, AppState>,
    sorgu: String,
    tip: Option<String>,
    limit: Option<usize>,
) -> CmdResult<Vec<Soz>> {
    let tip = soz_tipi(tip.as_deref())?;
    let limit = sinirla(limit, DEYIM_VARSAYILAN, DEYIM_EN_COK);
    sozluk_ile(&app, &state, move |s| s.deyim_ara(&sorgu, tip, limit)).await
}

#[tauri::command]
pub async fn sozluk_rastgele_atasozu(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CmdResult<Option<Soz>> {
    sozluk_ile(&app, &state, |s| s.rastgele_atasozu()).await
}

#[tauri::command]
pub async fn sozluk_kaynaklar(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CmdResult<Vec<KaynakKaydi>> {
    sozluk_ile(&app, &state, |s| Ok(s.kaynaklar().to_vec())).await
}

#[tauri::command]
pub async fn sozluk_istatistik(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CmdResult<Istatistik> {
    sozluk_ile(&app, &state, |s| s.istatistik()).await
}

#[tauri::command]
pub async fn sozluk_yanlis_yazim(
    app: AppHandle,
    state: State<'_, AppState>,
    kelime: String,
) -> CmdResult<Option<Duzeltme>> {
    sozluk_ile(&app, &state, move |s| s.yanlis_yazim(&kelime)).await
}

#[tauri::command]
pub async fn sozluk_yazim(
    app: AppHandle,
    state: State<'_, AppState>,
    kelime: String,
) -> CmdResult<Option<Yazim>> {
    sozluk_ile(&app, &state, move |s| s.yazim(&kelime)).await
}

#[tauri::command]
pub async fn sozluk_ozel_ad(
    app: AppHandle,
    state: State<'_, AppState>,
    kelime: String,
) -> CmdResult<Vec<OzelAd>> {
    sozluk_ile(&app, &state, move |s| s.ozel_ad(&kelime)).await
}

#[tauri::command]
pub async fn sozluk_bulmaca_ara(
    app: AppHandle,
    state: State<'_, AppState>,
    sorgu: String,
    limit: Option<usize>,
) -> CmdResult<Vec<Bulmaca>> {
    let limit = sinirla(limit, BULMACA_VARSAYILAN, BULMACA_EN_COK);
    sozluk_ile(&app, &state, move |s| s.bulmaca_ara(&sorgu, limit)).await
}

#[tauri::command]
pub async fn sozluk_etkisiz_kelimeler(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CmdResult<Vec<String>> {
    sozluk_ile(&app, &state, |s| s.etkisiz_kelimeler()).await
}

#[tauri::command]
pub async fn sozluk_metin_istatistigi(
    app: AppHandle,
    state: State<'_, AppState>,
    metin: String,
) -> CmdResult<dil::MetinIstatistigi> {
    sozluk_ile(&app, &state, move |s| dil::metin_istatistigi(s, &metin)).await
}

/// Editör gözüyle değerlendirme: devrik cümleler, kip geçişleri, yarım kalan
/// yerler, kişi özellikleri, hedef okura yabancı kelimeler, bölümler arası üslup.
#[tauri::command]
pub async fn dil_editor_degerlendir(
    app: AppHandle,
    state: State<'_, AppState>,
    bolumler: Vec<dil::BolumGirdisi>,
    kisiler: Vec<String>,
    okur: dil::Okur,
) -> CmdResult<dil::EditorRaporu> {
    sozluk_ile(&app, &state, move |s| {
        dil::editor_degerlendir(s, &bolumler, &kisiler, okur)
    })
    .await
}

/// Komut listesini tek yerde tutar: hem `invoke_handler` hem de sözleşme testi
/// (`commands.ts`, `dil.ts`, `dilbilgisi.ts` ve `sozluk.ts` ile karşılaştırma) aynı listeden üretilir.
macro_rules! katip_commands {
    ($($name:ident),* $(,)?) => {
        /// Kayıtlı tüm komut adları.
        pub const COMMAND_NAMES: &[&str] = &[$(stringify!($name)),*];

        pub fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
            tauri::generate_handler![$($name),*]
        }
    };
}

katip_commands![
    improve_paragraph,
    improve_selection,
    cancel_improvement,
    get_improve_stream_progress,
    generate_plot_summary,
    check_consistency,
    get_tarz_profiles,
    check_tarz_style,
    get_config,
    update_config,
    get_llm_status,
    get_server_log,
    start_llm_server,
    stop_llm_server,
    check_setup_status,
    check_llama_server,
    download_llama_server,
    download_llama_server_for_backend,
    reextract_llama_server,
    get_download_progress,
    get_model_catalog,
    get_installed_models,
    download_model,
    get_model_download_progress,
    select_model,
    delete_model,
    get_disk_usage,
    list_hugging_face_gguf,
    download_hugging_face_model,
    get_hardware_profile,
    refresh_hardware_profile,
    get_system_monitor,
    save_kitap,
    load_kitap,
    dil_cozumle,
    dil_cekimle,
    dil_hecele,
    dil_yazim_denetle,
    dil_yazim_onerisi,
    dil_deasciify,
    dil_kok_sayimi,
    dil_bolum_olcumleri,
    dil_kok_bicimleri,
    dil_uyarla,
    dilbilgisi_durumu,
    dilbilgisi_indir,
    dilbilgisi_indirme_durumu,
    dilbilgisi_sil,
    dilbilgisi_denetle,
    baglam_durumu,
    baglam_indir,
    baglam_indirme_durumu,
    baglam_sil,
    baglam_sirala,
    belge_ice_aktar,
    belge_disa_aktar,
    ocr_ice_aktar,
    ocr_iptal,
    anlam_durumu,
    anlam_indir,
    anlam_indirme_durumu,
    anlam_sil,
    anlam_dizinle,
    anlam_ara,
    kucuk_model_durumu,
    kucuk_model_indir,
    kucuk_model_indirme_durumu,
    kucuk_model_sil,
    adlar_tara,
    adlar_dizini,
    noktalama_kurallari,
    noktalama_denetle,
    duygu_tara,
    anlam_benzerler,
    anlam_tekrarlar,
    anlam_bolum_benzerligi,
    sozluk_ara,
    sozluk_onerile,
    sozluk_es_anlamlilar,
    sozluk_zit_anlamlilar,
    sozluk_deyim_ara,
    sozluk_rastgele_atasozu,
    sozluk_kaynaklar,
    sozluk_istatistik,
    sozluk_yanlis_yazim,
    sozluk_yazim,
    sozluk_ozel_ad,
    sozluk_bulmaca_ara,
    sozluk_etkisiz_kelimeler,
    sozluk_metin_istatistigi,
    dil_editor_degerlendir,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;

    fn keys(value: &serde_json::Value) -> Vec<String> {
        let mut keys: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    }

    fn sorted(mut names: Vec<&str>) -> Vec<&str> {
        names.sort_unstable();
        names
    }

    // --- Sözleşme: commands.ts ve dil.ts ---

    /// `invoke<...>('ad', { a, b })` çağrılarını (ad, argümanlar) olarak çıkarır.
    fn parse_commands_ts(source: &str) -> Vec<(String, Vec<String>)> {
        let mut found = Vec::new();
        let mut rest = source;
        while let Some(at) = rest.find("invoke<") {
            rest = &rest[at..];
            let open = rest.find("('").expect("invoke çağrısı") + 2;
            let close = open + rest[open..].find('\'').unwrap();
            let name = rest[open..close].to_owned();
            let call_end = close + rest[close..].find(')').unwrap();
            let call = &rest[close..call_end];
            let args = match (call.find('{'), call.find('}')) {
                (Some(a), Some(b)) => call[a + 1..b]
                    .split(',')
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty())
                    .collect(),
                _ => Vec::new(),
            };
            found.push((name, args));
            rest = &rest[call_end..];
        }
        found
    }

    /// Her komutun Rust tarafında beklediği argümanlar (JS camelCase adlarıyla).
    fn rust_command_args(name: &str) -> &'static [&'static str] {
        match name {
            "improve_paragraph" => &["paragraphId", "text", "plotSummary", "mode"],
            "improve_selection" => &["selectionId", "text", "plotSummary", "mode"],
            "generate_plot_summary" => &["fullText"],
            "check_consistency" => &["text", "plotSummary"],
            "check_tarz_style" => &["profileName", "text"],
            "update_config" => &["cfg"],
            "download_llama_server_for_backend" => &["backend"],
            "download_model" | "select_model" | "delete_model" => &["modelId"],
            "list_hugging_face_gguf" => &["repoId"],
            "download_hugging_face_model" => &["repoId", "filename"],
            "save_kitap" => &["filePath", "doc"],
            "load_kitap" => &["filePath"],
            "dil_cozumle" | "dil_hecele" | "dil_yazim_onerisi" => &["kelime"],
            "dil_yazim_denetle" => &["kelimeler"],
            "dil_cekimle" => &["kelime", "tur"],
            "dil_deasciify" | "sozluk_metin_istatistigi" => &["metin"],
            "dil_kok_sayimi" => &["metin", "limit"],
            "dil_bolum_olcumleri" => &["metinler"],
            "dil_kok_bicimleri" => &["metin", "kelime"],
            "dil_editor_degerlendir" => &["bolumler", "kisiler", "okur"],
            "dil_uyarla" => &["kelime", "kok", "yeniler"],
            "dilbilgisi_denetle" => &["metinler", "ayriDe"],
            "baglam_sirala" => &["once", "sonra", "kelime", "kok", "adaylar"],
            "anlam_dizinle" => &["paragraflar"],
            "belge_ice_aktar" | "ocr_ice_aktar" => &["yol"],
            "belge_disa_aktar" => &["yol", "bloklar", "hecele"],
            "anlam_ara" => &["sorgu", "paragraflar", "enCok"],
            "kucuk_model_durumu"
            | "kucuk_model_indir"
            | "kucuk_model_indirme_durumu"
            | "kucuk_model_sil" => &["tur"],
            "adlar_tara" | "adlar_dizini" | "duygu_tara" => &["paragraflar"],
            "noktalama_denetle" => &["metinler"],
            "noktalama_kurallari" => &["metinler", "virgul"],
            "anlam_benzerler" => &["paragraflar", "hedef", "enCok"],
            "anlam_tekrarlar" => &["paragraflar", "enCok"],
            "anlam_bolum_benzerligi" => &["paragraflar", "bolumler"],
            "sozluk_ara"
            | "sozluk_es_anlamlilar"
            | "sozluk_zit_anlamlilar"
            | "sozluk_yanlis_yazim"
            | "sozluk_yazim"
            | "sozluk_ozel_ad" => &["kelime"],
            "sozluk_onerile" => &["onek", "limit"],
            "sozluk_deyim_ara" => &["sorgu", "tip", "limit"],
            "sozluk_bulmaca_ara" => &["sorgu", "limit"],
            _ => &[],
        }
    }

    /// Arayüzün `invoke` çağırdığı sözleşme dosyaları ve her birinde beklenen
    /// en az komut sayısı (ayrıştırıcının sessizce boş dönmesine karşı).
    const CONTRACT_FILES: &[(&str, usize)] = &[
        ("commands.ts", 38),
        ("dil.ts", 7),
        ("dilbilgisi.ts", 19),
        ("sozluk.ts", 14),
        ("cozumleme.ts", 8),
    ];

    fn read_contract(file: &str) -> Vec<(String, Vec<String>)> {
        let path = format!("{}/../src/lib/api/{file}", env!("CARGO_MANIFEST_DIR"));
        let source = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        parse_commands_ts(&source)
    }

    #[test]
    fn every_command_in_contract_files_is_registered_with_matching_args() {
        let mut ts = Vec::new();
        for &(file, at_least) in CONTRACT_FILES {
            let found = read_contract(file);
            assert!(found.len() >= at_least, "{file} ayrıştırılamadı: {found:?}");
            ts.extend(found);
        }

        let ts_names = sorted(ts.iter().map(|(n, _)| n.as_str()).collect());
        let rust_names = sorted(COMMAND_NAMES.to_vec());
        assert_eq!(
            rust_names, ts_names,
            "komut adları commands.ts + dil.ts + dilbilgisi.ts + sozluk.ts ile aynı olmalı"
        );

        for (name, args) in &ts {
            assert_eq!(
                args.iter().map(String::as_str).collect::<Vec<_>>(),
                rust_command_args(name),
                "{name} argümanları"
            );
        }
    }

    #[test]
    fn dil_ts_declares_exactly_the_dil_commands() {
        let ts = read_contract("dil.ts");
        let ts_names = sorted(ts.iter().map(|(n, _)| n.as_str()).collect());
        let rust_names = sorted(
            COMMAND_NAMES
                .iter()
                .copied()
                .filter(|n| n.starts_with("dil_"))
                .collect(),
        );
        assert_eq!(rust_names, ts_names);
        assert_eq!(rust_names.len(), 11);
    }

    #[test]
    fn sozluk_ts_declares_exactly_the_sozluk_commands() {
        let ts = read_contract("sozluk.ts");
        let ts_names = sorted(ts.iter().map(|(n, _)| n.as_str()).collect());
        let rust_names = sorted(
            COMMAND_NAMES
                .iter()
                .copied()
                .filter(|n| n.starts_with("sozluk_"))
                .collect(),
        );
        assert_eq!(rust_names, ts_names);
        assert_eq!(rust_names.len(), 14);
    }

    // --- Sözlük: gerçek veritabanı ve sozluk.ts JSON şekilleri ---

    /// Depodaki `veri/sozluk.db`; yoksa sınama atlanır.
    fn gercek_sozluk() -> Option<Sozluk> {
        let yol = sozluk::depo_yolu();
        if !yol.is_file() {
            eprintln!("atlandı: {} yok", yol.display());
            return None;
        }
        Some(Sozluk::ac(&yol).expect("sozluk.db açılmalı"))
    }

    /// `sozluk.ts` içindeki `export interface Ad { ... }` alan adları (sıralı).
    fn ts_interface_fields(name: &str) -> Vec<String> {
        let path = format!("{}/../src/lib/api/sozluk.ts", env!("CARGO_MANIFEST_DIR"));
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{path}: {e}"))
            .replace("\r\n", "\n");
        let head = format!("export interface {name} {{");
        let start = source
            .find(&head)
            .unwrap_or_else(|| panic!("sozluk.ts içinde {name} arayüzü yok"))
            + head.len();
        let end = start + source[start..].find("\n}").expect("arayüz sonu");
        let mut fields: Vec<String> = source[start..end]
            .lines()
            .map(str::trim)
            .filter(|l| !l.starts_with("/*") && !l.starts_with('*') && !l.starts_with("//"))
            .filter_map(|l| l.split_once(':'))
            .map(|(k, _)| k.trim_end_matches('?').to_owned())
            .collect();
        fields.sort();
        fields
    }

    fn assert_shape(name: &str, value: &serde_json::Value) {
        assert_eq!(keys(value), ts_interface_fields(name), "{name} alanları");
    }

    #[test]
    fn sozluk_gercek_veritabani_ve_json_sekilleri() {
        let Some(s) = gercek_sozluk() else { return };

        // emek: tanımlar ve eş anlamlılar.
        let emek = s.ara("emek").unwrap().expect("emek sözlükte olmalı");
        assert_eq!(emek.kelime, "emek");
        assert!(emek.turler.iter().any(|g| !g.tanimlar.is_empty()));
        assert!(!emek.es_anlamlilar.is_empty());
        let v = serde_json::to_value(&emek).unwrap();
        assert_shape("Girdi", &v);
        assert_eq!(v["eslesme"], "tam");
        assert_shape("TurGrubu", &v["turler"][0]);
        assert!(v["turler"][0]["tur"].is_string());
        assert_shape("Tanim", &v["turler"][0]["tanimlar"][0]);
        assert_shape("Iliskili", &v["esAnlamlilar"][0]);
        let ornekli = emek
            .turler
            .iter()
            .flat_map(|g| &g.tanimlar)
            .find(|t| !t.ornekler.is_empty())
            .expect("emek için örnek cümle");
        assert_shape(
            "Ornek",
            &serde_json::to_value(&ornekli.ornekler[0]).unwrap(),
        );

        // Çekimli biçim köke yönlenir.
        let v = serde_json::to_value(s.ara("gözler").unwrap().unwrap()).unwrap();
        assert_eq!(v["kelime"], "göz");
        assert_eq!(v["eslesme"], "cekim");
        assert!(s.ara("zxqwvbn").unwrap().is_none());

        // Deyim araması atasözünü bulur.
        let sozler = s.deyim_ara("damlaya", None, 20).unwrap();
        let damla = sozler
            .iter()
            .find(|x| x.tip == SozTipi::Atasozu && x.metin.to_lowercase().contains("göl olur"))
            .expect("damlaya damlaya göl olur");
        let v = serde_json::to_value(damla).unwrap();
        assert_shape("Soz", &v);
        assert_eq!(v["tip"], "atasozu");
        assert_shape("SozAnlami", &v["anlamlar"][0]);
        assert!(s
            .deyim_ara("damlaya", Some(SozTipi::Deyim), 20)
            .unwrap()
            .iter()
            .all(|x| x.tip == SozTipi::Deyim));
        assert!(s.rastgele_atasozu().unwrap().is_some());

        // Öneri, yazım, yanlış yazım.
        assert!(s.onerile("eme", 8).unwrap().contains(&"emek".to_owned()));
        let duzeltme = s.yanlis_yazim("herkez").unwrap().expect("herkez → herkes");
        assert_eq!(duzeltme.dogru, "herkes");
        assert_shape("Duzeltme", &serde_json::to_value(&duzeltme).unwrap());
        let yazim = s.yazim("kitap").unwrap().expect("kitap yazım listesinde");
        assert_shape("Yazim", &serde_json::to_value(&yazim).unwrap());

        // Özel ad, bulmaca, etkisiz kelimeler.
        let adlar = s.ozel_ad("ankara").unwrap();
        assert!(!adlar.is_empty());
        let v = serde_json::to_value(&adlar[0]).unwrap();
        assert_shape("OzelAd", &v);
        assert!(["kisi", "yer"].contains(&v["tur"].as_str().unwrap()));
        let bulmaca = s.bulmaca_ara("başkent", 5).unwrap();
        if let Some(b) = bulmaca.first() {
            assert_shape("Bulmaca", &serde_json::to_value(b).unwrap());
        }
        let etkisiz = s.etkisiz_kelimeler().unwrap();
        assert!(etkisiz.iter().any(|k| k == "ve"));

        // Metin istatistiği.
        let v = serde_json::to_value(dil::metin_istatistigi(&s, "Kitaba göz attı.").unwrap());
        let v = v.unwrap();
        assert_shape("MetinIstatistigi", &v);
        assert_shape("BulunanSoz", &v["sozler"][0]);
        assert_shape("Uslup", &v["uslup"]);
        let metin = format!(
            "Dîvan toplandı. Divan dağıldı. {}",
            "Sanki kuş uçtu. ".repeat(100)
        );
        let v = serde_json::to_value(dil::metin_istatistigi(&s, &metin).unwrap()).unwrap();
        assert_shape("YazimGrubu", &v["tutarlilik"][0]);
        assert_shape("YazimBicimi", &v["tutarlilik"][0]["bicimler"][0]);
        assert_shape("AyniBaslangic", &v["uslup"]["ayniBaslangiclar"][0]);
        assert_shape("DolguKelime", &v["uslup"]["dolguKelimeler"][0]);

        // Kaynaklar ve istatistik.
        let v = serde_json::to_value(s.kaynaklar()).unwrap();
        assert_shape("KaynakKaydi", &v[0]);
        assert_shape("Sayim", &v[0]["sayim"]);
        let v = serde_json::to_value(s.istatistik().unwrap()).unwrap();
        let mut beklenen = ts_interface_fields("Sayim");
        beklenen.extend(["semaSurumu", "kelime", "anlamMetni"].map(String::from));
        beklenen.sort();
        assert_eq!(keys(&v), beklenen, "Istatistik = Sayim + üç alan (flatten)");
        assert!(v["madde"].as_u64().unwrap() > 10_000);
    }

    #[test]
    fn sozluk_argumanlari() {
        assert_eq!(sinirla(None, 8, 50), 8);
        assert_eq!(sinirla(Some(1000), 8, 50), 50);
        assert_eq!(sinirla(Some(0), 8, 50), 0);
        assert_eq!(soz_tipi(None).unwrap(), None);
        assert_eq!(soz_tipi(Some(" ")).unwrap(), None);
        assert_eq!(soz_tipi(Some("deyim")).unwrap(), Some(SozTipi::Deyim));
        assert_eq!(soz_tipi(Some("atasozu")).unwrap(), Some(SozTipi::Atasozu));
        assert_eq!(soz_tipi(Some("atasözü")).unwrap(), Some(SozTipi::Atasozu));
        assert!(soz_tipi(Some("masal")).unwrap_err().contains("masal"));
    }

    // --- Sözleşme: types.ts JSON şekilleri ---

    #[test]
    fn llm_status_keys() {
        let v = serde_json::to_value(LlmStatus {
            running: true,
            healthy: false,
            endpoint: "http://127.0.0.1:8089".into(),
            model_path: "m.gguf".into(),
            last_error: String::new(),
        })
        .unwrap();
        assert_eq!(
            keys(&v),
            ["endpoint", "healthy", "lastError", "modelPath", "running"]
        );
        assert_eq!(v["lastError"], "");
    }

    #[test]
    fn setup_status_keys() {
        let v = serde_json::to_value(SetupStatus {
            status: "ready",
            llama_installed: true,
            llama_path: "p".into(),
            zip_exists: false,
            model_installed: true,
            model_path: "m".into(),
            model_partial_bytes: 0,
            recommended_model_id: "id".into(),
            default_model_name: "n".into(),
            default_model_size: "s".into(),
            default_model_id: "id".into(),
            hardware_summary: "h".into(),
            recommended_backend: "cpu".into(),
            has_gpu: false,
        })
        .unwrap();
        assert_eq!(
            keys(&v),
            [
                "defaultModelID",
                "defaultModelName",
                "defaultModelSize",
                "hardwareSummary",
                "hasGPU",
                "llamaInstalled",
                "llamaPath",
                "modelInstalled",
                "modelPartialBytes",
                "modelPath",
                "recommendedBackend",
                "recommendedModelID",
                "status",
                "zipExists"
            ]
        );
    }

    #[test]
    fn llama_server_info_and_stream_progress_keys() {
        let v = serde_json::to_value(LlamaServerInfo {
            installed: true,
            path: "p".into(),
            zip_exists: true,
        })
        .unwrap();
        assert_eq!(keys(&v), ["installed", "path", "zipExists"]);

        let v = serde_json::to_value(StreamProgress {
            text: "t".into(),
            streaming: true,
        })
        .unwrap();
        assert_eq!(v, serde_json::json!({"text": "t", "streaming": true}));
    }

    #[test]
    fn system_monitor_keys() {
        let v = serde_json::to_value(SystemMonitor {
            total_ram_bytes: 1,
            available_ram_bytes: 1,
            used_ram_bytes: 0,
            cpu_cores: 8,
            gpus: vec![GpuInfo {
                id: "0".into(),
                name: "RTX".into(),
                vram_mb: 8192,
                backend: "cuda".into(),
            }],
            llm_running: false,
            llm_healthy: false,
        })
        .unwrap();
        assert_eq!(
            keys(&v),
            [
                "availableRAMBytes",
                "cpuCores",
                "gpus",
                "llmHealthy",
                "llmRunning",
                "totalRAMBytes",
                "usedRAMBytes"
            ]
        );
        assert_eq!(keys(&v["gpus"][0]), ["backend", "id", "name", "vramMB"]);
    }

    #[test]
    fn download_progress_event_shape() {
        let v = serde_json::to_value(DownloadProgressEvent {
            kind: "model",
            progress: DownloadProgress::new("İndiriliyor...", 10, 1, 10),
        })
        .unwrap();
        assert_eq!(
            v,
            serde_json::json!({
                "kind": "model",
                "progress": {"status": "İndiriliyor...", "percent": 10, "downloaded": 1, "total": 10}
            })
        );
        assert_eq!(EVENT_IMPROVE_STREAM, "improve-stream");
        assert_eq!(EVENT_DOWNLOAD_PROGRESS, "download-progress");
        assert_eq!(EVENT_OCR_ILERLEME, "ocr-ilerleme");
        let v = serde_json::to_value(OcrIlerlemeOlayi {
            sayfa: 1,
            toplam: 3,
        })
        .unwrap();
        assert_eq!(v, serde_json::json!({"sayfa": 1, "toplam": 3}));
    }

    #[test]
    fn ice_aktarilan_keys() {
        let v = serde_json::to_value(crate::ice_aktar::IceAktarilan {
            html: String::new(),
            ad: "a".into(),
            paragraf: 0,
            not: None,
            taranmis_sayfa: 2,
            duzeltme: 0,
        })
        .unwrap();
        assert_eq!(
            keys(&v),
            ["ad", "duzeltme", "html", "not", "paragraf", "taranmisSayfa"]
        );
    }

    #[test]
    fn diff_result_keys_and_summaries() {
        let unchanged = build_diff_result("p1".into(), "Aynı metin.".into(), "Aynı metin.".into());
        assert_eq!(unchanged.summary, "Değişiklik önerilmedi.");
        assert_eq!(unchanged.change_type, "style");
        let v = serde_json::to_value(&unchanged).unwrap();
        assert_eq!(
            keys(&v),
            [
                "changeType",
                "diffs",
                "improved",
                "original",
                "paragraphId",
                "summary"
            ]
        );
        assert_eq!(
            v["diffs"],
            serde_json::json!([{"type": "equal", "text": "Aynı metin."}])
        );

        let replaced = build_diff_result(
            "p2".into(),
            "Ben okula gidicem.".into(),
            "Ben okula gideceğim.".into(),
        );
        assert_eq!(replaced.paragraph_id, "p2");
        assert_eq!(replaced.summary, "2 düzeltme önerildi.");
        assert_eq!(replaced.change_type, "grammar");
        assert_eq!(replaced.improved, "Ben okula gideceğim.");

        let inserted = build_diff_result(
            "p3".into(),
            "Geldim gördüm.".into(),
            "Geldim, gördüm ve yendim.".into(),
        );
        assert_eq!(inserted.change_type, "grammar");
        assert!(inserted.summary.ends_with("düzeltme önerildi."));

        let only_insert = build_diff_result("p4".into(), "Geldim".into(), "Geldim işte".into());
        assert_eq!(only_insert.summary, "1 düzeltme önerildi.");
    }

    #[test]
    fn change_summary_helper_matches_go() {
        let chunk = |kind, text: &str| DiffChunk {
            kind,
            text: text.into(),
        };
        assert_eq!(format_change_summary(&[], 3), "3 düzeltme önerildi.");
        assert_eq!(
            format_change_summary(&[chunk(DiffType::Insert, "x")], 1),
            "1 düzeltme önerildi."
        );
        assert_eq!(
            format_change_summary(
                &[
                    chunk(DiffType::Delete, "gidicem"),
                    chunk(DiffType::Insert, "çok uzun bir şekilde gideceğim")
                ],
                1
            ),
            "\"gidicem\" → \"çok uzun bir şe...\""
        );
        assert_eq!(infer_change_type(&[chunk(DiffType::Equal, "x")]), "style");
        assert_eq!(
            infer_change_type(&[chunk(DiffType::Delete, "x")]),
            "grammar"
        );
    }

    #[test]
    fn preview_truncates_on_char_boundaries() {
        assert_eq!(truncate_preview("kısa"), "kısa");
        assert_eq!(truncate_preview("ğğğğğğğğğğğğğğğ"), "ğğğğğğğğğğğğğğğ"); // tam 15
        assert_eq!(truncate_preview("ğğğğğğğğğğğğğğğş"), "ğğğğğğğğğğğğğğğ...");
        assert_eq!(
            truncate_preview("İstanbul'un şırıl şırıl"),
            "İstanbul'un şır..."
        );
    }

    #[test]
    fn secili_model_dosyasi_kurulu_sayilir() {
        let tmp = tempfile::tempdir().unwrap();
        // Katalogda olmayan (ör. 0.7.0'da çıkarılan) bir model dosyası.
        let eski = tmp.path().join("Turkcell-LLM-7b-v1.Q4_K_M.gguf");
        std::fs::write(&eski, b"gguf").unwrap();
        assert!(secili_model_yerinde(&eski.to_string_lossy()));

        let bos = tmp.path().join("bos.gguf");
        std::fs::write(&bos, b"").unwrap();
        assert!(!secili_model_yerinde(&bos.to_string_lossy()));
        assert!(!secili_model_yerinde(
            &tmp.path().join("yok.gguf").to_string_lossy()
        ));
        assert!(!secili_model_yerinde(&tmp.path().to_string_lossy()));
        assert!(!secili_model_yerinde(""));
    }

    #[test]
    fn setup_state_priority() {
        assert_eq!(setup_state(false, true, true, 0), "zip_found");
        assert_eq!(setup_state(false, false, true, 5), "llama_missing");
        assert_eq!(setup_state(true, true, false, 5), "model_partial");
        assert_eq!(setup_state(true, false, false, 0), "model_missing");
        assert_eq!(setup_state(true, true, true, 0), "ready");
    }

    // --- start_llm_server ayar türetme ---

    fn gpu_profile() -> Profile {
        Profile {
            total_ram_bytes: 16 << 30,
            cpu_cores: 12,
            gpus: vec![GpuInfo {
                id: "0".into(),
                name: "RTX".into(),
                vram_mb: 8192,
                backend: "cuda".into(),
            }],
            recommended_backend: "cuda".into(),
            has_gpu_acceleration: true,
            ..Profile::default()
        }
    }

    fn cpu_profile() -> Profile {
        Profile {
            total_ram_bytes: 16 << 30,
            cpu_cores: 4,
            recommended_backend: "cpu".into(),
            ..Profile::default()
        }
    }

    fn ready_config() -> AppConfig {
        AppConfig {
            server_binary: "llama-server".into(),
            model_path: "m.gguf".into(),
            threads: 6,
            ..AppConfig::default()
        }
    }

    #[test]
    fn server_config_requires_paths() {
        let mut config = AppConfig::default();
        assert_eq!(
            server_config_from(&config, &cpu_profile()).unwrap_err(),
            "llama-server binary yolu ayarlanmamış"
        );
        config.server_binary = "llama-server".into();
        assert_eq!(
            server_config_from(&config, &cpu_profile()).unwrap_err(),
            "model dosyası yolu ayarlanmamış"
        );
    }

    #[test]
    fn server_config_gpu_layer_rules() {
        // GPU yok → her zaman 0.
        let sc = server_config_from(&ready_config(), &cpu_profile()).unwrap();
        assert_eq!(sc.gpu_layers, 0);
        assert_eq!(
            (sc.host.as_str(), sc.port, sc.ctx_size, sc.threads),
            ("127.0.0.1", 8089, 4096, 6)
        );

        // GPU var, auto → tüm katmanlar (-1).
        let sc = server_config_from(&ready_config(), &gpu_profile()).unwrap();
        assert_eq!(sc.gpu_layers, -1);

        // GPU var ama backend "cpu" seçilmiş → 0.
        let config = AppConfig {
            backend: "cpu".into(),
            ..ready_config()
        };
        assert_eq!(
            server_config_from(&config, &gpu_profile())
                .unwrap()
                .gpu_layers,
            0
        );

        // gpuLayers 0 ve GPU backend → -1'e yükseltilir; açık değer korunur.
        let config = AppConfig {
            gpu_layers: 0,
            backend: "vulkan".into(),
            ..ready_config()
        };
        assert_eq!(
            server_config_from(&config, &gpu_profile())
                .unwrap()
                .gpu_layers,
            -1
        );
        let config = AppConfig {
            gpu_layers: 24,
            ..ready_config()
        };
        assert_eq!(
            server_config_from(&config, &gpu_profile())
                .unwrap()
                .gpu_layers,
            24
        );

        // threads <= 0 → donanıma göre.
        let config = AppConfig {
            threads: 0,
            ..ready_config()
        };
        assert_eq!(
            server_config_from(&config, &gpu_profile()).unwrap().threads,
            8
        );
        assert_eq!(
            server_config_from(&config, &cpu_profile()).unwrap().threads,
            4
        );
    }
}
