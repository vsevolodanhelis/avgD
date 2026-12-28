//! HTTP API for the local AvgD web UI (PEP registry edition).

use crate::registry::db::{ChangeFilter, PersonLabels, PersonQuery, RelatedInput};
use crate::registry::snapshot::{
    import_snapshot_bytes, SNAPSHOT_DESCRIPTION_EN, SNAPSHOT_DESCRIPTION_UK, SNAPSHOT_MAX_BYTES, SNAPSHOT_NAME_EN, SNAPSHOT_NAME_UK,
    SNAPSHOT_SOURCE_ID,
};
use crate::registry::sync::start_sync;
use crate::state::{AppState, Settings};
use crate::update;
use avgd_core::engine::{build_search_url, extract_generic, extract_with_source, resolve, Resolved};
use avgd_core::error::AppError;
use avgd_core::model::Column;
use avgd_core::sources::{custom_dir, delete_custom, parse_def, write_custom};
use avgd_core::util::{looks_like_url, normalize_url, now_ms};
use avgd_export::Table;
use axum::body::Body;
use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

const INDEX_HTML: &str = include_str!("../../../web/index.html");
const APP_JS: &str = include_str!("../../../web/app.js");
const STYLES_CSS: &str = include_str!("../../../web/styles.css");

const MAX_EXPORT_ROWS: usize = 200_000;
const TEST_PREVIEW_ROWS: usize = 100;

type ApiResult = Result<Json<Value>, ApiError>;

pub struct ApiError {
    pub status: StatusCode,
    pub err: AppError,
}

impl ApiError {
    fn bad(code: &str, message: impl Into<String>) -> Self {
        Self { status: StatusCode::BAD_REQUEST, err: AppError::new(code, message) }
    }
    fn not_found(message: impl Into<String>) -> Self {
        Self { status: StatusCode::NOT_FOUND, err: AppError::new("not_found", message) }
    }
    fn internal(message: impl Into<String>) -> Self {
        Self { status: StatusCode::INTERNAL_SERVER_ERROR, err: AppError::new("internal", message) }
    }
}

impl From<AppError> for ApiError {
    fn from(e: AppError) -> Self {
        let status = match e.code.as_str() {
            "source_not_found" => StatusCode::NOT_FOUND,
            "internal" => StatusCode::INTERNAL_SERVER_ERROR,
            _ => StatusCode::BAD_REQUEST,
        };
        Self { status, err: e }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut err = serde_json::to_value(&self.err).unwrap_or_else(|_| json!({}));
        if let Value::Object(ref mut m) = err {
            m.entry("detail").or_insert(Value::Null);
        }
        (self.status, Json(json!({ "ok": false, "error": err }))).into_response()
    }
}

fn read_json<T: DeserializeOwned>(p: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    p.map(|j| j.0)
        .map_err(|e| ApiError::bad("bad_request", format!("Некоректний запит: {}", e.body_text())))
}

fn parse_id(raw: &str) -> Option<i64> {
    raw.trim().parse::<i64>().ok().filter(|n| *n > 0)
}

fn today_start_ms() -> i64 {
    use chrono::{Local, TimeZone};
    let now = Local::now();
    match now.date_naive().and_hms_opt(0, 0, 0).and_then(|n| Local.from_local_datetime(&n).single()) {
        Some(dt) => dt.timestamp_millis(),
        None => now.timestamp_millis() - 86_400_000,
    }
}

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/index.html", get(index))
        .route("/app.js", get(app_js))
        .route("/styles.css", get(styles_css))
        .route("/favicon.ico", get(favicon))
        .route("/api/health", get(health))
        .route("/api/ping", post(ping))
        .route("/api/registry", get(registry_list))
        .route("/api/registry/rows", post(registry_rows))
        .route("/api/registry/export-meta", post(registry_export_meta))
        .route("/api/registry/seed", post(registry_seed))
        .route("/api/registry/history", get(registry_history))
        .route("/api/registry/sync", post(start_sync_handler))
        .route("/api/registry/sync", get(sync_status))
        .route("/api/registry/sync/{job}", get(sync_job))
        .route("/api/registry/url", post(registry_url))
        .route("/api/registry/backups", get(backups_list))
        .route("/api/registry/backups", post(backups_create))
        .route("/api/registry/{id}", get(registry_person))
        .route("/api/sync/runs", get(runs_list))
        .route("/api/sync/runs/{id}", get(runs_get))
        .route("/api/related", get(related_list))
        .route("/api/related", post(related_create))
        .route("/api/related/{id}", put(related_update))
        .route("/api/related/{id}", delete(related_delete))
        .route("/api/sources", get(list_sources))
        .route("/api/sources/test", post(test_source))
        .route("/api/sources/parse", post(parse_source))
        .route("/api/sources/{id}", get(get_source))
        .route("/api/sources/{id}", put(put_source))
        .route("/api/sources/{id}", delete(delete_source))
        .route("/api/sources/{id}/toggle", post(toggle_source))
        .route("/api/sources/{id}/duplicate", post(duplicate_source))
        .route("/api/sources/{id}/import", post(import_snapshot))
        .route("/api/settings", get(get_settings))
        .route("/api/settings", put(put_settings))
        .route("/api/export", post(do_export))
        .route("/api/exports", get(list_exports))
        .route("/api/exports/{name}", get(download_export))
        .route("/api/reveal", post(reveal_export))
        .route("/api/open-folder", post(open_folder))
        .route("/api/diagnostics", get(diagnostics))
        .route("/api/update/check", get(update_check))
        .route("/api/update/status", get(update_status))
        .route("/api/update/download", post(update_download))
        .route("/api/update/apply", post(update_apply))
        .route("/api/cache/clear", post(clear_cache))
        .layer(DefaultBodyLimit::max(64 * 1024 * 1024))
        .layer(middleware::from_fn(security_headers))
        .layer(middleware::from_fn(security_guard))
        .with_state(state)
}

// ---------------------------------------------------------------------------
// Local-server security: Host/Origin guard and response hardening headers

fn host_allowed(host: &str) -> bool {
    let h = host.trim().to_ascii_lowercase();
    let Some((name, rest)) = h.split_once(':') else {
        return h == "127.0.0.1" || h == "localhost";
    };
    (name == "127.0.0.1" || name == "localhost")
        && !rest.is_empty()
        && rest.len() <= 5
        && rest.chars().all(|c| c.is_ascii_digit())
}

/// Rejects requests whose Host is not loopback (DNS rebinding protection) or
/// whose Origin is a foreign web origin (cross-site request protection).
async fn security_guard(req: Request, next: Next) -> Response {
    let host = req
        .headers()
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if !host_allowed(&host) {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "ok": false, "error": { "code": "forbidden", "message": "Недозволений Host" } })),
        )
            .into_response();
    }
    if let Some(origin) = req.headers().get(header::ORIGIN).and_then(|v| v.to_str().ok()) {
        let o = origin.trim().to_ascii_lowercase();
        let ok = o.strip_prefix("http://") == Some(host.as_str()) || o.strip_prefix("https://") == Some(host.as_str());
        if !ok {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({ "ok": false, "error": { "code": "forbidden", "message": "Недозволений Origin" } })),
            )
                .into_response();
        }
    }
    next.run(req).await
}

async fn security_headers(req: Request, next: Next) -> Response {
    let mut resp = next.run(req).await;
    let h = resp.headers_mut();
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; \
             connect-src 'self'; font-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'",
        ),
    );
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    resp
}

