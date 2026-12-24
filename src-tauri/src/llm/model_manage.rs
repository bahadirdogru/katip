//! Model dosyalarının yönetimi (disk kullanımı, silme) ve HuggingFace erişimi.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::downloader::{
    download_resumable, part_path, DownloadProgress, ProgressFn, ResumableDownload,
};
use super::models::{find_model_by_id, is_model_downloaded};
use super::{error_chain, HTTP};
use crate::paths;

const HF_BASE: &str = "https://huggingface.co";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsage {
    pub total_bytes: u64,
    pub model_count: u32,
}

pub fn disk_usage_in(dir: &Path) -> Result<DiskUsage, String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(DiskUsage::default()),
        Err(e) => return Err(format!("model dizini okunamadı: {e}")),
    };

    let mut usage = DiskUsage::default();
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().ends_with(".gguf") {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            continue;
        }
        usage.total_bytes += meta.len();
        usage.model_count += 1;
    }
    Ok(usage)
}

pub fn disk_usage() -> Result<DiskUsage, String> {
    disk_usage_in(&paths::model_dir())
}

pub fn delete_model_in(dir: &Path, model_id: &str) -> Result<(), String> {
    let model =
        find_model_by_id(model_id).ok_or_else(|| format!("model bulunamadı: {model_id}"))?;
    let path = dir.join(model.filename);
    match std::fs::remove_file(&path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("model silinemedi: {e}")),
    }
    let _ = std::fs::remove_file(part_path(&path));
    Ok(())
}

pub fn delete_model(model_id: &str) -> Result<(), String> {
    delete_model_in(&paths::model_dir(), model_id)
}

/// İndirilmiş katalog modelinin dosya yolu.
pub fn model_path_for_id(model_id: &str) -> Result<PathBuf, String> {
    let model =
        find_model_by_id(model_id).ok_or_else(|| format!("model bulunamadı: {model_id}"))?;
    if !is_model_downloaded(model.filename) {
        return Err(format!("model indirilmemiş: {model_id}"));
    }
    Ok(paths::model_path(model.filename))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HfRepoFile {
    pub filename: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct HfTreeEntry {
    path: String,
    size: u64,
    #[serde(rename = "type")]
    kind: String,
}

fn normalize_repo_id(repo_id: &str) -> String {
    repo_id.trim().trim_matches('/').trim().to_owned()
}

fn gguf_files(repo_id: &str, base: &str, entries: Vec<HfTreeEntry>) -> Vec<HfRepoFile> {
    entries
        .into_iter()
        .filter(|e| e.kind == "file" && e.path.to_lowercase().ends_with(".gguf"))
        .filter_map(|e| {
            // Dosya adı her zaman yolun son bileşenidir (yerel dizin dışına çıkılamaz).
            let filename = e.path.rsplit('/').next().unwrap_or_default().to_owned();
            if filename.is_empty() || filename.contains(['\\', ':']) || filename.starts_with("..") {
                return None;
            }
            Some(HfRepoFile {
                url: format!("{base}/{repo_id}/resolve/main/{}", e.path),
                filename,
                size: e.size,
            })
        })
        .collect()
}

pub async fn list_hugging_face_gguf(repo_id: &str, token: &str) -> Result<Vec<HfRepoFile>, String> {
    list_gguf_at(HF_BASE, repo_id, token).await
}

async fn list_gguf_at(base: &str, repo_id: &str, token: &str) -> Result<Vec<HfRepoFile>, String> {
    let repo_id = normalize_repo_id(repo_id);
    if repo_id.is_empty() {
        return Err("HuggingFace repo ID boş olamaz".into());
    }

    let mut req = HTTP.get(format!("{base}/api/models/{repo_id}/tree/main"));
    if !token.is_empty() {
        req = req.bearer_auth(token);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| format!("HuggingFace API hatası: {}", error_chain(&e)))?;

    let status = resp.status();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err("erişim reddedildi — gated model için HF token gerekli".into());
    }
    if status != reqwest::StatusCode::OK {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!(
            "HuggingFace API HTTP {}: {}",
            status.as_u16(),
            body
        ));
    }

    let entries: Vec<HfTreeEntry> = resp
        .json()
        .await
        .map_err(|e| format!("yanıt okunamadı: {}", error_chain(&e)))?;

    let files = gguf_files(&repo_id, base, entries);
    if files.is_empty() {
        return Err("repoda GGUF dosyası bulunamadı".into());
    }
    Ok(files)
}

