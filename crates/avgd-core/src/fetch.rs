use crate::error::AppError;
use crate::robots::Robots;
use crate::util::now_ms;
use regex::Regex;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const USER_AGENT: &str = "AvgD/0.1 (lightweight metadata extractor; respects robots.txt)";
const AGENT_TOKEN: &str = "avgd";
const MAX_PAGE_BYTES: usize = 5 * 1024 * 1024;
const CACHE_BUDGET: usize = 100 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct FetchOpts {
    pub delay_ms: u64,
    pub headers: Vec<(String, String)>,
    pub cookie: Option<String>,
}

impl Default for FetchOpts {
    fn default() -> Self {
        Self { delay_ms: 350, headers: Vec::new(), cookie: None }
    }
}

#[derive(Clone, Debug)]
pub struct CachedPage {
    pub key: String,
    pub requested_url: String,
    pub final_url: String,
    pub content_type: String,
    pub text: String,
    pub fetched_at: u64,
}

#[derive(Default)]
struct Inner {
    cache: HashMap<String, CachedPage>,
    cache_bytes: usize,
    robots: HashMap<String, Robots>,
    last_req: HashMap<String, Instant>,
}

pub struct Fetcher {
    client: reqwest::Client,
    inner: Mutex<Inner>,
}

impl Fetcher {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::limited(10))
            .timeout(Duration::from_secs(25))
            .connect_timeout(Duration::from_secs(10))
            .build()
            .expect("failed to build HTTP client");
        Self { client, inner: Mutex::new(Inner::default()) }
    }

    pub fn cache_stats(&self) -> (usize, usize) {
        let g = self.inner.lock().unwrap();
        (g.cache.len(), g.cache_bytes)
    }

    pub fn cache_clear(&self) {
        let mut g = self.inner.lock().unwrap();
        g.cache.clear();
        g.cache_bytes = 0;
    }

    /// Returns cached payload if present (used by "re-extract from cache"/live test).
    pub fn cached(&self, url: &str) -> Option<CachedPage> {
        self.inner.lock().unwrap().cache.get(url).cloned()
    }

    /// Fetches a page as decoded UTF-8 text, honoring robots.txt, per-host delay and cache.
    pub async fn fetch_text(&self, url: &str, opts: &FetchOpts, refresh: bool) -> Result<CachedPage, AppError> {
        if !refresh {
            if let Some(p) = self.cached(url) {
                return Ok(p);
            }
        }
        let parsed = url::Url::parse(url).map_err(|_| AppError::invalid_input("Некоректний URL"))?;
        let host = parsed.host_str().unwrap_or("").to_string();
        let port = parsed.port();
        let host_key = match port {
            Some(p) => format!("{host}:{p}"),
            None => host.clone(),
        };
        let origin = format!("{}://{}", parsed.scheme(), host_key);

        // 1. robots.txt
        let robots = self.robots_for(&origin).await;
        let path_q = match parsed.query() {
            Some(q) => format!("{}?{}", parsed.path(), q),
            None => parsed.path().to_string(),
        };
        let verdict = robots.check(&path_q, AGENT_TOKEN);
        if !verdict.allowed {
            return Err(AppError::robots(url));
        }

        // 2. per-host rate limit
        let effective_delay = opts.delay_ms.max(verdict.crawl_delay_ms);
        if effective_delay > 0 {
            let wait = {
                let g = self.inner.lock().unwrap();
                g.last_req.get(&host_key).map(|t| {
                    let elapsed = t.elapsed().as_millis() as u64;
                    effective_delay.saturating_sub(elapsed)
                })
            };
            if let Some(w) = wait {
                if w > 0 {
                    tokio::time::sleep(Duration::from_millis(w)).await;
                }
            }
        }
        self.inner.lock().unwrap().last_req.insert(host_key, Instant::now());

        // 3. request (one retry for 429/503)
        let mut attempt = 0;
        loop {
            attempt += 1;
            // Custom headers override the defaults (a second `User-Agent` header
            // makes some servers, e.g. cvk.gov.ua, answer with HTTP 500).
            let mut headers = reqwest::header::HeaderMap::new();
            let mut insert = |name: &str, value: &str| {
                if let (Ok(n), Ok(v)) = (
                    reqwest::header::HeaderName::from_bytes(name.as_bytes()),
                    reqwest::header::HeaderValue::from_str(value),
                ) {
                    headers.insert(n, v);
                }
            };
            insert("user-agent", USER_AGENT);
            insert("accept", "text/html,application/xhtml+xml,application/json;q=0.9,application/xml;q=0.8,*/*;q=0.7");
            insert("accept-language", "uk-UA,uk;q=0.9,en;q=0.8");
            for (k, v) in &opts.headers {
                insert(k, v);
            }
            if let Some(cookie) = &opts.cookie {
                insert("cookie", cookie);
            }
            let req = self.client.get(url).headers(headers);
            let resp = match req.send().await {
                Ok(r) => r,
                Err(e) => {
                    if e.is_timeout() {
                        return Err(AppError::timeout(url));
                    }
                    return Err(AppError::network(url, e));
                }
            };
            let status = resp.status();
            if (status.as_u16() == 429 || status.as_u16() == 503) && attempt == 1 {
                let wait = resp
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .unwrap_or(2)
                    .min(10);
                tokio::time::sleep(Duration::from_secs(wait)).await;
                continue;
            }
            if !status.is_success() {
                return Err(AppError::http(status.as_u16(), url));
            }
            let final_url = resp.url().to_string();
            let content_type = resp
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            let bytes = match resp.bytes().await {
                Ok(b) => b,
                Err(e) => {
                    if e.is_timeout() {
                        return Err(AppError::timeout(url));
                    }
                    return Err(AppError::network(url, e));
                }
            };
            let is_html = content_type.to_ascii_lowercase().contains("html") || content_type.is_empty();
            let text = decode_body(&bytes, &content_type, is_html);
            let page = CachedPage {
                key: url.to_string(),
                requested_url: url.to_string(),
                final_url,
                content_type,
                text,
                fetched_at: now_ms(),
            };
            if page.text.len() <= MAX_PAGE_BYTES {
                self.cache_insert(page.clone());
            }
            return Ok(page);
        }
    }

    fn cache_insert(&self, page: CachedPage) {
        let mut g = self.inner.lock().unwrap();
        if let Some(old) = g.cache.remove(&page.key) {
            g.cache_bytes = g.cache_bytes.saturating_sub(old.text.len());
        }
        g.cache_bytes += page.text.len();
        g.cache.insert(page.key.clone(), page);
        while g.cache_bytes > CACHE_BUDGET {
            let oldest = g.cache.values().min_by_key(|p| p.fetched_at).map(|p| p.key.clone());
            match oldest {
                Some(k) => {
                    if let Some(removed) = g.cache.remove(&k) {
                        g.cache_bytes = g.cache_bytes.saturating_sub(removed.text.len());
                    } else {
                        break;
                    }
                }
                None => break,
            }
        }
    }

    async fn robots_for(&self, origin: &str) -> Robots {
        if let Some(r) = self.inner.lock().unwrap().robots.get(origin) {
            return r.clone();
        }
        let url = format!("{origin}/robots.txt");
        let robots = match self.client.get(&url).header("User-Agent", USER_AGENT).send().await {
            Ok(resp) if resp.status().is_success() => {
                let ct = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
                match resp.bytes().await {
                    Ok(b) if b.len() <= 1024 * 1024 => Robots::parse(&decode_body(&b, &ct, false)),
                    _ => Robots::allow_all(),
                }
            }
            // 4xx -> no robots file -> allow all. Network errors: be permissive.
            _ => Robots::allow_all(),
        };
        self.inner.lock().unwrap().robots.insert(origin.to_string(), robots.clone());
        robots
    }

    /// Lightweight GET for diagnostics (CLI probe). Still respects robots.txt and decoding.
    pub async fn probe(&self, url: &str) -> Result<ProbeInfo, AppError> {
        let page = self.fetch_text(url, &FetchOpts::default(), true).await?;
        Ok(ProbeInfo {
            requested_url: page.requested_url.clone(),
            final_url: page.final_url.clone(),
            content_type: page.content_type.clone(),
            bytes: page.text.len(),
            fetched_at: page.fetched_at,
        })
    }
}