// ---------------------------------------------------------------------------
// Static assets

async fn index() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], INDEX_HTML)
}
async fn app_js() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], APP_JS)
}
async fn styles_css() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], STYLES_CSS)
}
async fn favicon() -> impl IntoResponse {
    StatusCode::NO_CONTENT
}

// ---------------------------------------------------------------------------
// Health / heartbeat

async fn health(State(st): State<Arc<AppState>>) -> Json<Value> {
    let (reg_sources, reg_errors) = {
        let reg = st.registry.read().unwrap();
        (reg.defs.len(), reg.errors.clone())
    };
    let (cache_pages, cache_bytes) = st.fetcher.cache_stats();
    let settings = st.settings.read().unwrap().clone();
    let persons = st.db.person_count().unwrap_or(0);
    let last_sync_at = st.db.last_sync_at();
    let sync_active = st.sync.active().is_some();
    let db_size = st.db.db_size();
    Json(json!({
        "ok": true,
        "name": "AvgD",
        "version": env!("CARGO_PKG_VERSION"),
        "portable": st.portable,
        "data_dir": st.data_dir.display().to_string(),
        "sources": reg_sources,
        "source_errors": reg_errors,
        "cache_pages": cache_pages,
        "cache_bytes": cache_bytes,
        "settings": settings,
        "persons": persons,
        "last_sync_at": last_sync_at,
        "sync_active": sync_active,
        "db_size": db_size,
        "schema_version": st.db.schema_version(),
        "seed_available": st.seed_available(),
        "install_mode": update::detect_install_mode(),
    }))
}

async fn ping(State(st): State<Arc<AppState>>) -> Json<Value> {
    st.last_ping.store(now_ms(), Ordering::Relaxed);
    Json(json!({ "ok": true }))
}

async fn clear_cache(State(st): State<Arc<AppState>>) -> Json<Value> {
    st.fetcher.cache_clear();
    Json(json!({ "ok": true }))
}

// ---------------------------------------------------------------------------
// Registry: persons, sync, URL preview, backups

fn source_infos(st: &AppState) -> Vec<Value> {
    let mut out: Vec<Value> = {
        let reg = st.registry.read().unwrap();
        reg.defs
            .iter()
            .map(|d| {
                json!({
                    "id": d.id,
                    "name": d.name,
                    "name_en": d.name_en,
                    "enabled": d.enabled,
                    "url": d.url,
                    "builtin": d.builtin,
                })
            })
            .collect()
    };
    // The offline NACP snapshot is a synthetic, read-only source that lives
    // outside the TOML registry; it still appears in source lists and filters.
    out.push(json!({
        "id": SNAPSHOT_SOURCE_ID,
        "name": SNAPSHOT_NAME_UK,
        "name_en": SNAPSHOT_NAME_EN,
        "enabled": true,
        "url": null,
        "builtin": true,
        "snapshot": true,
        "person_count": st.db.source_person_count(SNAPSHOT_SOURCE_ID),
        "last_import_at": st.db.last_source_import_at(SNAPSHOT_SOURCE_ID),
    }));
    out
}

/// JSON shape of the read-only snapshot source for `/api/sources`, matching
/// the fields of `avgd_core::sources::SourceSummary` plus snapshot metadata.
fn snapshot_source_json(st: &AppState) -> Value {
    let lang_en = st.settings.read().unwrap().lang == "en";
    json!({
        "id": SNAPSHOT_SOURCE_ID,
        "name": SNAPSHOT_NAME_UK,
        "name_en": SNAPSHOT_NAME_EN,
        "kind": "xml",
        "enabled": true,
        "builtin": true,
        "match": [],
        "url": null,
        "search_url": null,
        "description": if lang_en { SNAPSHOT_DESCRIPTION_EN } else { SNAPSHOT_DESCRIPTION_UK },
        "registry": {},
        "field_count": 0,
        "snapshot": true,
        "person_count": st.db.source_person_count(SNAPSHOT_SOURCE_ID),
        "last_import_at": st.db.last_source_import_at(SNAPSHOT_SOURCE_ID),
    })
}

const REG_DEFAULT_PAGE_SIZE: i64 = 50;
const REG_MAX_PAGE_SIZE: i64 = 200;

/// Filter/sort payload shared by the registry list, export and rows endpoints.
#[derive(Deserialize, Clone, Debug, Default)]
struct RegFilterReq {
    #[serde(default)]
    q: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    date: String,
    #[serde(default)]
    sort: String,
    #[serde(default)]
    dir: String,
    /// Client timezone offset in minutes (`Date#getTimezoneOffset`), for date columns.
    #[serde(default)]
    tz: Option<i64>,
}

impl RegFilterReq {
    fn has_filters(&self) -> bool {
        !self.q.trim().is_empty()
            || !self.category.trim().is_empty()
            || !self.status.trim().is_empty()
            || !self.source.trim().is_empty()
            || self.date_days() > 0
    }
    fn date_days(&self) -> i64 {
        self.date.trim().parse::<i64>().unwrap_or(0).max(0)
    }
}

/// Display labels (current UI language) for categories, statuses and sources.
struct DisplayLabels {
    categories: HashMap<String, String>,
    statuses: HashMap<String, String>,
    sources: HashMap<String, String>,
}

impl DisplayLabels {
    fn load_lang(st: &AppState, lang_en: bool) -> DisplayLabels {
        let mut categories = HashMap::new();
        for (key, uk, en) in [
            ("national", "Національний ПЕП", "National PEP"),
            ("foreign", "Іноземний ПЕП", "Foreign PEP"),
            ("international", "Міжнародний ПЕП", "International organisation PEP"),
            ("related", "Пов’язана особа", "Related person"),
        ] {
            categories.insert(key.to_string(), if lang_en { en } else { uk }.to_string());
        }
        let mut statuses = HashMap::new();
        for (key, uk, en) in [
            ("new", "Новий", "New"),
            ("updated", "Оновлений", "Updated"),
            ("verified", "Перевірений", "Verified"),
            ("missing", "Відсутній у джерелі", "Missing from source"),
        ] {
            statuses.insert(key.to_string(), if lang_en { en } else { uk }.to_string());
        }
        let mut sources = HashMap::new();
        {
            let reg = st.registry.read().unwrap();
            for d in &reg.defs {
                let name = match (&d.name_en, lang_en) {
                    (Some(en), true) if !en.trim().is_empty() => en.clone(),
                    _ => d.name.clone(),
                };
                sources.insert(d.id.clone(), name);
            }
        }
        sources.insert(
            SNAPSHOT_SOURCE_ID.to_string(),
            if lang_en { SNAPSHOT_NAME_EN } else { SNAPSHOT_NAME_UK }.to_string(),
        );
        DisplayLabels { categories, statuses, sources }
    }

    fn load(st: &AppState) -> DisplayLabels {
        let lang_en = st.settings.read().unwrap().lang == "en";
        Self::load_lang(st, lang_en)
    }

    /// Ukrainian labels used by every export regardless of the UI language.
    fn load_uk(st: &AppState) -> DisplayLabels {
        Self::load_lang(st, false)
    }

