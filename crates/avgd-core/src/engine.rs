use crate::error::AppError;
use crate::fetch::{FetchOpts, Fetcher};
use crate::jsonptr;
use crate::model::*;
use crate::parse::extract_metadata;
use crate::sources::{split_selector_attr, FieldSpec, Registry, RequestSpec, SourceDef};
use crate::transforms::apply_transforms_with_base;
use crate::util::{looks_like_url, normalize_url, now_ms, percent_encode_query, truncate_chars};
use scraper::{ElementRef, Html, Selector};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Serialize, Clone, Debug)]
pub struct CandidateInfo {
    pub source_id: String,
    pub name: String,
    pub name_en: Option<String>,
    pub kind: String,
    pub target_url: String,
    /// "url" (matched by pattern) | "domain" (bare domain fallback) | "search" | "forced"
    pub via: String,
}

pub enum Resolved {
    Url { url: String, matched: Option<CandidateInfo> },
    Query { candidates: Vec<CandidateInfo> },
    Empty,
}

fn candidate(def: &SourceDef, target_url: String, via: &str) -> CandidateInfo {
    CandidateInfo {
        source_id: def.id.clone(),
        name: def.name.clone(),
        name_en: def.name_en.clone(),
        kind: def.kind.clone(),
        target_url,
        via: via.to_string(),
    }
}

pub fn build_search_url(template: &str, query: &str) -> String {
    template.replace("{query}", &percent_encode_query(query))
}

/// Decides what the user's input means: a URL for a known source, a URL for
/// generic extraction, or a search query for one or more searchable sources.
pub fn resolve(reg: &Registry, input: &str, forced: Option<&str>) -> Result<Resolved, AppError> {
    let raw = input.trim();
    if raw.is_empty() {
        return Ok(Resolved::Empty);
    }
    if let Some(fid) = forced {
        let def = reg.get(fid).ok_or_else(|| AppError::new("source_not_found", "Джерело не знайдено").with_detail(fid))?;
        if looks_like_url(raw) {
            let u = normalize_url(raw).unwrap();
            let us = u.to_string();
            return Ok(Resolved::Url { url: us.clone(), matched: Some(candidate(def, us, "forced")) });
        }
        if let Some(t) = &def.search_url {
            let target = build_search_url(t, raw);
            return Ok(Resolved::Url { url: target.clone(), matched: Some(candidate(def, target, "forced")) });
        }
        return Err(AppError::invalid_input("Це джерело працює лише з URL — введіть адресу сторінки"));
    }
    if looks_like_url(raw) {
        let u = normalize_url(raw).unwrap();
        let us = u.to_string();
        if let Some(def) = reg.match_url(&us) {
            return Ok(Resolved::Url { url: us.clone(), matched: Some(candidate(def, us, "url")) });
        }
        // Bare domain (or root path) of a known source -> use its entry URL.
        if (u.path() == "/" || u.path().is_empty()) && u.query().is_none() {
            if let Some(host) = u.host_str() {
                if let Some(def) = reg.find_by_host(host) {
                    if let Some(entry) = &def.url {
                        return Ok(Resolved::Url { url: entry.clone(), matched: Some(candidate(def, entry.clone(), "domain")) });
                    }
                }
            }
        }
        return Ok(Resolved::Url { url: us, matched: None });
    }
    let candidates: Vec<CandidateInfo> = reg
        .search_candidates()
        .iter()
        .map(|d| {
            let t = build_search_url(d.search_url.as_deref().unwrap_or(""), raw);
            candidate(d, t, "search")
        })
        .collect();
    Ok(Resolved::Query { candidates })
}

struct DriverOut {
    rows: Vec<Row>,
    next: Option<String>,
    warnings: Vec<Diagnostic>,
}

struct CompiledField<'a> {
    f: &'a FieldSpec,
    css: Selector,
    attr: Option<String>,
    /// `Some('+')`: next element sibling of the row; `Some('~')`: following siblings.
    sibling: Option<char>,
    /// No selector given: the source never publishes this field (always empty).
    missing: bool,
}

