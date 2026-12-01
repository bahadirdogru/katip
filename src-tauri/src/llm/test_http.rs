//! Testler için çok küçük bir HTTP/1.1 sunucusu: her bağlantıda tek istek okur,
//! verilen işleyicinin döndürdüğü ham yanıtı yazar ve bağlantıyı kapatır.

use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// İşleyicinin yanıtı: önce `head` (durum satırı + başlıklar + boş satır dahil ham
/// bayt), ardından her biri arasında `delay` beklenerek gönderilen gövde parçaları.
pub struct Reply {
    pub head: Vec<u8>,
    pub chunks: Vec<Vec<u8>>,
    pub delay: Duration,
}

impl Reply {
    pub fn full(status: &str, extra_headers: &str, body: &[u8]) -> Self {
        let head = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n{extra_headers}\r\n",
            body.len()
        );
        Self {
            head: head.into_bytes(),
            chunks: vec![body.to_vec()],
            delay: Duration::ZERO,
        }
    }

    /// Uzunluğu belirtilmemiş, bağlantı kapanınca biten akış yanıtı (SSE gibi).
    pub fn stream(chunks: Vec<String>, delay: Duration) -> Self {
        Self {
            head:
                b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n"
                    .to_vec(),
            chunks: chunks.into_iter().map(String::into_bytes).collect(),
            delay,
        }
    }
}

/// Sunucuyu başlatır ve `http://127.0.0.1:PORT` adresini döndürür.
pub async fn serve<F>(handler: F) -> String
where
    F: Fn(&str) -> Reply + Send + Sync + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handler = Arc::new(handler);
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            let handler = handler.clone();
            tokio::spawn(async move {
                let mut request = Vec::new();
                let mut buf = [0u8; 4096];
                loop {
                    let Ok(n) = socket.read(&mut buf).await else {
                        return;
                    };
                    if n == 0 {
                        break;
                    }
                    request.extend_from_slice(&buf[..n]);
                    if request_complete(&request) {
                        break;
                    }
                }
                let reply = handler(&String::from_utf8_lossy(&request));
                if socket.write_all(&reply.head).await.is_err() {
                    return;
                }
                for chunk in reply.chunks {
                    if socket.write_all(&chunk).await.is_err() || socket.flush().await.is_err() {
                        return;
                    }
                    if !reply.delay.is_zero() {
                        tokio::time::sleep(reply.delay).await;
                    }
                }
                let _ = socket.shutdown().await;
            });
        }
    });
    format!("http://{addr}")
}

fn request_complete(request: &[u8]) -> bool {
    let text = String::from_utf8_lossy(request);
    let Some(head_end) = text.find("\r\n\r\n") else {
        return false;
    };
    let content_length = text[..head_end]
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().ok())?
        })
        .unwrap_or(0);
    request.len() >= head_end + 4 + content_length
}

/// İstek başlığını (büyük/küçük harf duyarsız) döndürür.
pub fn header<'a>(request: &'a str, name: &str) -> Option<&'a str> {
    request.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

/// İsteğin gövdesi.
pub fn body(request: &str) -> &str {
    request.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("")
}
