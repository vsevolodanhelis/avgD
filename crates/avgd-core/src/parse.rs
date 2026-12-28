use crate::model::{Column, Diagnostic, Row};
use scraper::{Html, Selector};
use std::collections::BTreeMap;

pub struct MetadataOutcome {
    pub columns: Vec<Column>,
    pub rows: Vec<Row>,
    pub warnings: Vec<Diagnostic>,
    pub title: Option<String>,
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn meta_row(label: &str, value: &str) -> Row {
    let mut cells = BTreeMap::new();
    cells.insert("field".to_string(), label.to_string());
    cells.insert("value".to_string(), value.to_string());
    Row { cells, ..Default::default() }
}

fn resolve_url(base: &str, href: &str) -> Option<String> {
    let href = href.trim();
    if href.is_empty() || href.starts_with("javascript:") || href.starts_with("data:") || href.starts_with('#') {
        return None;
    }
    match url::Url::parse(base).and_then(|b| b.join(href)) {
        Ok(u) if u.scheme() == "http" || u.scheme() == "https" => Some(u.to_string()),
        _ => None,
    }
}

/// Generic, source-less extraction: title, meta, Open Graph, Twitter Card,
/// JSON-LD, headings, links and images as a two-column (field / value) table.
pub fn extract_metadata(html_text: &str, final_url: &str) -> MetadataOutcome {
    let doc = Html::parse_document(html_text);
    let mut rows: Vec<Row> = Vec::new();
    let mut warnings: Vec<Diagnostic> = Vec::new();

    let sel = |s: &str| Selector::parse(s).ok();

    let title = sel("title")
        .and_then(|s| doc.select(&s).next())
        .map(|e| collapse(&e.text().collect::<String>()))
        .filter(|t| !t.is_empty());
    if let Some(t) = &title {
        rows.push(meta_row("Заголовок", t));
    }

    // <html lang>
    if let Some(html_el) = doc.select(&Selector::parse("html").unwrap()).next() {
        if let Some(lang) = html_el.value().attr("lang") {
            let l = lang.trim();
            if !l.is_empty() {
                rows.push(meta_row("Мова сторінки", l));
            }
        }
    }

    // canonical
    if let Some(s) = sel("link[rel~=\"canonical\"]") {
        for el in doc.select(&s) {
            if let Some(href) = el.value().attr("href") {
                if let Some(abs) = resolve_url(final_url, href) {
                    rows.push(meta_row("Canonical URL", &abs));
                }
            }
        }
    }

    let mut og_rows: Vec<(String, String)> = Vec::new();
    let mut tw_rows: Vec<(String, String)> = Vec::new();
    let mut standard: Vec<(String, String)> = Vec::new();
    let mut other_meta: Vec<(String, String)> = Vec::new();

    if let Some(s) = sel("meta") {
        for el in doc.select(&s) {
            let v = el.value();
            let content = v.attr("content").unwrap_or("").trim().to_string();
            if content.is_empty() {
                continue;
            }
            let prop = v.attr("property").unwrap_or("").trim().to_ascii_lowercase();
            let name = v.attr("name").unwrap_or("").trim().to_ascii_lowercase();
            let key = if !prop.is_empty() { prop } else { name };
            if key.is_empty() {
                continue;
            }
            if let Some(rest) = key.strip_prefix("og:") {
                og_rows.push((rest.to_string(), content));
            } else if let Some(rest) = key.strip_prefix("twitter:") {
                tw_rows.push((rest.to_string(), content));
            } else if matches!(key.as_str(), "description" | "keywords" | "robots" | "author" | "generator" | "viewport" | "theme-color" | "application-name") {
                standard.push((key, content));
            } else if key.starts_with("article:") || key.starts_with("fb:") {
                og_rows.push((key, content));
            } else {
                other_meta.push((key, content));
            }
        }
    }

    let label_for = |k: &str| -> String {
        match k {
            "description" => "Опис".into(),
            "keywords" => "Ключові слова".into(),
            "robots" => "Мета: robots".into(),
            "author" => "Мета: author".into(),
            "generator" => "Мета: generator".into(),
            "viewport" => "Мета: viewport".into(),
            "theme-color" => "Мета: theme-color".into(),
            "application-name" => "Мета: application-name".into(),
            other => format!("Мета: {other}"),
        }
    };
    for (k, v) in standard {
        rows.push(meta_row(&label_for(&k), &v));
    }
    for (k, v) in other_meta {
        rows.push(meta_row(&format!("Мета: {k}"), &v));
    }
    for (k, v) in og_rows {
        rows.push(meta_row("Open Graph", &format!("{k}: {v}")));
    }
    for (k, v) in tw_rows {
        rows.push(meta_row("Twitter Card", &format!("{k}: {v}")));
    }

    // JSON-LD
    if let Some(s) = sel("script[type=\"application/ld+json\"]") {
        for el in doc.select(&s) {
            let raw = collapse(&el.text().collect::<String>());
            if raw.is_empty() {
                continue;
            }
            let value = match serde_json::from_str::<serde_json::Value>(&raw) {
                Ok(v) => serde_json::to_string(&v).unwrap_or(raw.clone()),
                Err(_) => raw.clone(),
            };
            rows.push(meta_row("JSON-LD", &value));
        }
    }

    // Headings
    for level in 1..=6u8 {
        let s = format!("h{level}");
        if let Some(sel_h) = sel(&s) {
            for el in doc.select(&sel_h) {
                let t = collapse(&el.text().collect::<String>());
                if !t.is_empty() {
                    rows.push(meta_row(&format!("H{level}"), &t));
                }
            }
        }
    }

    // Links
    const MAX_LINKS: usize = 500;
    let mut link_count = 0usize;
    if let Some(s) = sel("a[href]") {
        for el in doc.select(&s) {
            if link_count >= MAX_LINKS {
                warnings.push(Diagnostic::warn("links_truncated", format!("Показано перші {MAX_LINKS} посилань")));
                break;
            }
            let href = el.value().attr("href").unwrap_or("");
            let Some(abs) = resolve_url(final_url, href) else { continue };
            let text = collapse(&el.text().collect::<String>());
            let value = if text.is_empty() { abs } else { format!("{text} — {abs}") };
            rows.push(meta_row("Посилання", &value));
            link_count += 1;
        }
    }

    // Images
    const MAX_IMAGES: usize = 300;
    let mut img_count = 0usize;
    if let Some(s) = sel("img") {
        for el in doc.select(&s) {
            if img_count >= MAX_IMAGES {
                warnings.push(Diagnostic::warn("images_truncated", format!("Показано перші {MAX_IMAGES} зображень")));
                break;
            }
            let src = el.value().attr("src").or_else(|| el.value().attr("data-src")).unwrap_or("");
            let Some(abs) = resolve_url(final_url, src) else { continue };
            let alt = el.value().attr("alt").unwrap_or("").trim();
            let value = if alt.is_empty() { abs } else { format!("{alt} — {abs}") };
            rows.push(meta_row("Зображення", &value));
            img_count += 1;
        }
    }

    if rows.is_empty() {
        warnings.push(Diagnostic::warn("empty_page", "На сторінці не знайдено жодних метаданих"));
    }

    MetadataOutcome {
        columns: vec![
            Column::with_en("field", "Поле", "Field"),
            Column::with_en("value", "Значення", "Value"),
        ],
        rows,
        warnings,
        title,
    }
}