fn drive_html(def: &SourceDef, text: &str, base_url: &str) -> Result<DriverOut, AppError> {
    let doc = Html::parse_document(text);
    let mut warnings: Vec<Diagnostic> = Vec::new();

    let row_selector = def.row.selector.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let records: Vec<ElementRef> = match row_selector {
        Some(sel) => {
            let s = Selector::parse(sel).map_err(|e| AppError::source(format!("Некоректний селектор рядків «{sel}»: {e:?}")))?;
            let v: Vec<ElementRef> = doc.select(&s).collect();
            if v.is_empty() {
                warnings.push(Diagnostic::warn(
                    "no_rows",
                    format!("Селектор рядків «{sel}» не знайшов жодного запису — можливо, розмітка сайту змінилася"),
                ));
            }
            v
        }
        None => Vec::new(),
    };
    let no_row = records.is_empty();

    let mut compiled: Vec<CompiledField> = Vec::new();
    for f in &def.fields {
        let raw = f.selector.as_deref().unwrap_or("").trim();
        if raw.is_empty() {
            compiled.push(CompiledField {
                f,
                css: Selector::parse("avgd-never-match").unwrap(),
                attr: None,
                sibling: None,
                missing: true,
            });
            continue;
        }
        let (sibling, rest) = if let Some(r) = raw.strip_prefix('+') {
            (Some('+'), r.trim())
        } else if let Some(r) = raw.strip_prefix('~') {
            (Some('~'), r.trim())
        } else {
            (None, raw)
        };
        let (css, attr) = split_selector_attr(rest);
        let sel = Selector::parse(css.trim()).map_err(|e| AppError::source(format!("Поле «{}»: некоректний CSS-селектор: {e:?}", f.key)))?;
        compiled.push(CompiledField { f, css: sel, attr: attr.map(|a| a.to_string()), sibling, missing: false });
    }

    let count = if no_row { 1 } else { records.len() };
    let mut rows: Vec<Row> = Vec::with_capacity(count);
    for idx in 0..count {
        let rec = if no_row { None } else { Some(records[idx]) };
        let mut cells: BTreeMap<String, String> = BTreeMap::new();
        for cf in &compiled {
            let raw_value = if cf.f.page || no_row {
                field_from_doc(&doc, cf)
            } else {
                field_from_el(rec.unwrap(), cf)
            };
            let v = apply_transforms_with_base(raw_value, &cf.f.transform, Some(base_url));
            cells.insert(cf.f.key.clone(), v);
        }
        let raw = rec.map(|r| truncate_chars(&r.html(), 4000));
        rows.push(Row { cells, raw, ..Default::default() });
    }

    let next = def.row.next.as_deref().map(str::trim).filter(|s| !s.is_empty()).and_then(|spec| html_next(&doc, spec, base_url));

    Ok(DriverOut { rows, next, warnings })
}

fn next_element_siblings(el: ElementRef) -> Vec<ElementRef> {
    let mut out = Vec::new();
    for sib in el.next_siblings() {
        if matches!(sib.value(), scraper::Node::Element(_)) {
            if let Some(er) = ElementRef::wrap(sib) {
                out.push(er);
            }
        }
    }
    out
}

/// Value of the first matching element with non-empty text/attribute content
/// (markup often wraps names in redundant empty links); falls back to the first match.
fn first_non_empty<'a>(els: impl Iterator<Item = ElementRef<'a>>, attr: &Option<String>) -> String {
    let mut first: Option<String> = None;
    for el in els {
        let v = pick_value(el, attr);
        if !v.trim().is_empty() {
            return v;
        }
        if first.is_none() {
            first = Some(v);
        }
    }
    first.unwrap_or_default()
}

fn field_from_el(rec: ElementRef, cf: &CompiledField) -> String {
    if cf.missing {
        return String::new();
    }
    match cf.sibling {
        Some('+') => {
            let sibs = next_element_siblings(rec);
            match sibs.first() {
                Some(s) if cf.css.matches(s) => pick_value(*s, &cf.attr),
                _ => String::new(),
            }
        }
        Some('~') => first_non_empty(next_element_siblings(rec).into_iter().filter(|s| cf.css.matches(s)), &cf.attr),
        _ => first_non_empty(rec.select(&cf.css), &cf.attr),
    }
}

fn field_from_doc(doc: &Html, cf: &CompiledField) -> String {
    if cf.missing {
        return String::new();
    }
    first_non_empty(doc.select(&cf.css), &cf.attr)
}