    fn cat<'a>(&'a self, key: &'a str) -> &'a str {
        self.categories.get(key).map(String::as_str).filter(|s| !s.is_empty()).unwrap_or(key)
    }
    fn status<'a>(&'a self, key: &'a str) -> &'a str {
        self.statuses.get(key).map(String::as_str).filter(|s| !s.is_empty()).unwrap_or(key)
    }
    fn source<'a>(&'a self, id: &'a str) -> &'a str {
        self.sources.get(id).map(String::as_str).filter(|s| !s.is_empty()).unwrap_or(id)
    }

    /// Lowercased copy used for case-insensitive search/sort.
    fn person_labels(&self) -> PersonLabels {
        let lower = |m: &HashMap<String, String>| -> HashMap<String, String> {
            m.iter().map(|(k, v)| (k.clone(), v.to_lowercase())).collect()
        };
        PersonLabels {
            categories: lower(&self.categories),
            statuses: lower(&self.statuses),
            sources: lower(&self.sources),
        }
    }
}

fn build_person_query(st: &AppState, f: &RegFilterReq, limit: i64, offset: i64) -> PersonQuery {
    let labels = DisplayLabels::load(st);
    let sort_raw = f.sort.trim().to_lowercase();
    let sort = match sort_raw.as_str() {
        "code" | "pib" | "category" | "position" | "organization" | "country" | "first_seen" | "last_checked" | "status" | "source" => sort_raw,
        _ => String::new(),
    };
    let desc = matches!(f.dir.trim().to_lowercase().as_str(), "desc" | "-1" | "descending");
    PersonQuery {
        q: f.q.clone(),
        category: f.category.trim().to_lowercase(),
        status: f.status.trim().to_lowercase(),
        source: f.source.trim().to_string(),
        date_days: f.date_days(),
        sort,
        desc,
        limit,
        offset,
        now: now_ms() as i64,
        labels: labels.person_labels(),
    }
}

/// Formats a millisecond timestamp as a short local date (`dd.mm.yyyy` for uk,
/// `dd/mm/yyyy` for en), mirroring the table renderer in the UI.
fn fmt_date_ms(ms: i64, lang_en: bool, tz_offset_min: i64) -> String {
    if ms <= 0 {
        return String::new();
    }
    let local = ms - tz_offset_min * 60_000;
    let days = local.div_euclid(86_400_000);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mo <= 2 { y + 1 } else { y };
    if lang_en {
        format!("{d:02}/{mo:02}/{y:04}")
    } else {
        format!("{d:02}.{mo:02}.{y:04}")
    }
}

/// Builds the export table for a scope: `all` = every record matching the
/// filter, `selected` = matching records filtered by `ids` (`select_all`
/// means "every matching record except `ids`"). The table is always Ukrainian
/// regardless of the UI language (headers, categories, statuses, sources,
/// `dd.mm.yyyy` dates). Positions and related persons are split into dynamic
/// columns: `Пов’язана особа 1…M` (full lines) and `Посада 1…N` (active
/// first, then archived).
fn build_export_table(
    st: &AppState,
    f: &RegFilterReq,
    scope: &str,
    select_all: bool,
    ids: &[i64],
) -> Result<(Vec<String>, Vec<Vec<String>>), ApiError> {
    let pq = build_person_query(st, f, 0, 0);
    let (mut persons, _, _) = st.db.query_persons(&pq).map_err(ApiError::internal)?;
    if scope == "selected" {
        let set: HashSet<i64> = ids.iter().copied().collect();
        if select_all {
            persons.retain(|p| !set.contains(&p.id));
        } else {
            persons.retain(|p| set.contains(&p.id));
        }
    }
    if persons.len() > MAX_EXPORT_ROWS {
        return Err(ApiError::bad("invalid_input", format!("Забагато рядків для експорту (максимум {MAX_EXPORT_ROWS})")));
    }
    let dl = DisplayLabels::load_uk(st);
    let tz = f.tz.unwrap_or(0);
    let (positions, relations) = st.db.export_lists().map_err(ApiError::internal)?;
    let max_rel = persons.iter().map(|p| relations.get(&p.id).map(Vec::len).unwrap_or(0)).max().unwrap_or(0);
    let max_pos = persons.iter().map(|p| positions.get(&p.id).map(Vec::len).unwrap_or(0)).max().unwrap_or(0);

    let mut cols: Vec<String> = Vec::with_capacity(3 + max_rel + max_pos + 6);
    cols.push("Код".to_string());
    cols.push("ПІБ".to_string());
    cols.push("Категорія".to_string());
    for i in 1..=max_rel {
        cols.push(format!("Пов’язана особа {i}"));
    }
    for i in 1..=max_pos {
        cols.push(format!("Посада {i}"));
    }
    for c in ["Організація", "Країна", "Дата виявлення", "Дата оновлення", "Статус", "Джерело"] {
        cols.push(c.to_string());
    }
    let ncols = cols.len();
    let rows: Vec<Vec<String>> = persons
        .iter()
        .map(|p| {
            let mut r: Vec<String> = Vec::with_capacity(ncols);
            r.push(p.code.clone());
            r.push(p.pib.clone());
            r.push(dl.cat(&p.category).to_string());
            let rels = relations.get(&p.id).map(Vec::as_slice).unwrap_or(&[]);
            for i in 0..max_rel {
                r.push(rels.get(i).cloned().unwrap_or_default());
            }
            let pos = positions.get(&p.id).map(Vec::as_slice).unwrap_or(&[]);
            for i in 0..max_pos {
                r.push(pos.get(i).cloned().unwrap_or_default());
            }
            r.push(p.organization.clone());
            r.push(p.country.clone());
            r.push(fmt_date_ms(p.first_seen, false, tz));
            r.push(fmt_date_ms(p.last_checked, false, tz));
            r.push(dl.status(&p.status).to_string());
            r.push(dl.source(&p.source_id).to_string());
            debug_assert_eq!(r.len(), ncols);
            r
        })
        .collect();
    Ok((cols, rows))
}

async fn registry_list(State(st): State<Arc<AppState>>, Query(params): Query<HashMap<String, String>>) -> ApiResult {
    let f = RegFilterReq {
        q: params.get("q").cloned().unwrap_or_default(),
        category: params.get("category").cloned().unwrap_or_default(),
        status: params.get("status").cloned().unwrap_or_default(),
        source: params.get("source").cloned().unwrap_or_default(),
        date: params.get("date").cloned().unwrap_or_default(),
        sort: params.get("sort").cloned().unwrap_or_default(),
        dir: params.get("dir").cloned().unwrap_or_default(),
        tz: params.get("tz").and_then(|v| v.parse::<i64>().ok()),
    };
    let size = params
        .get("size")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(REG_DEFAULT_PAGE_SIZE)
        .clamp(1, REG_MAX_PAGE_SIZE);
    let page_req = params.get("page").and_then(|v| v.parse::<i64>().ok()).unwrap_or(1).max(1);
    let filtered = f.has_filters();
    let pq = build_person_query(&st, &f, size, (page_req - 1) * size);
    let (persons, total, page) = st.db.query_persons(&pq).map_err(ApiError::internal)?;
    let stats = st.db.registry_stats(today_start_ms()).map_err(ApiError::internal)?;
    let sources = source_infos(&st);
    let sync = st.sync.latest_view();
    let sync_active = st.sync.active().is_some();
    Ok(Json(json!({
        "ok": true,
        "persons": persons,
        "total": total,
        "page": page,
        "size": size,
        "filtered": filtered,
        "stats": stats,
        "sources": sources,
        "sync": sync,
        "sync_active": sync_active,
        "seed_available": st.seed_available(),
    })))
}

