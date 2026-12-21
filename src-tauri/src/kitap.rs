//! `.kitap` paketi: içinde `content.html`, `metadata.json`, `history.json` ve
//! `comments.json` bulunan bir ZIP arşivi. İçerik HTML'dir; 0.5.0 ve öncesi aynı
//! HTML'i `content.md` adıyla yazardı, o dosyalar da okunur. Anahtarlar ve zaman biçimi (RFC 3339)
//! Go sürümünün yazdığı dosyalarla aynıdır.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Deserializer, Serialize};

fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// `null` değerini türün varsayılanına çevirir (Go, boş dilimleri `null` yazar).
pub(crate) fn null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

/// Geçerli bir RFC 3339 zamanı aynen korunur; boş ya da geçersiz değer "şimdi" olur.
fn lenient_timestamp<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let raw = Option::<String>::deserialize(deserializer)?.unwrap_or_default();
    if chrono::DateTime::parse_from_rfc3339(&raw).is_ok() {
        Ok(raw)
    } else {
        Ok(now_rfc3339())
    }
}

/// Tam sayı bekler ama arayüzden gelebilecek ondalıklı sayıyı da kabul eder.
fn lenient_int<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    let raw = Option::<f64>::deserialize(deserializer)?.unwrap_or(0.0);
    Ok(if raw.is_finite() {
        raw.round() as i64
    } else {
        0
    })
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Metadata {
    #[serde(deserialize_with = "null_as_default")]
    pub title: String,
    #[serde(deserialize_with = "null_as_default")]
    pub author: String,
    #[serde(deserialize_with = "lenient_timestamp")]
    pub created_at: String,
    #[serde(deserialize_with = "lenient_timestamp")]
    pub updated_at: String,
    #[serde(deserialize_with = "null_as_default")]
    pub plot_summary: String,
    #[serde(deserialize_with = "lenient_int", skip_serializing_if = "is_zero")]
    pub base_font_size: i64,
    #[serde(
        deserialize_with = "null_as_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub font_family: String,
}