/// Text of an element with spaces inserted for `<br>` and block-level boundaries,
/// so `<a>Прізвище<br>Ім'я</a>` becomes "Прізвище Ім'я" instead of "ПрізвищеІм'я".
fn text_content(el: ElementRef) -> String {
    let mut out = String::new();
    for child in el.children() {
        match child.value() {
            scraper::Node::Text(t) => out.push_str(&t.text),
            scraper::Node::Element(e) => {
                let name = e.name();
                if name == "br" {
                    out.push(' ');
                } else if !matches!(name, "script" | "style" | "template" | "noscript") {
                    let is_block = matches!(
                        name,
                        "p" | "div" | "li" | "ul" | "ol" | "tr" | "td" | "th" | "table" | "section" | "article" | "header" | "footer" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "dd" | "dt" | "blockquote"
                    );
                    if let Some(sub) = ElementRef::wrap(child) {
                        out.push_str(&text_content(sub));
                    }
                    if is_block {
                        out.push(' ');
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn pick_value(el: ElementRef, attr: &Option<String>) -> String {
    match attr {
        Some(a) => el.value().attr(a).unwrap_or("").to_string(),
        None => text_content(el),
    }
}

fn html_next(doc: &Html, spec: &str, base_url: &str) -> Option<String> {
    let (css, attr) = split_selector_attr(spec);
    let attr = attr.unwrap_or("href");
    let sel = Selector::parse(css.trim()).ok()?;
    let el = doc.select(&sel).next()?;
    let href = el.value().attr(attr)?.trim();
    if href.is_empty() || href.starts_with('#') {
        return None;
    }
    let joined = url::Url::parse(base_url).ok()?.join(href).ok()?;
    if joined.scheme() != "http" && joined.scheme() != "https" {
        return None;
    }
    Some(joined.to_string())
}

fn drive_json(def: &SourceDef, text: &str, base_url: &str) -> Result<DriverOut, AppError> {
    let root: Value = serde_json::from_str(text).map_err(|e| AppError::new("json_parse", format!("Відповідь не є коректним JSON: {e}")))?;
    let mut warnings: Vec<Diagnostic> = Vec::new();
    let rp = def.row.pointer.as_deref().unwrap_or("").trim();
    let whole = rp.is_empty();
    let records: Vec<&Value> = if whole {
        vec![&root]
    } else {
        let v = jsonptr::resolve(&root, rp);
        if v.is_empty() {
            warnings.push(Diagnostic::warn(
                "no_rows",
                format!("Шлях «{rp}» не знайдено, він не є масивом або не містить записів"),
            ));
        }
        v
    };

    let mut missing: HashSet<String> = HashSet::new();
    let mut rows: Vec<Row> = Vec::with_capacity(records.len());
    for rec in &records {
        let mut cells: BTreeMap<String, String> = BTreeMap::new();
        for f in &def.fields {
            let ptr = f.pointer.as_deref().unwrap_or("").trim();
            if ptr.is_empty() && !f.page {
                // Empty pointer = the source does not publish this field; the column stays empty.
                cells.insert(f.key.clone(), String::new());
                continue;
            }
            let node: &Value = if f.page || whole { &root } else { *rec };
            let found = jsonptr::resolve(node, ptr);
            let sep = f.join.clone().unwrap_or_else(|| ", ".to_string());
            let value = found
                .iter()
                .map(|v| jsonptr::scalar_to_string(v))
                .filter(|s| !s.trim().is_empty())
                .collect::<Vec<_>>()
                .join(&sep);
            if value.is_empty() && found.is_empty() && missing.insert(f.key.clone()) {
                warnings.push(Diagnostic::warn(
                    "field_missing",
                    format!("Поле «{}»: шлях «{ptr}» нічого не знаходить у записі", f.key),
                ));
            }
            let v = apply_transforms_with_base(value, &f.transform, Some(base_url));
            cells.insert(f.key.clone(), v);
        }
        let raw = truncate_chars(&serde_json::to_string(rec).unwrap_or_default(), 4000);
        rows.push(Row { cells, raw: Some(raw), ..Default::default() });
    }

    let next = {
        let np = def.row.next.as_deref().unwrap_or("").trim();
        if np.is_empty() {
            None
        } else {
            jsonptr::resolve(&root, np)
                .first()
                .map(|v| jsonptr::scalar_to_string(v))
                .filter(|s| !s.trim().is_empty())
                .and_then(|s| url::Url::parse(base_url).ok().and_then(|b| b.join(s.trim()).ok()))
                .filter(|u| u.scheme() == "http" || u.scheme() == "https")
                .map(|u| u.to_string())
        }
    };

    Ok(DriverOut { rows, next, warnings })
}

fn load_cookie(data_dir: &Path, req: &RequestSpec) -> Option<String> {
    let name = req.cookie_file.as_deref()?.trim();
    if name.is_empty() {
        return None;
    }
    let text = std::fs::read_to_string(data_dir.join(name)).ok()?;
    let cookie = text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect::<Vec<_>>()
        .join("; ");
    if cookie.is_empty() {
        None
    } else {
        Some(cookie)
    }
}

#[derive(Clone, Debug)]
pub struct ExtractOutcome {
    pub columns: Vec<Column>,
    pub rows: Vec<Row>,
    pub warnings: Vec<Diagnostic>,
    pub final_url: String,
    pub pages: u32,
}

/// Runs a source definition over a URL, following pagination up to `row.max_pages`.
pub async fn extract_with_source(
    def: &SourceDef,
    fetcher: &Fetcher,
    target_url: &str,
    data_dir: &Path,
    refresh: bool,
    cancel: Option<&AtomicBool>,
) -> Result<ExtractOutcome, AppError> {
    let opts = FetchOpts {
        delay_ms: def.request.delay_ms.unwrap_or(400),
        headers: def.request.headers.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        cookie: load_cookie(data_dir, &def.request),
    };
    let max_pages = def.row.max_pages.unwrap_or(20).clamp(1, 200);
    let mut current = target_url.to_string();
    let mut visited: HashSet<String> = HashSet::new();
    let mut all_rows: Vec<Row> = Vec::new();
    let mut warnings: Vec<Diagnostic> = Vec::new();
    let mut final_url = target_url.to_string();
    let mut pages_done: u32 = 0;

    for page in 1..=max_pages {
        if let Some(c) = cancel {
            if c.load(Ordering::Relaxed) {
                break;
            }
        }
        if !visited.insert(current.clone()) {
            break;
        }
        let fetched = match fetcher.fetch_text(&current, &opts, refresh).await {
            Ok(p) => p,
            Err(e) => {
                if page == 1 {
                    return Err(e);
                }
                warnings.push(Diagnostic::warn("page_error", format!("Сторінка {page}: {} — збір зупинено", e.message)));
                break;
            }
        };
        let out = if def.is_json() {
            drive_json(def, &fetched.text, &fetched.final_url)?
        } else {
            drive_html(def, &fetched.text, &fetched.final_url)?
        };
        if page == 1 {
            final_url = fetched.final_url.clone();
        }
        pages_done = page;
        warnings.extend(out.warnings);
        let next = out.next;
        for mut r in out.rows {
            r.source_url = Some(fetched.final_url.clone());
            r.page = Some(page);
            all_rows.push(r);
        }
        match next {
            Some(n) if n != fetched.final_url && n != current && page < max_pages => current = n,
            _ => break,
        }
    }

    if all_rows.is_empty() && warnings.is_empty() {
        warnings.push(Diagnostic::warn("no_rows", "Жодного запису не знайдено"));
    }

    let columns = def
        .fields
        .iter()
        .map(|f| Column { key: f.key.clone(), label: f.label.clone(), label_en: f.label_en.clone() })
        .collect();

    Ok(ExtractOutcome { columns, rows: all_rows, warnings, final_url, pages: pages_done })
}

/// Offline extraction of a single saved payload (fixture tests, diagnostics).
/// Does not touch the network; `base_url` is used for relative links / `abs_url`.
pub fn extract_offline(def: &SourceDef, text: &str, base_url: &str) -> Result<ExtractOutcome, AppError> {
    let out = if def.is_json() {
        drive_json(def, text, base_url)?
    } else {
        drive_html(def, text, base_url)?
    };
    let mut warnings = out.warnings;
    if out.rows.is_empty() && warnings.is_empty() {
        warnings.push(Diagnostic::warn("no_rows", "Жодного запису не знайдено"));
    }
    let columns = def
        .fields
        .iter()
        .map(|f| Column { key: f.key.clone(), label: f.label.clone(), label_en: f.label_en.clone() })
        .collect();
    Ok(ExtractOutcome { columns, rows: out.rows, warnings, final_url: base_url.to_string(), pages: 1 })
}

/// Single URL without a matching source: generic metadata extraction.
pub async fn extract_generic(fetcher: &Fetcher, url: &str, refresh: bool) -> Result<ExtractionResult, AppError> {
    let started = now_ms();
    let page = fetcher.fetch_text(url, &FetchOpts::default(), refresh).await?;
    let md = extract_metadata(&page.text, &page.final_url);
    Ok(ExtractionResult {
        mode: "metadata".into(),
        source_id: None,
        source_name: None,
        source_kind: Some("metadata".into()),
        input: url.to_string(),
        url: Some(page.final_url.clone()),
        title: md.title,
        columns: md.columns,
        rows: md.rows,
        warnings: md.warnings,
        fetched_at: now_ms(),
        duration_ms: now_ms().saturating_sub(started),
    })
}

pub fn outcome_to_result(mode: &str, def: &SourceDef, input: &str, outcome: ExtractOutcome, started: u64) -> ExtractionResult {
    ExtractionResult {
        mode: mode.to_string(),
        source_id: Some(def.id.clone()),
        source_name: Some(def.name.clone()),
        source_kind: Some(def.kind.clone()),
        input: input.to_string(),
        url: Some(outcome.final_url),
        title: None,
        columns: outcome.columns,
        rows: outcome.rows,
        warnings: outcome.warnings,
        fetched_at: now_ms(),
        duration_ms: now_ms().saturating_sub(started),
    }
}