/// HuggingFace reposundaki bir GGUF dosyasını model dizinine indirir ve nihai
/// dosya yolunu döndürür.
pub async fn download_hugging_face_file(
    repo_id: &str,
    filename: &str,
    token: &str,
    report: &ProgressFn,
) -> Result<PathBuf, String> {
    download_hf_file_at(
        HF_BASE,
        &paths::model_dir(),
        repo_id,
        filename,
        token,
        report,
    )
    .await
}

async fn download_hf_file_at(
    base: &str,
    dest_dir: &Path,
    repo_id: &str,
    filename: &str,
    token: &str,
    report: &ProgressFn,
) -> Result<PathBuf, String> {
    let files = list_gguf_at(base, repo_id, token).await?;
    let target = files
        .iter()
        .find(|f| f.filename == filename)
        .ok_or_else(|| format!("dosya bulunamadı: {filename}"))?;

    tokio::fs::create_dir_all(dest_dir)
        .await
        .map_err(|e| format!("dizin oluşturulamadı: {e}"))?;
    let dest = dest_dir.join(&target.filename);

    report(DownloadProgress::new(
        format!("{} indiriliyor...", target.filename),
        0,
        0,
        target.size,
    ));

    let (downloaded, total) = download_resumable(
        &ResumableDownload {
            url: &target.url,
            dest: &dest,
            token,
            expected_total: target.size,
            http_error_label: "indirme hatası",
        },
        report,
    )
    .await?;

    report(DownloadProgress::new("Tamamlandı!", 100, downloaded, total));
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::test_http::{self, Reply};
    use std::sync::{Arc, Mutex};

    #[test]
    fn disk_usage_counts_only_gguf_files() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(
            disk_usage_in(&tmp.path().join("yok")).unwrap(),
            DiskUsage::default()
        );
        std::fs::write(tmp.path().join("a.gguf"), [0u8; 10]).unwrap();
        std::fs::write(tmp.path().join("b.gguf"), [0u8; 5]).unwrap();
        std::fs::write(tmp.path().join("c.gguf.part"), [0u8; 100]).unwrap();
        std::fs::write(tmp.path().join("not.txt"), [0u8; 100]).unwrap();
        std::fs::create_dir(tmp.path().join("dizin.gguf")).unwrap();
        let usage = disk_usage_in(tmp.path()).unwrap();
        assert_eq!(
            usage,
            DiskUsage {
                total_bytes: 15,
                model_count: 2
            }
        );
        assert_eq!(
            serde_json::to_value(usage).unwrap(),
            serde_json::json!({"totalBytes": 15, "modelCount": 2})
        );
    }

    #[test]
    fn delete_model_removes_file_and_part() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("gemma-4-12b-it-qat-q4_0.gguf");
        std::fs::write(&file, "x").unwrap();
        std::fs::write(part_path(&file), "x").unwrap();
        delete_model_in(tmp.path(), "gemma4-12b-qat-q4").unwrap();
        assert!(!file.exists());
        assert!(!part_path(&file).exists());
        // Olmayan dosyayı silmek hata değildir.
        delete_model_in(tmp.path(), "gemma4-12b-qat-q4").unwrap();
        assert_eq!(
            delete_model_in(tmp.path(), "yok").unwrap_err(),
            "model bulunamadı: yok"
        );
    }

    #[test]
    fn repo_id_normalization() {
        assert_eq!(
            normalize_repo_id("  /Qwen/Qwen2.5-GGUF/ "),
            "Qwen/Qwen2.5-GGUF"
        );
        assert_eq!(normalize_repo_id(" / "), "");
    }

    fn tree_json() -> &'static str {
        r#"[
            {"type":"file","path":"README.md","size":10},
            {"type":"directory","path":"klasor.gguf","size":0},
            {"type":"file","path":"model.Q4_K_M.gguf","size":20,"oid":"x"},
            {"type":"file","path":"alt/Model-F16.GGUF","size":40},
            {"type":"file","path":"alt/..\\kotu.gguf","size":1}
        ]"#
    }

    #[test]
    fn gguf_filtering_and_urls() {
        let entries: Vec<HfTreeEntry> = serde_json::from_str(tree_json()).unwrap();
        let files = gguf_files("kullanici/repo", HF_BASE, entries);
        assert_eq!(
            files,
            [
                HfRepoFile {
                    filename: "model.Q4_K_M.gguf".into(),
                    size: 20,
                    url: "https://huggingface.co/kullanici/repo/resolve/main/model.Q4_K_M.gguf"
                        .into(),
                },
                HfRepoFile {
                    filename: "Model-F16.GGUF".into(),
                    size: 40,
                    url: "https://huggingface.co/kullanici/repo/resolve/main/alt/Model-F16.GGUF"
                        .into(),
                },
            ]
        );
        assert_eq!(
            serde_json::to_value(&files[0]).unwrap(),
            serde_json::json!({
                "filename": "model.Q4_K_M.gguf",
                "size": 20,
                "url": "https://huggingface.co/kullanici/repo/resolve/main/model.Q4_K_M.gguf"
            })
        );
    }

    #[tokio::test]
    async fn empty_repo_id_is_rejected() {
        assert_eq!(
            list_hugging_face_gguf("  / ", "").await.unwrap_err(),
            "HuggingFace repo ID boş olamaz"
        );
    }

    #[tokio::test]
    async fn listing_and_download_against_local_server() {
        const DATA: &[u8] = b"GGUF-icerik-20-bayt!";
        let requests = Arc::new(Mutex::new(Vec::<String>::new()));
        let log = requests.clone();
        let base = test_http::serve(move |req| {
            log.lock().unwrap().push(req.to_owned());
            let path = req.split_whitespace().nth(1).unwrap_or("");
            match path {
                "/api/models/kullanici/repo/tree/main" => Reply::full(
                    "200 OK",
                    "Content-Type: application/json\r\n",
                    tree_json().as_bytes(),
                ),
                "/kullanici/repo/resolve/main/model.Q4_K_M.gguf" => Reply::full("200 OK", "", DATA),
                "/api/models/gizli/repo/tree/main" => Reply::full("401 Unauthorized", "", b"{}"),
                "/api/models/bos/repo/tree/main" => Reply::full("200 OK", "", b"[]"),
                _ => Reply::full("404 Not Found", "", b"Repository not found"),
            }
        })
        .await;

        let files = list_gguf_at(&base, " /kullanici/repo/ ", "hf_tok")
            .await
            .unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(
            test_http::header(&requests.lock().unwrap()[0], "authorization"),
            Some("Bearer hf_tok")
        );

        assert_eq!(
            list_gguf_at(&base, "gizli/repo", "").await.unwrap_err(),
            "erişim reddedildi — gated model için HF token gerekli"
        );
        assert_eq!(
            list_gguf_at(&base, "bos/repo", "").await.unwrap_err(),
            "repoda GGUF dosyası bulunamadı"
        );
        assert_eq!(
            list_gguf_at(&base, "yok/repo", "").await.unwrap_err(),
            "HuggingFace API HTTP 404: Repository not found"
        );

        let tmp = tempfile::tempdir().unwrap();
        let seen = Arc::new(Mutex::new(Vec::<DownloadProgress>::new()));
        let sink = seen.clone();
        let report = move |p: DownloadProgress| sink.lock().unwrap().push(p);

        let dest = download_hf_file_at(
            &base,
            &tmp.path().join("models"),
            "kullanici/repo",
            "model.Q4_K_M.gguf",
            "",
            &report,
        )
        .await
        .unwrap();
        assert_eq!(dest, tmp.path().join("models").join("model.Q4_K_M.gguf"));
        assert_eq!(std::fs::read(&dest).unwrap(), DATA);
        {
            let seen = seen.lock().unwrap();
            assert_eq!(
                seen.first().unwrap().status,
                "model.Q4_K_M.gguf indiriliyor..."
            );
            assert_eq!(
                *seen.last().unwrap(),
                DownloadProgress::new("Tamamlandı!", 100, 20, 20)
            );
        }

        let err = download_hf_file_at(
            &base,
            tmp.path(),
            "kullanici/repo",
            "olmayan.gguf",
            "",
            &report,
        )
        .await
        .unwrap_err();
        assert_eq!(err, "dosya bulunamadı: olmayan.gguf");
    }
}