#[derive(Deserialize)]
struct RowsReq {
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    select_all: bool,
    #[serde(default)]
    ids: Vec<i64>,
    #[serde(default)]
    filter: RegFilterReq,
}

/// Builds the export table (labels + rows) for the current filter/scope without
/// writing a file; used by clipboard copy and printing.
async fn registry_rows(State(st): State<Arc<AppState>>, payload: Result<Json<RowsReq>, JsonRejection>) -> ApiResult {
    let req = read_json(payload)?;
    let scope = if req.scope.as_deref() == Some("selected") { "selected" } else { "all" };
    let (labels, rows) = build_export_table(&st, &req.filter, scope, req.select_all, &req.ids)?;
    let total = rows.len();
    Ok(Json(json!({
        "ok": true,
        "labels": labels,
        "rows": rows,
        "total": total,
        "columns": labels.len(),
    })))
}

/// Lightweight export preview: the real row and dynamic column counts for the
/// current filter/scope (split positions / related persons change the width).
async fn registry_export_meta(State(st): State<Arc<AppState>>, payload: Result<Json<RowsReq>, JsonRejection>) -> ApiResult {
    let req = read_json(payload)?;
    let scope = if req.scope.as_deref() == Some("selected") { "selected" } else { "all" };
    let (labels, rows) = build_export_table(&st, &req.filter, scope, req.select_all, &req.ids)?;
    Ok(Json(json!({
        "ok": true,
        "labels": labels,
        "columns": labels.len(),
        "rows": rows.len(),
    })))
}

async fn registry_person(State(st): State<Arc<AppState>>, Path(id): Path<String>) -> ApiResult {
    let Some(id) = parse_id(&id) else {
        return Err(ApiError::not_found("Запис реєстру не знайдено"));
    };
    match st.db.get_person_card(id).map_err(ApiError::internal)? {
        Some(card) => Ok(Json(json!({ "ok": true, "person": card }))),
        None => Err(ApiError::not_found("Запис реєстру не знайдено")),
    }
}

#[derive(Deserialize)]
struct SyncReq {
    #[serde(default)]
    source_ids: Option<Vec<String>>,
    #[serde(default)]
    trigger: Option<String>,
}

async fn start_sync_handler(State(st): State<Arc<AppState>>, payload: Result<Json<SyncReq>, JsonRejection>) -> ApiResult {
    let req = read_json(payload)?;
    let trigger = req.trigger.as_deref().unwrap_or("manual");
    let (job, started) = start_sync(&st, req.source_ids, trigger)?;
    Ok(Json(json!({ "ok": true, "job": job, "started": started })))
}

async fn sync_status(State(st): State<Arc<AppState>>) -> ApiResult {
    let job = st.sync.latest_view();
    let active = st.sync.active().is_some();
    let last_sync_at = st.db.last_sync_at();
    Ok(Json(json!({ "ok": true, "job": job, "active": active, "last_sync_at": last_sync_at })))
}

async fn sync_job(State(st): State<Arc<AppState>>, Path(job): Path<String>) -> ApiResult {
    match st.sync.get(&job) {
        Some(view) => Ok(Json(json!({ "ok": true, "job": view }))),
        None => Err(ApiError::not_found("Завдання синхронізації не знайдено (можливо, воно вже завершилось)")),
    }
}

#[derive(Deserialize)]
struct UrlReq {
    #[serde(default)]
    url: String,
}

async fn registry_url(State(st): State<Arc<AppState>>, payload: Result<Json<UrlReq>, JsonRejection>) -> ApiResult {
    let req = read_json(payload)?;
    let raw = req.url.trim();
    if raw.is_empty() {
        return Err(ApiError::bad("invalid_input", "Вставте URL сторінки"));
    }
    if !looks_like_url(raw) {
        return Err(ApiError::bad("invalid_input", "Введене значення не схоже на URL сторінки"));
    }
    let normalized = normalize_url(raw)
        .map_err(|e| ApiError::bad("invalid_input", format!("Некоректний URL: {e}")))?
        .to_string();
    let resolved = {
        let reg = st.registry.read().unwrap();
        resolve(&reg, &normalized, None)?
    };
    match resolved {
        Resolved::Url { url, matched: Some(c) } => Ok(Json(json!({
            "ok": true,
            "matched": {
                "id": c.source_id,
                "name": c.name,
                "name_en": c.name_en,
                "kind": c.kind,
                "url": c.target_url,
                "via": c.via,
            },
            "url": url,
            "metadata": null,
        }))),
        Resolved::Url { url, matched: None } => {
            let metadata = extract_generic(&st.fetcher, &url, false).await?;
            Ok(Json(json!({
                "ok": true,
                "matched": null,
                "url": url,
                "metadata": metadata,
            })))
        }
        _ => Err(ApiError::bad("invalid_input", "Введене значення не схоже на URL сторінки")),
    }
}

async fn backups_list(State(st): State<Arc<AppState>>) -> ApiResult {
    let backups = st.db.backups_list();
    Ok(Json(json!({
        "ok": true,
        "backups": backups,
        "dir": st.db.backups_dir().display().to_string(),
        "db_path": st.db.db_path().display().to_string(),
        "db_size": st.db.db_size(),
    })))
}

async fn backups_create(State(st): State<Arc<AppState>>) -> ApiResult {
    let backup = st.db.create_backup_now().map_err(ApiError::internal)?;
    let backups = st.db.backups_list();
    Ok(Json(json!({ "ok": true, "backup": backup, "backups": backups })))
}

#[derive(Deserialize, Default)]
struct HistoryQuery {
    #[serde(default)]
    action: Option<String>,
    #[serde(default)]
    q: Option<String>,
    #[serde(default)]
    person_id: Option<i64>,
    #[serde(default)]
    limit: Option<i64>,
    #[serde(default)]
    offset: Option<i64>,
}

async fn registry_history(State(st): State<Arc<AppState>>, Query(q): Query<HistoryQuery>) -> ApiResult {
    let limit = q.limit.unwrap_or(100).clamp(1, 500);
    let offset = q.offset.unwrap_or(0).max(0);
    let filter = ChangeFilter {
        action: q.action.unwrap_or_default().trim().to_string(),
        q: q.q.unwrap_or_default().trim().to_string(),
        person_id: q.person_id.filter(|id| *id > 0),
        limit,
        offset,
    };
    let (changes, total) = st.db.changes_page(&filter).map_err(ApiError::internal)?;
    Ok(Json(json!({
        "ok": true,
        "changes": changes,
        "total": total,
        "limit": limit,
        "offset": offset,
    })))
}

#[derive(Deserialize, Default)]
struct RunsQuery {
    #[serde(default)]
    limit: Option<i64>,
    #[serde(default)]
    offset: Option<i64>,
}

async fn runs_list(State(st): State<Arc<AppState>>, Query(q): Query<RunsQuery>) -> ApiResult {
    let limit = q.limit.unwrap_or(30).clamp(1, 200);
    let offset = q.offset.unwrap_or(0).max(0);
    let (runs, total) = st.db.list_runs(limit, offset).map_err(ApiError::internal)?;
    Ok(Json(json!({
        "ok": true,
        "runs": runs,
        "total": total,
        "limit": limit,
        "offset": offset,
    })))
}

