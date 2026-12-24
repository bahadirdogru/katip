//! llama-server'ın OpenAI uyumlu HTTP API'si için istemci.

use std::sync::{Mutex, RwLock};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use super::error_chain;
use crate::config::DEFAULT_SYSTEM_PROMPT;

pub const MODE_FIX: &str = "fix";
const CANCELLED: &str = "işlem iptal edildi";
const EMPTY_RESPONSE: &str = "llama-server boş yanıt döndü";
/// Akış ilerleme bildirimleri arasındaki en kısa süre (~10/sn).
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

/// Moda özgü ek kural (bilinmeyen mod ve `fix` için boş).
fn mode_prompt(mode: &str) -> &'static str {
    match mode {
        "shorten" => "\nEK KURAL: Gereksiz kelimeleri çıkar, metni kısalt ama anlamı koru.",
        "flow" => "\nEK KURAL: Cümle akışını ve bağlaçları iyileştir, okunabilirliği artır.",
        "formal" => "\nEK KURAL: Günlük dili kurumsal/resmi Türkçeye dönüştür.",
        _ => "",
    }
}

pub fn build_system_prompt(base: &str, plot_summary: &str, mode: &str) -> String {
    let mut prompt = String::from(base);
    prompt.push_str(mode_prompt(mode));
    if !plot_summary.is_empty() {
        prompt.push_str(
            "\n\nBAĞLAM (TUTARLILIK REHBERİ — düzeltme yaparken bu bilgiyi referans al):\n",
        );
        prompt.push_str(plot_summary);
    }
    prompt
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct StreamProgress {
    pub text: String,
    pub streaming: bool,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: [ChatMessage<'a>; 2],
    temperature: f64,
    top_p: f64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    stream: bool,
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

impl<'a> ChatRequest<'a> {
    fn new(system: &'a str, user: &'a str, temperature: f64, stream: bool) -> Self {
        Self {
            model: "local",
            messages: [
                ChatMessage {
                    role: "system",
                    content: system,
                },
                ChatMessage {
                    role: "user",
                    content: user,
                },
            ],
            temperature,
            top_p: 0.9,
            stream,
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ChatChoice {
    message: ChatContent,
    delta: ChatContent,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ChatContent {
    content: Option<String>,
}

/// Gelen bayt parçalarını satırlara böler (SSE). Çok baytlı karakterler parça
/// sınırında bölünse bile satır tamamlanmadan çözülmediği için bozulmaz.
#[derive(Default)]
struct LineBuffer {
    pending: Vec<u8>,
}

impl LineBuffer {
    fn push(&mut self, bytes: &[u8]) -> Vec<String> {
        self.pending.extend_from_slice(bytes);
        let mut lines = Vec::new();
        while let Some(pos) = self.pending.iter().position(|&b| b == b'\n') {
            let mut line: Vec<u8> = self.pending.drain(..=pos).collect();
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            lines.push(String::from_utf8_lossy(&line).into_owned());
        }
        lines
    }

    /// Akış bittiğinde satır sonu olmadan kalan son satır.
    fn finish(&mut self) -> Option<String> {
        if self.pending.is_empty() {
            return None;
        }
        let line = std::mem::take(&mut self.pending);
        Some(
            String::from_utf8_lossy(&line)
                .trim_end_matches('\r')
                .to_owned(),
        )
    }
}

enum SseEvent {
    Delta(String),
    Done,
    Ignore,
}

fn parse_sse_line(line: &str) -> SseEvent {
    let Some(data) = line.strip_prefix("data: ") else {
        return SseEvent::Ignore;
    };
    if data == "[DONE]" {
        return SseEvent::Done;
    }
    match serde_json::from_str::<ChatResponse>(data) {
        Ok(chunk) => match chunk.choices.into_iter().next() {
            Some(choice) => SseEvent::Delta(choice.delta.content.unwrap_or_default()),
            None => SseEvent::Ignore,
        },
        Err(_) => SseEvent::Ignore,
    }
}

/// Go ile aynı basit küçük harf eşlemesi (`İ` → `i`), karakter başına.
fn simple_lower(c: char) -> char {
    if c == 'İ' {
        'i'
    } else {
        c.to_lowercase().next().unwrap_or(c)
    }
}

/// `s`, büyük/küçük harf duyarsız olarak `prefix` ile başlıyorsa kalan kısmı döndürür.
fn strip_prefix_ignore_case<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let mut rest = s.char_indices();
    for expected in prefix.chars() {
        let (_, actual) = rest.next()?;
        if simple_lower(actual) != simple_lower(expected) {
            return None;
        }
    }
    let end = rest.next().map(|(i, _)| i).unwrap_or(s.len());
    Some(&s[end..])
}

/// Modelin çıktısından etiketleri, bilinen önekleri ve sarmalayan tırnakları temizler.
pub fn clean_llm_output(raw: &str) -> String {
    const OPEN: &str = "<DÜZELT>";
    const CLOSE: &str = "</DÜZELT>";

    let mut s = raw.trim();

    if let Some(idx) = s.find(OPEN) {
        s = &s[idx + OPEN.len()..];
    }
    if let Some(idx) = s.find(CLOSE) {
        s = &s[..idx];
    }

    s = s.trim();

    for prefix in [
        "Düzeltilmiş metin:",
        "Düzeltilmiş:",
        "İşte düzeltilmiş metin:",
        "İşte:",
    ] {
        if let Some(rest) = strip_prefix_ignore_case(s, prefix) {
            s = rest.trim();
        }
    }

    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        s = &s[1..s.len() - 1];
    }

    s.trim().to_owned()
}

pub struct Client {
    http: reqwest::Client,
    health_http: reqwest::Client,
    endpoint: RwLock<String>,
    system_prompt: RwLock<String>,
    cancel: Mutex<CancellationToken>,
    stream: Mutex<StreamProgress>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Client {
    pub fn new(endpoint: impl Into<String>) -> Self {
        let build = |timeout: Duration| {
            reqwest::Client::builder()
                .timeout(timeout)
                // Yerel sunucuya sistem vekil sunucusu üzerinden gidilmemeli.
                .no_proxy()
                .build()
                .unwrap_or_default()
        };
        Self {
            // İşlemcide saniyede 2–4 token üreten modeller uzun bir paragrafı iki dakikada
            // bitiremez; istek her an iptal edilebildiği için sınır geniş tutulur.
            http: build(Duration::from_secs(600)),
            health_http: build(Duration::from_secs(2)),
            endpoint: RwLock::new(endpoint.into()),
            system_prompt: RwLock::new(DEFAULT_SYSTEM_PROMPT.to_owned()),
            cancel: Mutex::new(CancellationToken::new()),
            stream: Mutex::new(StreamProgress::default()),
        }
    }

    pub fn endpoint(&self) -> String {
        self.endpoint
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn set_endpoint(&self, endpoint: impl Into<String>) {
        *self.endpoint.write().unwrap_or_else(|e| e.into_inner()) = endpoint.into();
    }

    pub fn system_prompt(&self) -> String {
        self.system_prompt
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn set_system_prompt(&self, prompt: impl Into<String>) {
        *self
            .system_prompt
            .write()
            .unwrap_or_else(|e| e.into_inner()) = prompt.into();
    }

    /// Devam eden tüm iyileştirme isteklerini iptal eder (HTTP isteği de kesilir).
    pub fn cancel(&self) {
        lock(&self.cancel).cancel();
    }

    /// Yeni istek için iptal belirteci. Önceki iptal edilmişse yenisi oluşturulur;
    /// eşzamanlı istekler aynı belirteci paylaşır, böylece `cancel` hepsini durdurur.
    fn cancel_token(&self) -> CancellationToken {
        let mut current = lock(&self.cancel);
        if current.is_cancelled() {
            *current = CancellationToken::new();
        }
        current.clone()
    }

    pub fn stream_progress(&self) -> StreamProgress {
        lock(&self.stream).clone()
    }

    fn chat_url(&self) -> String {
        format!("{}/v1/chat/completions", self.endpoint())
    }

    /// Metni iyileştirir. Yanıt akış (SSE) olarak okunur; biriken metin
    /// `on_progress` ile (en fazla ~10/sn) ve bitince `streaming=false` ile bildirilir.
    pub async fn improve_with_options(
        &self,
        text: &str,
        plot_summary: &str,
        mode: &str,
        on_progress: &(dyn Fn(StreamProgress) + Send + Sync),
    ) -> Result<String, String> {
        let token = self.cancel_token();
        *lock(&self.stream) = StreamProgress {
            text: String::new(),
            streaming: true,
        };

        let result = self
            .improve_stream(text, plot_summary, mode, &token, on_progress)
            .await;

        let last = {
            let mut stream = lock(&self.stream);
            stream.streaming = false;
            if let Ok(final_text) = &result {
                stream.text = final_text.clone();
            }
            stream.clone()
        };
        on_progress(last);
        result
    }

    async fn improve_stream(
        &self,
        text: &str,
        plot_summary: &str,
        mode: &str,
        token: &CancellationToken,
        on_progress: &(dyn Fn(StreamProgress) + Send + Sync),
    ) -> Result<String, String> {
        let user_message = format!("<DÜZELT>\n{text}\n</DÜZELT>");
        let system = build_system_prompt(&self.system_prompt(), plot_summary, mode);
        let body = ChatRequest::new(&system, &user_message, 0.15, true);

        let send = self.http.post(self.chat_url()).json(&body).send();
        let resp = tokio::select! {
            biased;
            _ = token.cancelled() => return Err(CANCELLED.into()),
            resp = send => resp
                .map_err(|e| format!("llama-server'a bağlanılamadı: {}", error_chain(&e)))?,
        };

        if resp.status() != reqwest::StatusCode::OK {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(format!("llama-server hatası (HTTP {status}): {body}"));
        }

        let mut full = String::new();
        let mut lines = LineBuffer::default();
        let mut bytes = resp.bytes_stream();
        let mut last_emit: Option<Instant> = None;

        loop {
            let chunk = tokio::select! {
                biased;
                _ = token.cancelled() => return Err(CANCELLED.into()),
                chunk = bytes.next() => chunk,
            };
            let (batch, eof) = match chunk {
                Some(Ok(data)) => (lines.push(&data), false),
                Some(Err(e)) => return Err(format!("yanıt okunamadı: {}", error_chain(&e))),
                None => (lines.finish().into_iter().collect(), true),
            };
            let before = full.len();
            let done = consume_sse_lines(&batch, &mut full);
            if full.len() != before {
                let progress = {
                    let mut stream = lock(&self.stream);
                    stream.text.clone_from(&full);
                    stream.clone()
                };
                if last_emit.is_none_or(|at| at.elapsed() >= PROGRESS_INTERVAL) {
                    last_emit = Some(Instant::now());
                    on_progress(progress);
                }
            }
            if done || eof {
                break;
            }
        }

        let result = clean_llm_output(&full);
        if result.is_empty() && !text.trim().is_empty() {
            return Err(EMPTY_RESPONSE.into());
        }
        Ok(result)
    }

    async fn chat_once(
        &self,
        system: &str,
        user: &str,
        temperature: f64,
    ) -> Result<String, String> {
        let body = ChatRequest::new(system, user, temperature, false);
        let resp = self
            .http
            .post(self.chat_url())
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("llama-server'a bağlanılamadı: {}", error_chain(&e)))?;

        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| format!("yanıt okunamadı: {}", error_chain(&e)))?;
        if status != reqwest::StatusCode::OK {
            return Err(format!(
                "llama-server hatası (HTTP {}): {}",
                status.as_u16(),
                text
            ));
        }

        let parsed: ChatResponse =
            serde_json::from_str(&text).map_err(|e| format!("yanıt ayrıştırılamadı: {e}"))?;
        let choice = parsed
            .choices
            .into_iter()
            .next()
            .ok_or_else(|| EMPTY_RESPONSE.to_string())?;
        Ok(choice.message.content.unwrap_or_default().trim().to_owned())
    }

    pub async fn generate_summary(&self, text: &str) -> Result<String, String> {
        let system = "Sen bir analiz ve metin özetleme motorusun. Yalnızca istenen özeti oluşturmalısın. Sohbet BAŞLATMA.";
        let user = format!(
            "Lütfen aşağıdaki metni dikkatlice oku ve yazarın daha sonra referans alması için 1-2 paragraflık bir olay örgüsü (plot summary) çıkart. Karakterleri ve mekanı tanıt.\nSADECE ÖZETİ YAZ.\n\nMETİN:\n{text}"
        );
        self.chat_once(system, &user, 0.3).await
    }

    pub async fn check_consistency(
        &self,
        text: &str,
        plot_summary: &str,
    ) -> Result<String, String> {
        if plot_summary.is_empty() {
            return Err("tutarlılık denetimi için hikaye özeti gerekli".into());
        }
        let system = "Sen bir hikaye tutarlılık denetçisisin. Metin ile bağlam arasındaki çelişkileri bul. Sohbet YAPMA.";
        let user = format!(
            "BAĞLAM:\n{plot_summary}\n\nMETİN:\n{text}\n\nÇelişki varsa kısa açıkla. Yoksa 'Tutarlı' yaz."
        );
        self.chat_once(system, &user, 0.2).await
    }

    pub async fn is_healthy(&self) -> bool {
        health_ok(&self.health_http, &self.endpoint()).await
    }
}

/// `GET {endpoint}/health` 200 dönüyor mu?
pub async fn health_ok(http: &reqwest::Client, endpoint: &str) -> bool {
    match http.get(format!("{endpoint}/health")).send().await {
        Ok(resp) => resp.status() == reqwest::StatusCode::OK,
        Err(_) => false,
    }
}

/// Satırları işler, metni biriktirir; `[DONE]` görülürse `true` döner.
fn consume_sse_lines(batch: &[String], full: &mut String) -> bool {
    for line in batch {
        match parse_sse_line(line) {
            SseEvent::Delta(delta) => full.push_str(&delta),
            SseEvent::Done => return true,
            SseEvent::Ignore => {}
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::test_http::{self, Reply};
    use std::sync::{Arc, Mutex as StdMutex};

    // --- clean_llm_output ---

    #[test]
    fn clean_trims_and_passes_plain_text() {
        assert_eq!(clean_llm_output("  Merhaba dünya.\n"), "Merhaba dünya.");
        assert_eq!(clean_llm_output(""), "");
        assert_eq!(clean_llm_output("   \n\t"), "");
    }

    #[test]
    fn clean_strips_tags() {
        assert_eq!(
            clean_llm_output("<DÜZELT>\nDüzgün cümle.\n</DÜZELT>"),
            "Düzgün cümle."
        );
        assert_eq!(
            clean_llm_output("Tabii! <DÜZELT>Metin</DÜZELT> umarım yardımcı olur"),
            "Metin"
        );
        assert_eq!(clean_llm_output("Metin burada</DÜZELT>"), "Metin burada");
        assert_eq!(clean_llm_output("<DÜZELT>Yarım"), "Yarım");
    }

    #[test]
    fn clean_strips_known_prefixes_case_insensitively() {
        assert_eq!(clean_llm_output("Düzeltilmiş metin: Güzel."), "Güzel.");
        assert_eq!(clean_llm_output("DÜZELTİLMİŞ METİN:   Güzel."), "Güzel.");
        assert_eq!(clean_llm_output("düzeltilmiş: Güzel."), "Güzel.");
        assert_eq!(
            clean_llm_output("İşte düzeltilmiş metin:\nGüzel."),
            "Güzel."
        );
        assert_eq!(clean_llm_output("işte: Güzel."), "Güzel.");
        // Önekler sırayla uygulanır.
        assert_eq!(
            clean_llm_output("Düzeltilmiş metin: İşte: Güzel."),
            "Güzel."
        );
        // Önek değilse dokunulmaz.
        assert_eq!(
            clean_llm_output("Düzeltilmiş bir metin okudum."),
            "Düzeltilmiş bir metin okudum."
        );
    }

    #[test]
    fn clean_strips_wrapping_quotes_only() {
        assert_eq!(clean_llm_output("\"Alıntı içinde.\""), "Alıntı içinde.");
        assert_eq!(clean_llm_output("\" boşluklu \""), "boşluklu");
        assert_eq!(clean_llm_output("\"Merhaba\" dedi."), "\"Merhaba\" dedi.");
        assert_eq!(
            clean_llm_output("Dedi ki \"merhaba\""),
            "Dedi ki \"merhaba\""
        );
        // Go sürümü tek tırnak karakterinde panikliyordu; burada güvenli.
        assert_eq!(clean_llm_output("\""), "\"");
        assert_eq!(clean_llm_output("\"\""), "");
    }

    #[test]
    fn clean_combined() {
        assert_eq!(
            clean_llm_output("<DÜZELT>\nDüzeltilmiş metin: \"Şöyle böyle.\"\n</DÜZELT>\nAçıklama"),
            "Şöyle böyle."
        );
    }

    // --- istemler ---

    #[test]
    fn system_prompt_modes_and_context() {
        let base = "TEMEL";
        assert_eq!(build_system_prompt(base, "", "fix"), "TEMEL");
        assert_eq!(build_system_prompt(base, "", ""), "TEMEL");
        assert_eq!(build_system_prompt(base, "", "bilinmeyen"), "TEMEL");
        assert_eq!(
            build_system_prompt(base, "", "shorten"),
            "TEMEL\nEK KURAL: Gereksiz kelimeleri çıkar, metni kısalt ama anlamı koru."
        );
        assert_eq!(
            build_system_prompt(base, "", "flow"),
            "TEMEL\nEK KURAL: Cümle akışını ve bağlaçları iyileştir, okunabilirliği artır."
        );
        assert_eq!(
            build_system_prompt(base, "Ali İzmir'de yaşar.", "formal"),
            "TEMEL\nEK KURAL: Günlük dili kurumsal/resmi Türkçeye dönüştür.\n\nBAĞLAM (TUTARLILIK REHBERİ — düzeltme yaparken bu bilgiyi referans al):\nAli İzmir'de yaşar."
        );
    }

    #[test]
    fn chat_request_json_matches_go() {
        let v = serde_json::to_value(ChatRequest::new("s", "u", 0.15, true)).unwrap();
        assert_eq!(
            v,
            serde_json::json!({
                "model": "local",
                "messages": [{"role": "system", "content": "s"}, {"role": "user", "content": "u"}],
                "temperature": 0.15,
                "top_p": 0.9,
                "stream": true
            })
        );
        let v = serde_json::to_value(ChatRequest::new("s", "u", 0.3, false)).unwrap();
        assert!(v.get("stream").is_none());
        assert!(v.get("max_tokens").is_none());
    }

    // --- SSE ---

    #[test]
    fn line_buffer_handles_split_utf8_and_crlf() {
        let mut buf = LineBuffer::default();
        let text = "data: çğış\r\ndata: öü\n\nson";
        let bytes = text.as_bytes();
        let mut lines = Vec::new();
        // Her seferinde tek bayt: çok baytlı karakterler mutlaka bölünür.
        for b in bytes {
            lines.extend(buf.push(std::slice::from_ref(b)));
        }
        assert_eq!(lines, ["data: çğış", "data: öü", ""]);
        assert_eq!(buf.finish().as_deref(), Some("son"));
        assert_eq!(buf.finish(), None);
    }

    #[test]
    fn sse_line_parsing() {
        let mut full = String::new();
        let lines: Vec<String> = [
            ": yorum",
            "event: message",
            r#"data: {"choices":[{"delta":{"role":"assistant","content":null}}]}"#,
            r#"data: {"choices":[{"delta":{"content":"Mer"}}]}"#,
            "data: bozuk json",
            r#"data: {"choices":[]}"#,
            r#"data: {"choices":[{"delta":{"content":"haba"},"finish_reason":null}]}"#,
            "data: [DONE]",
            r#"data: {"choices":[{"delta":{"content":" YOK"}}]}"#,
        ]
        .into_iter()
        .map(String::from)
        .collect();
        assert!(consume_sse_lines(&lines, &mut full));
        assert_eq!(full, "Merhaba");
    }

    fn sse(content: &str) -> String {
        format!(
            "data: {}\n\n",
            serde_json::json!({"choices": [{"delta": {"content": content}}]})
        )
    }

    type Seen = Arc<StdMutex<Vec<StreamProgress>>>;

    fn recorder() -> (Seen, impl Fn(StreamProgress) + Send + Sync) {
        let seen: Seen = Arc::default();
        let sink = seen.clone();
        (seen, move |p| sink.lock().unwrap().push(p))
    }

    #[tokio::test]
    async fn improve_streams_and_cleans_output() {
        let requests = Arc::new(StdMutex::new(Vec::<String>::new()));
        let log = requests.clone();
        let base = test_http::serve(move |req| {
            log.lock().unwrap().push(req.to_owned());
            Reply::stream(
                vec![
                    sse("<DÜZELT>\nBen yarın "),
                    sse("okula gideceğim."),
                    sse("\n</DÜZELT>"),
                    "data: [DONE]\n\n".into(),
                ],
                Duration::from_millis(5),
            )
        })
        .await;

        let client = Client::new(base);
        client.set_system_prompt("SİSTEM");
        let (seen, on_progress) = recorder();
        let out = client
            .improve_with_options("Ben yarın okula gidicem.", "Özet", "shorten", &on_progress)
            .await
            .unwrap();
        assert_eq!(out, "Ben yarın okula gideceğim.");

        let seen = seen.lock().unwrap();
        let last = seen.last().unwrap();
        assert_eq!(
            *last,
            StreamProgress {
                text: "Ben yarın okula gideceğim.".into(),
                streaming: false
            }
        );
        assert!(seen[..seen.len() - 1].iter().all(|p| p.streaming));
        assert_eq!(client.stream_progress(), *last);

        let reqs = requests.lock().unwrap();
        assert!(reqs[0].starts_with("POST /v1/chat/completions "));
        let body: serde_json::Value = serde_json::from_str(test_http::body(&reqs[0])).unwrap();
        assert_eq!(body["model"], "local");
        assert_eq!(body["stream"], true);
        assert_eq!(body["temperature"], 0.15);
        assert_eq!(body["top_p"], 0.9);
        assert_eq!(
            body["messages"][0]["content"],
            "SİSTEM\nEK KURAL: Gereksiz kelimeleri çıkar, metni kısalt ama anlamı koru.\n\nBAĞLAM (TUTARLILIK REHBERİ — düzeltme yaparken bu bilgiyi referans al):\nÖzet"
        );
        assert_eq!(
            body["messages"][1]["content"],
            "<DÜZELT>\nBen yarın okula gidicem.\n</DÜZELT>"
        );
    }

    #[tokio::test]
    async fn improve_can_be_cancelled_mid_stream() {
        let base = test_http::serve(|_| {
            let mut chunks = vec![sse("Bir ")];
            chunks.extend((0..200).map(|_| sse("kelime ")));
            Reply::stream(chunks, Duration::from_millis(50))
        })
        .await;

        let client = Arc::new(Client::new(base));
        let (seen, on_progress) = recorder();
        let worker = {
            let client = client.clone();
            tokio::spawn(async move {
                client
                    .improve_with_options("metin", "", "fix", &on_progress)
                    .await
            })
        };

        // İlk parça gelene kadar bekle, sonra iptal et.
        let started = Instant::now();
        while client.stream_progress().text.is_empty() {
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "akış başlamadı"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(client.stream_progress().streaming);
        client.cancel();

        let result = tokio::time::timeout(Duration::from_secs(3), worker)
            .await
            .expect("iptal isteği beklemeden sonlandırmalı")
            .unwrap();
        assert_eq!(result.unwrap_err(), "işlem iptal edildi");
        assert!(!client.stream_progress().streaming);
        assert!(!seen.lock().unwrap().last().unwrap().streaming);

        // İptalden sonra yeni istek normal çalışır.
        let base2 = test_http::serve(|_| {
            Reply::stream(
                vec![sse("Tamam."), "data: [DONE]\n\n".into()],
                Duration::ZERO,
            )
        })
        .await;
        client.set_endpoint(base2);
        let out = client
            .improve_with_options("metin", "", "", &|_| {})
            .await
            .unwrap();
        assert_eq!(out, "Tamam.");
    }

    #[tokio::test]
    async fn improve_reports_http_errors_and_empty_output() {
        let base = test_http::serve(|_| {
            Reply::full(
                "503 Service Unavailable",
                "",
                "{\"error\":\"Loading model\"}".as_bytes(),
            )
        })
        .await;
        let client = Client::new(base);
        let err = client
            .improve_with_options("metin", "", "fix", &|_| {})
            .await
            .unwrap_err();
        assert_eq!(
            err,
            "llama-server hatası (HTTP 503): {\"error\":\"Loading model\"}"
        );
        assert!(!client.stream_progress().streaming);

        let base = test_http::serve(|_| {
            Reply::stream(vec!["data: {\"error\":\"x\"}\n\n".into()], Duration::ZERO)
        })
        .await;
        client.set_endpoint(base);
        let err = client
            .improve_with_options("metin", "", "fix", &|_| {})
            .await
            .unwrap_err();
        assert_eq!(err, "llama-server boş yanıt döndü");
    }

    #[tokio::test]
    async fn connection_failure_is_reported_in_turkish() {
        // Hemen kapatılan bir dinleyicinin portu: bağlantı reddedilir.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);

        let client = Client::new(format!("http://{addr}"));
        let err = client
            .improve_with_options("metin", "", "fix", &|_| {})
            .await
            .unwrap_err();
        assert!(err.starts_with("llama-server'a bağlanılamadı: "), "{err}");
        let err = client.generate_summary("metin").await.unwrap_err();
        assert!(err.starts_with("llama-server'a bağlanılamadı: "), "{err}");
        assert!(!client.is_healthy().await);
    }

    #[tokio::test]
    async fn summary_consistency_and_health() {
        let requests = Arc::new(StdMutex::new(Vec::<String>::new()));
        let log = requests.clone();
        let base = test_http::serve(move |req| {
            log.lock().unwrap().push(req.to_owned());
            if req.starts_with("GET /health ") {
                return Reply::full("200 OK", "", b"{\"status\":\"ok\"}");
            }
            let body = serde_json::json!({
                "choices": [{"message": {"role": "assistant", "content": "  Tutarlı \n"}}]
            });
            Reply::full(
                "200 OK",
                "Content-Type: application/json\r\n",
                body.to_string().as_bytes(),
            )
        })
        .await;
        let client = Client::new(base.clone());
        assert_eq!(client.endpoint(), base);
        assert!(client.is_healthy().await);

        assert_eq!(
            client.generate_summary("Uzun metin").await.unwrap(),
            "Tutarlı"
        );
        assert_eq!(
            client.check_consistency("Metin", "Özet").await.unwrap(),
            "Tutarlı"
        );
        assert_eq!(
            client.check_consistency("Metin", "").await.unwrap_err(),
            "tutarlılık denetimi için hikaye özeti gerekli"
        );

        let reqs = requests.lock().unwrap();
        let summary: serde_json::Value = serde_json::from_str(test_http::body(&reqs[1])).unwrap();
        assert_eq!(summary["temperature"], 0.3);
        assert_eq!(summary["top_p"], 0.9);
        assert!(summary.get("stream").is_none());
        assert_eq!(
            summary["messages"][0]["content"],
            "Sen bir analiz ve metin özetleme motorusun. Yalnızca istenen özeti oluşturmalısın. Sohbet BAŞLATMA."
        );
        assert_eq!(
            summary["messages"][1]["content"],
            "Lütfen aşağıdaki metni dikkatlice oku ve yazarın daha sonra referans alması için 1-2 paragraflık bir olay örgüsü (plot summary) çıkart. Karakterleri ve mekanı tanıt.\nSADECE ÖZETİ YAZ.\n\nMETİN:\nUzun metin"
        );
        let consistency: serde_json::Value =
            serde_json::from_str(test_http::body(&reqs[2])).unwrap();
        assert_eq!(consistency["temperature"], 0.2);
        assert_eq!(
            consistency["messages"][0]["content"],
            "Sen bir hikaye tutarlılık denetçisisin. Metin ile bağlam arasındaki çelişkileri bul. Sohbet YAPMA."
        );
        assert_eq!(
            consistency["messages"][1]["content"],
            "BAĞLAM:\nÖzet\n\nMETİN:\nMetin\n\nÇelişki varsa kısa açıkla. Yoksa 'Tutarlı' yaz."
        );
    }

    #[tokio::test]
    async fn chat_errors() {
        let base = test_http::serve(|req| {
            if req.contains("bozuk") {
                Reply::full("200 OK", "", b"json degil")
            } else if req.contains("bos") {
                Reply::full("200 OK", "", b"{\"choices\":[]}")
            } else {
                Reply::full("500 Internal Server Error", "", b"hata")
            }
        })
        .await;
        let client = Client::new(base);
        let err = client.generate_summary("bozuk").await.unwrap_err();
        assert!(err.starts_with("yanıt ayrıştırılamadı: "), "{err}");
        assert_eq!(
            client.generate_summary("bos").await.unwrap_err(),
            "llama-server boş yanıt döndü"
        );
        assert_eq!(
            client.generate_summary("x").await.unwrap_err(),
            "llama-server hatası (HTTP 500): hata"
        );
    }
}
