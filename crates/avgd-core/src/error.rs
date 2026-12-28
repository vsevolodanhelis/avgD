use serde::{Deserialize, Serialize};
use std::fmt;

/// A typed, user-presentable error. `code` is stable and machine-readable,
/// `message` is shown to the user (Ukrainian, the primary audience).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppError {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl AppError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self { code: code.to_string(), message: message.into(), detail: None }
    }
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::new("invalid_input", message)
    }
    pub fn robots(url: &str) -> Self {
        Self::new("robots_disallowed", "Сайт забороняє автоматичний доступ до цієї сторінки (robots.txt)")
            .with_detail(url)
    }
    pub fn http(status: u16, url: &str) -> Self {
        let msg = match status {
            401 | 403 => "Сайт відхилив запит (доступ заборонено або захист від ботів)",
            404 => "Сторінку не знайдено (404)",
            429 => "Занадто багато запитів — сайт обмежив доступ (429)",
            500..=599 => "Помилка на боці сайту",
            _ => "Сайт повернув помилку",
        };
        Self::new("http_error", format!("{msg} (HTTP {status})")).with_detail(url)
    }
    pub fn network(url: &str, e: impl fmt::Display) -> Self {
        Self::new("network_error", format!("Не вдалося підключитися до сайту: {e}")).with_detail(url)
    }
    pub fn timeout(url: &str) -> Self {
        Self::new("timeout", "Сайт не відповів вчасно").with_detail(url)
    }
    pub fn source(message: impl Into<String>) -> Self {
        Self::new("source_invalid", message)
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for AppError {}

impl From<AppError> for String {
    fn from(e: AppError) -> String {
        e.message
    }
}