async fn runs_get(State(st): State<Arc<AppState>>, Path(id): Path<String>) -> ApiResult {
    let Some(id) = parse_id(&id) else {
        return Err(ApiError::not_found("Запуск синхронізації не знайдено"));
    };
    match st.db.get_run(id).map_err(ApiError::internal)? {
        Some(run) => Ok(Json(json!({ "ok": true, "run": run }))),
        None => Err(ApiError::not_found("Запуск синхронізації не знайдено")),
    }
}

// ---------------------------------------------------------------------------
// Related persons / companies

async fn related_list(State(st): State<Arc<AppState>>) -> ApiResult {
    let related = st.db.list_related().map_err(ApiError::internal)?;
    Ok(Json(json!({ "ok": true, "related": related })))
}

fn prepare_related(st: &AppState, raw: RelatedInput) -> Result<RelatedInput, ApiError> {
    let input = raw.cleaned();
    input.validate().map_err(|e| ApiError::bad("invalid_input", e))?;
    if let Some(pid) = input.person_id {
        match st.db.person_exists(pid) {
            Ok(true) => {}
            Ok(false) => return Err(ApiError::bad("invalid_input", "Пов’язаний запис ПЕП не знайдено в реєстрі")),
            Err(e) => return Err(ApiError::internal(e)),
        }
    }
    Ok(input)
}

async fn related_create(State(st): State<Arc<AppState>>, payload: Result<Json<RelatedInput>, JsonRejection>) -> ApiResult {
    let raw = read_json(payload)?;
    let input = prepare_related(&st, raw)?;
    let item = st.db.create_related(&input, now_ms() as i64).map_err(ApiError::internal)?;
    Ok(Json(json!({ "ok": true, "item": item })))
}

async fn related_update(State(st): State<Arc<AppState>>, Path(id): Path<String>, payload: Result<Json<RelatedInput>, JsonRejection>) -> ApiResult {
    let Some(id) = parse_id(&id) else {
        return Err(ApiError::not_found("Запис не знайдено"));
    };
    let raw = read_json(payload)?;
    let input = prepare_related(&st, raw)?;
    match st.db.update_related(id, &input, now_ms() as i64).map_err(ApiError::internal)? {
        Some(item) => Ok(Json(json!({ "ok": true, "item": item }))),
        None => Err(ApiError::not_found("Запис не знайдено")),
    }
}

async fn related_delete(State(st): State<Arc<AppState>>, Path(id): Path<String>) -> ApiResult {
    let Some(id) = parse_id(&id) else {
        return Err(ApiError::not_found("Запис не знайдено"));
    };
    match st.db.delete_related(id).map_err(ApiError::internal)? {
        true => Ok(Json(json!({ "ok": true, "deleted": true }))),
        false => Err(ApiError::not_found("Запис не знайдено")),
    }
}

// ---------------------------------------------------------------------------
// Sources

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 60 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn is_builtin_id(st: &AppState, id: &str) -> bool {
    st.builtin.iter().any(|(bid, _)| *bid == id)
}

fn custom_path(st: &AppState, id: &str) -> PathBuf {
    custom_dir(&st.data_dir).join(format!("{id}.toml"))
}

/// Returns the TOML text of a source: custom file if it exists (even when it
/// overrides a builtin), otherwise the embedded builtin text.
fn source_toml(st: &AppState, id: &str) -> Option<String> {
    let p = custom_path(st, id);
    if p.exists() {
        if let Ok(t) = std::fs::read_to_string(&p) {
            return Some(t);
        }
    }
    st.builtin.iter().find(|(bid, _)| *bid == id).map(|(_, t)| t.to_string())
}

async fn list_sources(State(st): State<Arc<AppState>>) -> Json<Value> {
    let (summaries, errors) = {
        let reg = st.registry.read().unwrap();
        (reg.summaries(), reg.errors.clone())
    };
    let mut sources: Vec<Value> = summaries.into_iter().filter_map(|s| serde_json::to_value(s).ok()).collect();
    sources.push(snapshot_source_json(&st));
    Json(json!({ "ok": true, "sources": sources, "errors": errors }))
}

/// The snapshot source is read-only: it cannot be edited, toggled, duplicated
/// or deleted, only replaced with a new XML file.
fn reject_snapshot_id(id: &str) -> Result<(), ApiError> {
    if id == SNAPSHOT_SOURCE_ID {
        return Err(ApiError::bad(
            "snapshot_readonly",
            "Знімок НАЗК доступний лише для читання — його можна лише замінити новим XML-файлом",
        ));
    }
    Ok(())
}

/// `POST /api/sources/nazk-shortpep/import` — raw XML body (up to 128 MB).
/// Parses the NACP snapshot, applies it to the registry and returns a summary.
async fn import_snapshot(State(st): State<Arc<AppState>>, Path(id): Path<String>, body: Body) -> ApiResult {
    if id != SNAPSHOT_SOURCE_ID {
        return Err(ApiError::bad("snapshot_only", "Імпорт XML підтримується лише для знімка НАЗК"));
    }
    if st.sync.active().is_some() {
        return Err(ApiError { status: StatusCode::CONFLICT, err: AppError::new("sync_busy", "Зачекайте завершення синхронізації джерел") });
    }
    if st.importing.swap(true, Ordering::SeqCst) {
        return Err(ApiError { status: StatusCode::CONFLICT, err: AppError::new("import_busy", "Імпорт знімка вже виконується") });
    }
    let bytes = match axum::body::to_bytes(body, SNAPSHOT_MAX_BYTES).await {
        Ok(b) => b,
        Err(e) => {
            st.importing.store(false, Ordering::SeqCst);
            return Err(ApiError::bad(
                "invalid_input",
                format!("Не вдалося прочитати файл (максимум {} МБ): {e}", SNAPSHOT_MAX_BYTES / (1024 * 1024)),
            ));
        }
    };
    let st2 = st.clone();
    let started = now_ms() as i64;
    let result = tokio::task::spawn_blocking(move || import_snapshot_bytes(&st2.db, &bytes, started)).await;
    st.importing.store(false, Ordering::SeqCst);
    match result {
        Ok(Ok(summary)) => Ok(Json(json!({ "ok": true, "summary": summary }))),
        Ok(Err(e)) => Err(ApiError::bad("snapshot_import_failed", e)),
        Err(e) => Err(ApiError::internal(format!("Помилка виконання імпорту: {e}"))),
    }
}

async fn get_source(State(st): State<Arc<AppState>>, Path(id): Path<String>) -> ApiResult {
    if !valid_id(&id) {
        return Err(ApiError::bad("invalid_input", "Некоректний id джерела"));
    }
    reject_snapshot_id(&id)?;
    let sum = st.registry.read().unwrap().get(&id).map(|d| d.summary());
    let text = source_toml(&st, &id);
    match (sum, text) {
        (Some(s), Some(toml_text)) => {
            let overridden = custom_path(&st, &id).exists() && is_builtin_id(&st, &id);
            Ok(Json(json!({ "ok": true, "source": s, "toml": toml_text, "overridden": overridden })))
        }
        _ => Err(ApiError::not_found("Джерело не знайдено")),
    }
}

#[derive(Deserialize)]
struct TomlReq {
    #[serde(default)]
    toml: String,
}

async fn parse_source(payload: Result<Json<TomlReq>, JsonRejection>) -> ApiResult {
    let req = read_json(payload)?;
    match parse_def(&req.toml) {
        Ok(def) => Ok(Json(json!({ "ok": true, "source": def.summary(), "normalized": def.to_toml() }))),
        Err(e) => Err(ApiError::bad("source_invalid", e)),
    }
}