impl Default for Fetcher {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ProbeInfo {
    pub requested_url: String,
    pub final_url: String,
    pub content_type: String,
    pub bytes: usize,
    pub fetched_at: u64,
}

fn charset_from_content_type(ct: &str) -> Option<&str> {
    let lower = ct.to_ascii_lowercase();
    let idx = lower.find("charset=")?;
    let rest = ct[idx + 8..].trim();
    let value = rest.split([';', ' ']).next().unwrap_or("").trim_matches(|c| c == '"' || c == '\'');
    if value.is_empty() { None } else { Some(value) }
}

fn sniff_meta_charset(bytes: &[u8]) -> Option<String> {
    let head_len = bytes.len().min(4096);
    let head: String = bytes[..head_len].iter().map(|&b| b as char).collect();
    let lower = head.to_ascii_lowercase();
    // <meta charset="...">
    if let Some(i) = lower.find("charset=") {
        let tail = &head[i + 8..];
        let tail = tail.trim_start_matches([' ', '"', '\'']);
        let value: String = tail.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
        if !value.is_empty() {
            return Some(value);
        }
    }
    None
}

fn decode_body(bytes: &[u8], content_type: &str, sniff_html: bool) -> String {
    let mut label: Option<String> = charset_from_content_type(content_type).map(|s| s.to_string());
    if label.is_none() && sniff_html {
        label = sniff_meta_charset(bytes);
    }
    if let Some(lbl) = label {
        if let Some(enc) = encoding_rs::Encoding::for_label(lbl.trim().as_bytes()) {
            let (text, _, _) = enc.decode(bytes);
            return text.into_owned();
        }
    }
    // UTF-8 by default (encoding_rs replaces invalid sequences, never fails)
    let (text, _, _) = encoding_rs::UTF_8.decode(bytes);
    text.into_owned()
}

/// Extract the first <title> for quick diagnostics.
pub fn quick_title(html: &str) -> Option<String> {
    let re = Regex::new(r"(?is)<title[^>]*>(.*?)</title>").ok()?;
    let caps = re.captures(html)?;
    let t = caps.get(1)?.as_str().split_whitespace().collect::<Vec<_>>().join(" ");
    if t.is_empty() { None } else { Some(t) }
}