impl Default for Metadata {
    fn default() -> Self {
        let now = now_rfc3339();
        Self {
            title: String::new(),
            author: String::new(),
            created_at: now.clone(),
            updated_at: now,
            plot_summary: String::new(),
            base_font_size: 0,
            font_family: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Revision {
    pub id: String,
    #[serde(deserialize_with = "lenient_timestamp")]
    pub timestamp: String,
    pub author: String,
    pub change_log: String,
}

impl Default for Revision {
    fn default() -> Self {
        Self {
            id: String::new(),
            timestamp: now_rfc3339(),
            author: String::new(),
            change_log: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CommentReply {
    pub id: String,
    pub author: String,
    pub text: String,
    #[serde(deserialize_with = "lenient_timestamp")]
    pub timestamp: String,
}

impl Default for CommentReply {
    fn default() -> Self {
        Self {
            id: String::new(),
            author: String::new(),
            text: String::new(),
            timestamp: now_rfc3339(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CommentThread {
    pub id: String,
    pub quote: String,
    pub resolved: bool,
    #[serde(deserialize_with = "null_as_default")]
    pub replies: Vec<CommentReply>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Document {
    pub metadata: Metadata,
    #[serde(deserialize_with = "null_as_default")]
    pub history: Vec<Revision>,
    #[serde(deserialize_with = "null_as_default")]
    pub comments: Vec<CommentThread>,
    #[serde(deserialize_with = "null_as_default")]
    pub content: String,
}

fn temp_path_for(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    path.with_file_name(name)
}

/// Belgeyi `.kitap` dosyasına yazar. Önce geçici dosyaya yazılıp sonra yeniden
/// adlandırılır; böylece yarıda kalan bir kayıt mevcut dosyayı bozmaz.
pub fn write(doc: &Document, file_path: &Path) -> Result<(), String> {
    let tmp = temp_path_for(file_path);
    let result = write_zip(doc, &tmp).and_then(|()| {
        std::fs::rename(&tmp, file_path).map_err(|e| format!("dosya kaydedilemedi: {e}"))
    });
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// Belgenin HTML içeriğinin paketteki adı.
const ICERIK_DOSYASI: &str = "content.html";
/// 0.5.0 ve öncesinin kullandığı ad (içerik yine HTML'dir).
const ESKI_ICERIK_DOSYASI: &str = "content.md";

fn write_zip(doc: &Document, path: &Path) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("dosya oluşturulamadı: {e}"))?;
    let err = |e: &dyn std::fmt::Display| format!("dosya yazılamadı: {e}");
    let json = |v: Result<Vec<u8>, serde_json::Error>| v.map_err(|e| err(&e));

    // İçerik eski adla da yazılır: 0.5.0 ve öncesi yalnızca onu tanır, yoksa belgeyi boş açar.
    let parts: [(&str, Vec<u8>); 5] = [
        (ICERIK_DOSYASI, doc.content.clone().into_bytes()),
        (ESKI_ICERIK_DOSYASI, doc.content.clone().into_bytes()),
        (
            "metadata.json",
            json(serde_json::to_vec_pretty(&doc.metadata))?,
        ),
        (
            "history.json",
            json(serde_json::to_vec_pretty(&doc.history))?,
        ),
        (
            "comments.json",
            json(serde_json::to_vec_pretty(&doc.comments))?,
        ),
    ];

    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut zip = zip::ZipWriter::new(file);
    for (name, bytes) in parts {
        zip.start_file(name, options).map_err(|e| err(&e))?;
        zip.write_all(&bytes).map_err(|e| err(&e))?;
    }
    let file = zip.finish().map_err(|e| err(&e))?;
    file.sync_all().map_err(|e| err(&e))
}

/// `.kitap` dosyasını okur. Eksik ya da bozuk JSON parçaları (Go sürümündeki gibi)
/// yok sayılır ve varsayılan değerler kullanılır.
pub fn read(file_path: &Path) -> Result<Document, String> {
    let err = |e: &dyn std::fmt::Display| format!(".kitap dosyası açılamadı: {e}");
    let file = std::fs::File::open(file_path).map_err(|e| err(&e))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| err(&e))?;

    let mut doc = Document::default();
    // Pakette iki ad da varsa yenisi geçerlidir.
    let mut yeni_icerik = false;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| err(&e))?;
        let name = entry.name().to_owned();
        if !matches!(
            name.as_str(),
            ICERIK_DOSYASI
                | ESKI_ICERIK_DOSYASI
                | "metadata.json"
                | "history.json"
                | "comments.json"
        ) {
            continue;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).map_err(|e| err(&e))?;
        match name.as_str() {
            ICERIK_DOSYASI => {
                doc.content = String::from_utf8_lossy(&bytes).into_owned();
                yeni_icerik = true;
            }
            ESKI_ICERIK_DOSYASI => {
                if !yeni_icerik {
                    doc.content = String::from_utf8_lossy(&bytes).into_owned();
                }
            }
            "metadata.json" => {
                if let Ok(v) = serde_json::from_slice(&bytes) {
                    doc.metadata = v;
                }
            }
            "history.json" => {
                if let Ok(v) = serde_json::from_slice::<Option<Vec<Revision>>>(&bytes) {
                    doc.history = v.unwrap_or_default();
                }
            }
            _ => {
                if let Ok(v) = serde_json::from_slice::<Option<Vec<CommentThread>>>(&bytes) {
                    doc.comments = v.unwrap_or_default();
                }
            }
        }
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Document {
        Document {
            metadata: Metadata {
                title: "Çalıkuşu".into(),
                author: "Reşat Nuri Güntekin".into(),
                created_at: "2024-03-01T10:15:30.123456789+03:00".into(),
                updated_at: "2024-03-02T08:00:00Z".into(),
                plot_summary: "Feride'nin öyküsü.".into(),
                base_font_size: 14,
                font_family: "Inter".into(),
            },
            history: vec![Revision {
                id: "rev-1".into(),
                timestamp: "2024-03-02T08:00:00Z".into(),
                author: "yazar".into(),
                change_log: "İlk taslak".into(),
            }],
            comments: vec![CommentThread {
                id: "c1".into(),
                quote: "ığdır".into(),
                resolved: true,
                replies: vec![CommentReply {
                    id: "r1".into(),
                    author: "editör".into(),
                    text: "Şunu düzeltelim".into(),
                    timestamp: "2024-03-02T09:00:00+03:00".into(),
                }],
            }],
            content: "<p>Güneşli bir öğleden sonraydı.</p>".into(),
        }
    }

    #[test]
    fn write_read_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("roman.kitap");
        let doc = sample();
        write(&doc, &path).unwrap();
        assert_eq!(read(&path).unwrap(), doc);
        assert!(!temp_path_for(&path).exists(), "geçici dosya kalmamalı");

        // Üzerine yazma da çalışmalı.
        let mut doc2 = doc.clone();
        doc2.content = "<p>İkinci sürüm</p>".into();
        write(&doc2, &path).unwrap();
        assert_eq!(read(&path).unwrap(), doc2);
    }

    #[test]
    fn archive_layout_and_keys_match_go_format() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.kitap");
        write(&sample(), &path).unwrap();

        let mut archive = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
        let mut names: Vec<String> = archive.file_names().map(str::to_owned).collect();
        names.sort();
        assert_eq!(
            names,
            [
                "comments.json",
                "content.html",
                "content.md",
                "history.json",
                "metadata.json"
            ]
        );

        let mut meta = String::new();
        archive
            .by_name("metadata.json")
            .unwrap()
            .read_to_string(&mut meta)
            .unwrap();
        let v: serde_json::Value = serde_json::from_str(&meta).unwrap();
        let mut keys: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "author",
                "base_font_size",
                "created_at",
                "font_family",
                "plot_summary",
                "title",
                "updated_at"
            ]
        );
        assert_eq!(v["created_at"], "2024-03-01T10:15:30.123456789+03:00");
        assert_eq!(v["base_font_size"], 14);
    }

    #[test]
    fn document_json_keys_match_contract() {
        let v = serde_json::to_value(sample()).unwrap();
        let keys = |v: &serde_json::Value| {
            let mut k: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
            k.sort();
            k
        };
        assert_eq!(keys(&v), ["comments", "content", "history", "metadata"]);
        assert_eq!(
            keys(&v["history"][0]),
            ["author", "change_log", "id", "timestamp"]
        );
        assert_eq!(
            keys(&v["comments"][0]),
            ["id", "quote", "replies", "resolved"]
        );
        assert_eq!(
            keys(&v["comments"][0]["replies"][0]),
            ["author", "id", "text", "timestamp"]
        );

        // omitempty alanları
        let empty = serde_json::to_value(Metadata::default()).unwrap();
        assert_eq!(
            keys(&empty),
            [
                "author",
                "created_at",
                "plot_summary",
                "title",
                "updated_at"
            ]
        );
    }

    #[test]
    fn reads_go_written_package() {
        // Go sürümünün yazdığı biçim: nanosaniyeli yerel zaman, null diziler.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("eski.kitap");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        zip.start_file("content.md", opts).unwrap();
        zip.write_all("<p>Eski içerik</p>".as_bytes()).unwrap();
        zip.start_file("metadata.json", opts).unwrap();
        zip.write_all(
            br#"{
  "title": "Eski",
  "author": "",
  "created_at": "2025-01-05T21:04:11.5062711+03:00",
  "updated_at": "0001-01-01T00:00:00Z",
  "plot_summary": ""
}"#,
        )
        .unwrap();
        zip.start_file("history.json", opts).unwrap();
        zip.write_all(b"null").unwrap();
        zip.start_file("comments.json", opts).unwrap();
        zip.write_all(br#"[{"id":"c","quote":"q","resolved":false,"replies":null}]"#)
            .unwrap();
        zip.start_file("ek/bilinmeyen.bin", opts).unwrap();
        zip.write_all(b"yok say").unwrap();
        zip.finish().unwrap();

        let doc = read(&path).unwrap();
        assert_eq!(doc.content, "<p>Eski içerik</p>");
        assert_eq!(doc.metadata.title, "Eski");
        assert_eq!(doc.metadata.created_at, "2025-01-05T21:04:11.5062711+03:00");
        assert_eq!(doc.metadata.updated_at, "0001-01-01T00:00:00Z");
        assert_eq!(doc.metadata.base_font_size, 0);
        assert!(doc.history.is_empty());
        assert_eq!(doc.comments.len(), 1);
        assert!(doc.comments[0].replies.is_empty());
    }

    #[test]
    fn frontend_payload_is_parsed_leniently() {
        let doc: Document = serde_json::from_str(
            r#"{
                "metadata": {"title": "Yeni", "author": "A", "created_at": "", "updated_at": "geçersiz",
                             "plot_summary": "", "base_font_size": 12.0},
                "history": [],
                "comments": [],
                "content": "<p>x</p>"
            }"#,
        )
        .unwrap();
        assert_eq!(doc.metadata.base_font_size, 12);
        assert!(chrono::DateTime::parse_from_rfc3339(&doc.metadata.created_at).is_ok());
        assert!(chrono::DateTime::parse_from_rfc3339(&doc.metadata.updated_at).is_ok());
        assert!(doc.metadata.font_family.is_empty());

        let minimal: Document = serde_json::from_str(r#"{"content":"y"}"#).unwrap();
        assert_eq!(minimal.content, "y");
        assert!(chrono::DateTime::parse_from_rfc3339(&minimal.metadata.created_at).is_ok());
    }

    #[test]
    fn errors_are_turkish() {
        let dir = tempfile::tempdir().unwrap();
        let err = read(&dir.path().join("yok.kitap")).unwrap_err();
        assert!(err.starts_with(".kitap dosyası açılamadı: "), "{err}");

        let not_zip = dir.path().join("bozuk.kitap");
        std::fs::write(&not_zip, "zip değil").unwrap();
        let err = read(&not_zip).unwrap_err();
        assert!(err.starts_with(".kitap dosyası açılamadı: "), "{err}");

        let err = write(&sample(), &dir.path().join("olmayan").join("a.kitap")).unwrap_err();
        assert!(err.starts_with("dosya oluşturulamadı: "), "{err}");
    }
}