async fn put_source(
    State(st): State<Arc<AppState>>,
    Path(id): Path<String>,
    payload: Result<Json<TomlReq>, JsonRejection>,
) -> ApiResult {
    let req = read_json(payload)?;
    if !valid_id(&id) {
        return Err(ApiError::bad("invalid_input", "Некоректний id джерела"));
    }
    reject_snapshot_id(&id)?;
    let def = parse_def(&req.toml).map_err(|e| ApiError::bad("source_invalid", e))?;
    if def.id != id {
        return Err(ApiError::bad(
            "source_invalid",
            format!("id у TOML («{}») не збігається з id джерела («{id}»)", def.id),
        ));
    }
    write_custom(&st.data_dir, &req.toml).map_err(|e| ApiError::bad("source_invalid", e))?;
    st.reload_registry();
    let sum = st.registry.read().unwrap().get(&id).map(|d| d.summary());
    match sum {
        Some(s) => Ok(Json(json!({ "ok": true, "source": s }))),
        None => {
            let errs = st.registry.read().unwrap().errors.clone();
            Err(ApiError::bad("source_invalid", format!("Джерело збережено, але не завантажилось: {}", errs.join("; "))))
        }
    }
}

async fn delete_source(State(st): State<Arc<AppState>>, Path(id): Path<String>) -> ApiResult {
    if !valid_id(&id) {
        return Err(ApiError::bad("invalid_input", "Некоректний id джерела"));
    }
    reject_snapshot_id(&id)?;
    let was_builtin = is_builtin_id(&st, &id);
    match delete_custom(&st.data_dir, &id).map_err(ApiError::internal)? {
        true => {
            st.reload_registry();
            if st.registry.read().unwrap().get(&id).is_none() {
                st.reload_registry();
            }
            Ok(Json(json!({ "ok": true, "deleted": true, "reverted_to_builtin": was_builtin })))
        }
        false => {
            if was_builtin {
                Err(ApiError::bad(
                    "builtin_source",
                    "Вбудоване джерело не можна видалити — його можна лише вимкнути",
                ))
            } else {
                Err(ApiError::not_found("Джерело не знайдено"))
            }
        }
    }
}

async fn toggle_source(State(st): State<Arc<AppState>>, Path(id): Path<String>) -> ApiResult {
    if !valid_id(&id) {
        return Err(ApiError::bad("invalid_input", "Некоректний id джерела"));
    }
    reject_snapshot_id(&id)?;
    let text = source_toml(&st, &id).ok_or_else(|| ApiError::not_found("Джерело не знайдено"))?;
    let mut def = parse_def(&text).map_err(|e| ApiError::bad("source_invalid", e))?;
    def.enabled = !def.enabled;
    let out = def.to_toml();
    write_custom(&st.data_dir, &out).map_err(|e| ApiError::bad("source_invalid", e))?;
    st.reload_registry();
    let sum = st.registry.read().unwrap().get(&id).map(|d| d.summary());
    Ok(Json(json!({ "ok": true, "source": sum })))
}

async fn duplicate_source(State(st): State<Arc<AppState>>, Path(id): Path<String>) -> ApiResult {
    if !valid_id(&id) {
        return Err(ApiError::bad("invalid_input", "Некоректний id джерела"));
    }
    reject_snapshot_id(&id)?;
    let mut def = {
        let reg = st.registry.read().unwrap();
        reg.get(&id).cloned().ok_or_else(|| ApiError::not_found("Джерело не знайдено"))?
    };
    let base = format!("{id}-copy");
    let mut candidate = base.clone();
    let mut n = 2;
    while custom_path(&st, &candidate).exists() || is_builtin_id(&st, &candidate) {
        candidate = format!("{base}{n}");
        n += 1;
        if n > 500 {
            return Err(ApiError::bad("source_invalid", "Не вдалося підібрати унікальний id"));
        }
    }
    def.id = candidate.clone();
    def.name = format!("{} (копія)", def.name);
    if let Some(en) = &def.name_en {
        def.name_en = Some(format!("{en} (copy)"));
    }
    def.enabled = true;
    let out = def.to_toml();
    write_custom(&st.data_dir, &out).map_err(|e| ApiError::bad("source_invalid", e))?;
    st.reload_registry();
    let sum = st.registry.read().unwrap().get(&candidate).map(|d| d.summary());
    Ok(Json(json!({ "ok": true, "source": sum })))
}

#[derive(Deserialize)]
struct TestReq {
    #[serde(default)]
    toml: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    refresh: bool,
    #[serde(default)]
    source_id: Option<String>,
}

async fn test_source(State(st): State<Arc<AppState>>, payload: Result<Json<TestReq>, JsonRejection>) -> ApiResult {
    let req = read_json(payload)?;
    let text = if !req.toml.trim().is_empty() {
        req.toml.clone()
    } else if let Some(sid) = req.source_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        source_toml(&st, sid).ok_or_else(|| ApiError::not_found("Джерело не знайдено"))?
    } else {
        return Err(ApiError::bad("invalid_input", "Немає TOML джерела для перевірки"));
    };
    let def = parse_def(&text).map_err(|e| ApiError::bad("source_invalid", e))?;

    let raw_url = req.url.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let url = match raw_url {
        Some(u) if looks_like_url(u) => normalize_url(u).map_err(|e| ApiError::bad("invalid_input", format!("Некоректний URL: {e}")))?.to_string(),
        Some(q) => match &def.search_url {
            Some(t) => build_search_url(t, q),
            None => {
                return Err(ApiError::bad(
                    "invalid_input",
                    "Введене значення не схоже на URL, а джерело не має search_url",
                ))
            }
        },
        None => def.url.clone().ok_or_else(|| ApiError::bad("invalid_input", "Вкажіть URL для перевірки"))?,
    };

    let was_cached = !req.refresh && st.fetcher.cached(&url).is_some();
    let started = now_ms();
    let out = extract_with_source(&def, &st.fetcher, &url, &st.data_dir, req.refresh, None).await?;
    let duration = now_ms().saturating_sub(started);
    let total = out.rows.len();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for col in &out.columns {
        let filled = out
            .rows
            .iter()
            .filter(|r| r.cells.get(&col.key).map(|v| !v.trim().is_empty()).unwrap_or(false))
            .count();
        counts.insert(col.key.clone(), filled);
    }
    let preview: Vec<_> = out.rows.iter().take(TEST_PREVIEW_ROWS).cloned().collect();
    let columns: Vec<Column> = out.columns.clone();
    let field_counts: Vec<Value> = columns
        .iter()
        .map(|c| json!({ "key": c.key, "label": c.label, "filled": counts.get(&c.key).copied().unwrap_or(0), "total": total }))
        .collect();
    let now = now_ms();
    Ok(Json(json!({
        "ok": true,
        "source": def.summary(),
        "url": out.final_url,
        "pages": out.pages,
        "rows_total": total,
        "rows_preview": preview,
        "columns": columns,
        "field_counts": field_counts,
        "warnings": out.warnings,
        "from_cache": was_cached,
        "duration_ms": duration,
        "fetched_at": now,
    })))
}

// ---------------------------------------------------------------------------
// Settings

