use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Column {
    pub key: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_en: Option<String>,
}

impl Column {
    pub fn new(key: &str, label: &str) -> Self {
        Self { key: key.to_string(), label: label.to_string(), label_en: None }
    }
    pub fn with_en(key: &str, label: &str, label_en: &str) -> Self {
        Self { key: key.to_string(), label: label.to_string(), label_en: Some(label_en.to_string()) }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum RowStatus {
    #[default]
    Ok,
    SourceNotFound,
    Error,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Row {
    /// Field key -> value. Missing values are simply absent / empty.
    pub cells: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(default)]
    pub status: RowStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_detail: Option<String>,
    /// Raw record (HTML fragment or JSON) kept for the "show raw data" view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Diagnostic {
    pub level: String, // "warn" | "info"
    pub code: String,
    pub message: String,
}

impl Diagnostic {
    pub fn warn(code: &str, message: impl Into<String>) -> Self {
        Self { level: "warn".into(), code: code.into(), message: message.into() }
    }
    pub fn info(code: &str, message: impl Into<String>) -> Self {
        Self { level: "info".into(), code: code.into(), message: message.into() }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct ExtractionResult {
    /// "single" | "bulk" | "metadata"
    pub mode: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_name: Option<String>,
    /// "html" | "json" | "metadata"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_kind: Option<String>,
    pub input: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub columns: Vec<Column>,
    pub rows: Vec<Row>,
    #[serde(default)]
    pub warnings: Vec<Diagnostic>,
    pub fetched_at: u64,
    pub duration_ms: u64,
}

impl ExtractionResult {
    /// Ensures a column exists (union by key, first appearance wins order).
    pub fn add_column(&mut self, col: &Column) {
        if !self.columns.iter().any(|c| c.key == col.key) {
            self.columns.push(col.clone());
        }
    }
}