async fn get_settings(State(st): State<Arc<AppState>>) -> Json<Value> {
    let s = st.settings.read().unwrap().clone();
    Json(json!({ "ok": true, "settings": s }))
}

async fn put_settings(State(st): State<Arc<AppState>>, payload: Result<Json<Settings>, JsonRejection>) -> ApiResult {
    let mut s = read_json(payload)?;
    s.lang = s.lang.trim().to_lowercase();
    s.theme = s.theme.trim().to_lowercase();
    s.default_format = s.default_format.trim().to_lowercase();
    s.skipped_version = s.skipped_version.trim().trim_start_matches(['v', 'V']).to_string();
    if s.skipped_version.chars().count() > 32 {
        s.skipped_version.truncate(32);
    }
    if s.csv_sep == "\\t" || s.csv_sep == "tab" || s.csv_sep == "TAB" {
        s.csv_sep = "\t".into();
    }
    if !matches!(s.lang.as_str(), "uk" | "en") {
        return Err(ApiError::bad("invalid_input", "lang: лише «uk» або «en»"));
    }
    if !matches!(s.theme.as_str(), "system" | "light" | "dark") {
        return Err(ApiError::bad("invalid_input", "theme: system, light або dark"));
    }
    if !matches!(s.default_format.as_str(), "xlsx" | "csv" | "json" | "txt" | "xml") {
        return Err(ApiError::bad("invalid_input", "default_format: xlsx, csv, json, txt або xml"));
    }
    if !matches!(s.csv_sep.as_str(), ";" | "," | "\t" | "|") {
        return Err(ApiError::bad("invalid_input", "csv_sep: один із символів ; , | або табуляція"));
    }
    if !(1..=168).contains(&s.sync_interval_hours) {
        return Err(ApiError::bad("invalid_input", "sync_interval_hours: від 1 до 168 годин"));
    }
    st.save_settings(&s).map_err(|e| ApiError::internal(format!("Не вдалося зберегти налаштування: {e}")))?;
    Ok(Json(json!({ "ok": true, "settings": s })))
}

// ---------------------------------------------------------------------------
// Export

fn utc_stamp(ms: u64) -> String {
    let secs = ms / 1000;
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mo <= 2 { y + 1 } else { y };
    format!("{y:04}-{mo:02}-{d:02}-{h:02}{m:02}{s:02}")
}

fn sanitize_base(name: &str) -> String {
    let mut out = String::new();
    for ch in name.trim().chars() {
        if out.chars().count() >= 40 {
            break;
        }
        if ch.is_alphanumeric() || ch == '_' {
            out.push(ch);
        } else if ch == '-' || ch.is_whitespace() || ch == '.' || ch == '/' || ch == ':' || ch == ',' {
            if !out.ends_with('-') {
                out.push('-');
            }
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "export".into()
    } else {
        trimmed
    }
}

fn pct_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        let c = *b as char;
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~') {
            out.push(c);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn valid_export_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 200
        && !name.contains("..")
        && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' '))
}

#[derive(Deserialize)]
struct ExportReq {
    format: String,
    #[serde(default)]
    sep: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    select_all: bool,
    #[serde(default)]
    ids: Vec<i64>,
    #[serde(default)]
    filter: RegFilterReq,
}

async fn do_export(State(st): State<Arc<AppState>>, payload: Result<Json<ExportReq>, JsonRejection>) -> ApiResult {
    let req = read_json(payload)?;
    let format = req.format.trim().to_lowercase();
    if !matches!(format.as_str(), "csv" | "xlsx" | "json" | "txt" | "xml") {
        return Err(ApiError::bad("invalid_input", "Формат: csv, xlsx, json, txt або xml"));
    }
    let scope = if req.scope.as_deref() == Some("selected") { "selected" } else { "all" };
    let (labels, rows) = build_export_table(&st, &req.filter, scope, req.select_all, &req.ids)?;
    if labels.is_empty() {
        return Err(ApiError::bad("invalid_input", "Немає колонок для експорту"));
    }
    if rows.is_empty() {
        return Err(ApiError::bad("invalid_input", "Немає записів для експорту"));
    }
    let ncols = labels.len();
    let table = Table { labels: &labels, rows: &rows };
    let bytes: Vec<u8> = match format.as_str() {
        "csv" => {
            let sep = req
                .sep
                .as_deref()
                .and_then(|s| s.chars().next())
                .filter(|c| matches!(c, ';' | ',' | '\t' | '|'))
                .unwrap_or(';');
            avgd_export::to_csv(&table, sep)
        }
        "txt" => avgd_export::to_txt(&table),
        "json" => avgd_export::to_json(&table),
        "xml" => avgd_export::to_xml(&table),
        _ => avgd_export::to_xlsx(&table).map_err(|e| ApiError::internal(format!("Помилка XLSX: {e}")))?,
    };

    let now = now_ms();
    let base_hint = req
        .name
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "export".into());
    let base = sanitize_base(&base_hint);
    let stamp = utc_stamp(now);
    let dir = st.exports_dir();
    std::fs::create_dir_all(&dir).map_err(|e| ApiError::internal(format!("Не вдалося створити теку експортів: {e}")))?;
    let mut filename = format!("avgd-{stamp}-{base}.{format}");
    let mut n = 2;
    while dir.join(&filename).exists() {
        filename = format!("avgd-{stamp}-{base}-{n}.{format}");
        n += 1;
        if n > 999 {
            return Err(ApiError::internal("Не вдалося підібрати ім'я файлу"));
        }
    }
    let path = dir.join(&filename);
    std::fs::write(&path, &bytes).map_err(|e| ApiError::internal(format!("Не вдалося записати файл: {e}")))?;

    Ok(Json(json!({
        "ok": true,
        "filename": filename,
        "path": path.display().to_string(),
        "url": format!("/api/exports/{}", pct_encode(&filename)),
        "bytes": bytes.len(),
        "format": format,
        "rows": rows.len(),
        "columns": ncols,
        "created_at": now,
    })))
}

async fn list_exports(State(st): State<Arc<AppState>>) -> Json<Value> {
    let dir = st.exports_dir();
    let mut items: Vec<Value> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            let Some(name) = p.file_name().and_then(|s| s.to_str()).map(|s| s.to_string()) else { continue };
            if !valid_export_name(&name) {
                continue;
            }
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
            if !matches!(ext.as_str(), "csv" | "xlsx" | "json" | "txt" | "xml") {
                continue;
            }
            let meta = match e.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            let modified = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            items.push(json!({
                "name": name,
                "format": ext,
                "bytes": meta.len(),
                "modified": modified,
                "url": format!("/api/exports/{}", pct_encode(&name)),
            }));
        }
    }
    items.sort_by(|a, b| b["modified"].as_u64().unwrap_or(0).cmp(&a["modified"].as_u64().unwrap_or(0)));
    items.truncate(50);
    Json(json!({ "ok": true, "exports": items, "dir": dir.display().to_string() }))
}

async fn download_export(State(st): State<Arc<AppState>>, Path(name): Path<String>) -> Result<Response, ApiError> {
    if !valid_export_name(&name) {
        return Err(ApiError::bad("invalid_input", "Некоректне ім'я файлу"));
    }
    let path = st.exports_dir().join(&name);
    let bytes = std::fs::read(&path).map_err(|_| ApiError::not_found("Файл експорту не знайдено"))?;
    let ext = std::path::Path::new(&name).extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
    let ct = match ext.as_str() {
        "csv" => "text/csv; charset=utf-8",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "json" => "application/json; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "xml" => "application/xml; charset=utf-8",
        _ => "application/octet-stream",
    };
    let cd = format!("attachment; filename=\"avgd-export.{ext}\"; filename*=UTF-8''{}", pct_encode(&name));
    let mut resp = Response::new(axum::body::Body::from(bytes));
    *resp.status_mut() = StatusCode::OK;
    let h = resp.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_str(ct).unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")));
    h.insert(header::CONTENT_DISPOSITION, HeaderValue::from_str(&cd).unwrap_or_else(|_| HeaderValue::from_static("attachment")));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    Ok(resp)
}

#[derive(Deserialize)]
struct RevealReq {
    #[serde(default)]
    name: Option<String>,
}

fn reveal_in_explorer(path: &std::path::Path, select: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = std::process::Command::new("explorer.exe");
        if select {
            cmd.arg(format!("/select,{}", path.display()));
        } else {
            cmd.arg(path);
        }
        cmd.spawn().map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let mut cmd = std::process::Command::new("open");
        if select {
            cmd.arg("-R").arg(path);
        } else {
            cmd.arg(path);
        }
        cmd.spawn().map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let target = if select { path.parent().unwrap_or(path) } else { path };
        std::process::Command::new("xdg-open").arg(target).spawn().map_err(|e| e.to_string())?;
        Ok(())
    }
}

async fn reveal_export(State(st): State<Arc<AppState>>, payload: Result<Json<RevealReq>, JsonRejection>) -> ApiResult {
    let req = read_json(payload)?;
    match req.name.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(name) => {
            if !valid_export_name(name) {
                return Err(ApiError::bad("invalid_input", "Некоректне ім'я файлу"));
            }
            let path = st.exports_dir().join(name);
            if !path.exists() {
                return Err(ApiError::not_found("Файл експорту не знайдено"));
            }
            reveal_in_explorer(&path, true).map_err(ApiError::internal)?;
        }
        None => {
            let dir = st.exports_dir();
            std::fs::create_dir_all(&dir).ok();
            reveal_in_explorer(&dir, false).map_err(ApiError::internal)?;
        }
    }
    Ok(Json(json!({ "ok": true })))
}

// ---------------------------------------------------------------------------
// Seed registry, diagnostics, folders, built-in updates

/// Loads the bundled NACP snapshot seed into an empty registry.
async fn registry_seed(State(st): State<Arc<AppState>>) -> ApiResult {
    if st.db.person_count().unwrap_or(0) > 0 {
        return Err(ApiError::bad(
            "registry_not_empty",
            "Реєстр уже містить записи — вбудований знімок не завантажується",
        ));
    }
    let Some(seed) = st.seed_path.clone() else {
        return Err(ApiError::bad("seed_missing", "Вбудовану базу-знімок не знайдено в установці"));
    };
    if !seed.exists() {
        return Err(ApiError::bad("seed_missing", "Файл вбудованої бази-знімка відсутній"));
    }
    let st2 = st.clone();
    let res = tokio::task::spawn_blocking(move || st2.db.load_seed(&seed)).await;
    match res {
        Ok(Ok(n)) => {
            crate::logging::info(format!("Завантажено вбудований знімок НАЗК: {n} записів"));
            Ok(Json(json!({ "ok": true, "persons": n })))
        }
        Ok(Err(e)) => Err(ApiError::bad("seed_failed", e)),
        Err(e) => Err(ApiError::internal(format!("Помилка завантаження вбудованого знімка: {e}"))),
    }
}

#[derive(Deserialize)]
struct OpenFolderReq {
    #[serde(default)]
    kind: String,
}

async fn open_folder(State(st): State<Arc<AppState>>, payload: Result<Json<OpenFolderReq>, JsonRejection>) -> ApiResult {
    let req = read_json(payload)?;
    let dir = match req.kind.trim() {
        "logs" => st.log_dir(),
        "registry" => st.data_dir.join("registry"),
        "backups" => st.db.backups_dir().to_path_buf(),
        "exports" => st.exports_dir(),
        _ => st.data_dir.clone(),
    };
    std::fs::create_dir_all(&dir).ok();
    reveal_in_explorer(&dir, false).map_err(ApiError::internal)?;
    Ok(Json(json!({ "ok": true, "dir": dir.display().to_string() })))
}

async fn diagnostics(State(st): State<Arc<AppState>>) -> ApiResult {
    let backups = st.db.backups_list();
    let last_backup = backups.first().map(|b| json!({ "name": b.name, "bytes": b.bytes, "created_at": b.created_at }));
    let seed_applied = std::fs::read_to_string(st.data_dir.join("registry").join("seed_applied.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok());
    Ok(Json(json!({
        "ok": true,
        "name": "AvgD",
        "version": env!("CARGO_PKG_VERSION"),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "data_dir": st.data_dir.display().to_string(),
        "db_path": st.db.db_path().display().to_string(),
        "db_size": st.db.db_size(),
        "schema_version": st.db.schema_version(),
        "persons": st.db.person_count().unwrap_or(0),
        "last_sync_at": st.db.last_sync_at(),
        "seed_available": st.seed_available(),
        "seed_path": st.seed_path.as_ref().map(|p| p.display().to_string()),
        "seed_applied": seed_applied,
        "seed_snapshot": st.db.meta_value("seed_snapshot"),
        "install_mode": update::detect_install_mode(),
        "portable": st.portable,
        "log_dir": st.log_dir().display().to_string(),
        "log_file": crate::logging::log_file(&st.data_dir).display().to_string(),
        "last_backup": last_backup,
        "backups_count": backups.len(),
        "update": st.update.status(),
    })))
}

async fn update_status(State(st): State<Arc<AppState>>) -> ApiResult {
    Ok(Json(json!({ "ok": true, "update": st.update.status() })))
}

async fn update_check(State(st): State<Arc<AppState>>) -> ApiResult {
    let info = st.update.check().await;
    let mut v = serde_json::to_value(&info).unwrap_or_default();
    let skipped = st.settings.read().unwrap().skipped_version.clone();
    if let Value::Object(ref mut m) = v {
        m.insert("skipped".into(), json!(!skipped.is_empty() && skipped == info.latest));
        m.insert("current".into(), json!(env!("CARGO_PKG_VERSION")));
    }
    Ok(Json(json!({ "ok": true, "update": v })))
}

async fn update_download(State(st): State<Arc<AppState>>) -> ApiResult {
    let mut info = st.update.status();
    if info.state == "downloaded" && !info.staged_path.is_empty() && std::path::Path::new(&info.staged_path).exists() {
        return Ok(Json(json!({ "ok": true, "update": info })));
    }
    if info.state != "available" {
        info = st.update.check().await;
    }
    if info.state != "available" {
        return Err(ApiError::bad(
            "no_update",
            if info.error.is_empty() { "Оновлення недоступне".to_string() } else { info.error.clone() },
        ));
    }
    match st.update.download(&st.data_dir).await {
        Ok(s) => Ok(Json(json!({ "ok": true, "update": s }))),
        Err(e) => Err(ApiError::bad("update_failed", e)),
    }
}

async fn update_apply(State(st): State<Arc<AppState>>) -> ApiResult {
    update::spawn_apply(&st).map_err(|e| ApiError::bad("update_failed", e))?;
    Ok(Json(json!({ "ok": true, "applying": true })))
}
