//! Registry synchronisation: maps extracted rows onto registry persons,
//! runs source snapshots against SQLite, tracks a single active job, and
//! schedules automatic refreshes while the app window is open.

use crate::registry::db::{collapse_ws, MappedRow, RegistryDb, RunTotals, SourceApply, SourceMeta};
use crate::state::{AppState, Settings};
use avgd_core::engine::{extract_with_source, ExtractOutcome};
use avgd_core::error::AppError;
use avgd_core::sources::SourceDef;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const PIB_KEYS: &[&str] = &["pib", "name", "full_name", "fullname", "fullname_uk", "піб", "фіо"];
const IPN_KEYS: &[&str] = &["ipn", "tax_id", "rnokpp", "inn", "tin", "іпн"];
const DOB_KEYS: &[&str] = &["dob", "birth_date", "birthdate", "date_of_birth", "народження", "дата_народження"];
const POSITION_KEYS: &[&str] = &["position", "posada", "title", "role", "job", "посада"];
const PROFILE_KEYS: &[&str] = &["profile", "profile_url", "url", "link", "профіль"];

fn now_ms() -> i64 {
    avgd_core::util::now_ms() as i64
}

fn pick(cells: &BTreeMap<String, String>, keys: &[&str]) -> String {
    for k in keys {
        if let Some(v) = cells.get(*k) {
            let t = v.trim();
            if !t.is_empty() {
                return t.to_string();
            }
        }
    }
    for (k, v) in cells {
        let low = k.trim().to_lowercase();
        if keys.iter().any(|want| *want == low) {
            let t = v.trim();
            if !t.is_empty() {
                return t.to_string();
            }
        }
    }
    String::new()
}

/// Converts an extraction outcome into registry rows using the well-known
/// field keys (`pib`, `ipn`, `dob`, `position`, `profile` + aliases).
pub fn map_rows(out: &ExtractOutcome) -> Vec<MappedRow> {
    out.rows
        .iter()
        .map(|r| MappedRow {
            pib: pick(&r.cells, PIB_KEYS),
            ipn: pick(&r.cells, IPN_KEYS),
            dob: pick(&r.cells, DOB_KEYS),
            position: pick(&r.cells, POSITION_KEYS),
            profile_url: pick(&r.cells, PROFILE_KEYS),
            ..Default::default()
        })
        .collect()
}

pub enum ApplyOutcome {
    Applied { apply: SourceApply, mapped: usize },
    Skipped { reason: String },
}

/// Decides whether an extraction outcome is trustworthy enough to be applied
/// to the registry. Empty results, partial fetches and rows without a name
/// never touch existing persons.
pub fn apply_extraction(
    db: &RegistryDb,
    source_id: &str,
    meta: &SourceMeta,
    out: &ExtractOutcome,
    run_id: i64,
    now: i64,
) -> Result<ApplyOutcome, String> {
    if out.rows.is_empty() {
        return Ok(ApplyOutcome::Skipped { reason: "Джерело не повернуло жодного запису — дані реєстру збережено".into() });
    }
    if let Some(w) = out.warnings.iter().find(|w| w.code == "page_error") {
        return Ok(ApplyOutcome::Skipped { reason: format!("Неповне завантаження сторінки: {} — дані реєстру збережено", w.message) });
    }
    let rows = map_rows(out);
    let mapped = rows.iter().filter(|r| !collapse_ws(&r.pib).is_empty()).count();
    if mapped == 0 {
        return Ok(ApplyOutcome::Skipped { reason: "У записах джерела немає жодного ПІБ — дані реєстру збережено".into() });
    }
    let apply = db.apply_source_snapshot(source_id, meta, &rows, run_id, now)?;
    Ok(ApplyOutcome::Applied { apply, mapped })
}

// ---------------------------------------------------------------------------
// Job state

#[derive(Serialize, Clone, Debug)]
pub struct SourceProgress {
    pub source_id: String,
    pub name: String,
    pub state: String, // "pending" | "running" | "done" | "error" | "skipped"
    pub rows: i64,
    pub pages: i64,
    pub new_count: i64,
    pub updated_count: i64,
    pub verified_count: i64,
    pub missing_count: i64,
    pub error: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct SyncJobView {
    pub id: String,
    pub run_id: i64,
    pub trigger: String,
    pub status: String, // "running" | "done" | "partial" | "error"
    pub started_at: i64,
    pub finished_at: Option<i64>,
    pub sources_total: i64,
    pub sources_done: i64,
    pub rows_total: i64,
    pub new_count: i64,
    pub updated_count: i64,
    pub verified_count: i64,
    pub missing_count: i64,
    pub current: String,
    pub sources: Vec<SourceProgress>,
    pub error: String,
}

pub struct SyncJob {
    pub id: String,
    view: Mutex<SyncJobView>,
}

impl SyncJob {
    fn new(id: String, run_id: i64, trigger: &str, started_at: i64, defs: &[SourceDef]) -> SyncJob {
        let sources = defs
            .iter()
            .map(|d| SourceProgress {
                source_id: d.id.clone(),
                name: d.name.clone(),
                state: "pending".into(),
                rows: 0,
                pages: 0,
                new_count: 0,
                updated_count: 0,
                verified_count: 0,
                missing_count: 0,
                error: String::new(),
            })
            .collect::<Vec<_>>();
        SyncJob {
            id: id.clone(),
            view: Mutex::new(SyncJobView {
                id,
                run_id,
                trigger: trigger.to_string(),
                status: "running".into(),
                started_at,
                finished_at: None,
                sources_total: defs.len() as i64,
                sources_done: 0,
                rows_total: 0,
                new_count: 0,
                updated_count: 0,
                verified_count: 0,
                missing_count: 0,
                current: String::new(),
                sources,
                error: String::new(),
            }),
        }
    }

    pub fn view(&self) -> SyncJobView {
        self.view.lock().unwrap().clone()
    }

    fn start_source(&self, index: usize, name: &str) {
        let mut v = self.view.lock().unwrap();
        if let Some(s) = v.sources.get_mut(index) {
            s.state = "running".into();
        }
        v.current = name.to_string();
    }

    fn finish_source(&self, index: usize, state: &str, rows: i64, pages: i64, counts: &RunTotals, error: &str) {
        let mut v = self.view.lock().unwrap();
        if let Some(s) = v.sources.get_mut(index) {
            s.state = state.to_string();
            s.rows = rows;
            s.pages = pages;
            s.new_count = counts.new_count;
            s.updated_count = counts.updated_count;
            s.verified_count = counts.verified_count;
            s.missing_count = counts.missing_count;
            s.error = error.to_string();
        }
        v.sources_done += 1;
        v.rows_total += rows;
        v.new_count += counts.new_count;
        v.updated_count += counts.updated_count;
        v.verified_count += counts.verified_count;
        v.missing_count += counts.missing_count;
    }

    fn finish(&self, status: &str, totals: &RunTotals, error: &str, finished_at: i64) {
        let mut v = self.view.lock().unwrap();
        v.status = status.to_string();
        v.finished_at = Some(finished_at);
        v.rows_total = totals.rows_total;
        v.new_count = totals.new_count;
        v.updated_count = totals.updated_count;
        v.verified_count = totals.verified_count;
        v.missing_count = totals.missing_count;
        v.sources_done = v.sources_total;
        v.current.clear();
        v.error = error.to_string();
    }
}

#[derive(Default)]
pub struct SyncManager {
    pub(crate) current: Mutex<Option<Arc<SyncJob>>>,
    pub(crate) last: Mutex<Option<SyncJobView>>,
    counter: AtomicU64,
}

impl SyncManager {
    pub fn active(&self) -> Option<Arc<SyncJob>> {
        self.current.lock().unwrap().clone()
    }

    pub fn latest_view(&self) -> Option<SyncJobView> {
        if let Some(j) = self.active() {
            return Some(j.view());
        }
        self.last.lock().unwrap().clone()
    }

    pub fn get(&self, id: &str) -> Option<SyncJobView> {
        if let Some(j) = self.active() {
            if j.id == id {
                return Some(j.view());
            }
        }
        let last = self.last.lock().unwrap().clone();
        last.filter(|v| v.id == id)
    }
}

/// Starts a registry sync. If a sync is already running, the running job is
/// returned with `started = false` (single active job).
pub fn start_sync(
    state: &Arc<AppState>,
    source_ids: Option<Vec<String>>,
    trigger: &str,
) -> Result<(SyncJobView, bool), AppError> {
    let mut cur = state.sync.current.lock().unwrap();
    if let Some(job) = cur.as_ref() {
        return Ok((job.view(), false));
    }

    let defs: Vec<SourceDef> = {
        let reg = state.registry.read().unwrap();
        match source_ids {
            Some(ids) if !ids.is_empty() => {
                let mut out = Vec::new();
                for id in ids {
                    let def = reg
                        .get(&id)
                        .cloned()
                        .ok_or_else(|| AppError::new("source_not_found", format!("Джерело «{id}» не знайдено")).with_detail(id.clone()))?;
                    out.push(def);
                }
                out
            }
            _ => reg.defs.iter().filter(|d| d.enabled).cloned().collect(),
        }
    };
    if defs.is_empty() {
        return Err(AppError::invalid_input("Немає увімкнених джерел для синхронізації"));
    }

    let trigger = match trigger {
        "auto" | "url" | "manual" => trigger,
        _ => "manual",
    };
    let started_at = now_ms();
    let run_id = state.db.create_run(trigger, started_at).map_err(|e| AppError::new("internal", e))?;
    let counter = state.sync.counter.fetch_add(1, Ordering::Relaxed) + 1;
    let job_id = format!("sync-{:x}-{}", started_at, counter);
    let job = Arc::new(SyncJob::new(job_id, run_id, trigger, started_at, &defs));
    let view = job.view();
    *cur = Some(job.clone());
    drop(cur);

    let st = state.clone();
    let trigger_owned = trigger.to_string();
    tokio::spawn(async move {
        run_sync(st, job, defs, trigger_owned).await;
    });
    Ok((view, true))
}

async fn run_sync(state: Arc<AppState>, job: Arc<SyncJob>, defs: Vec<SourceDef>, trigger: String) {
    let run_id = job.view().run_id;
    let mut totals = RunTotals {
        sources_total: defs.len() as i64,
        ..Default::default()
    };
    let mut errors: Vec<String> = Vec::new();

    for (idx, def) in defs.iter().enumerate() {
        job.start_source(idx, &def.name);
        let src_started = now_ms();
        let meta = {
            let m = def.registry_meta();
            SourceMeta {
                category: m.category.unwrap_or_default(),
                organization: m.organization.unwrap_or_default(),
                country: m.country.unwrap_or_default(),
            }
        };
        let Some(url) = def.url.clone().filter(|u| !u.trim().is_empty()) else {
            let err = "Джерело не має URL для синхронізації".to_string();
            let finished = now_ms();
            let _ = state.db.record_run_source(run_id, &def.id, &def.name, "error", 0, 0, &RunTotals::default(), (finished - src_started).max(0), &err, src_started, finished);
            job.finish_source(idx, "error", 0, 0, &RunTotals::default(), &err);
            totals.sources_error += 1;
            errors.push(format!("{}: {err}", def.name));
            continue;
        };

        let extracted = extract_with_source(def, &state.fetcher, &url, &state.data_dir, true, None).await;
        let extracted = match extracted {
            Ok(out) => out,
            Err(e) => {
                let finished = now_ms();
                let err = if e.code.is_empty() { e.message.clone() } else { format!("{} [{}]", e.message, e.code) };
                let _ = state.db.record_run_source(run_id, &def.id, &def.name, "error", 0, 0, &RunTotals::default(), (finished - src_started).max(0), &err, src_started, finished);
                job.finish_source(idx, "error", 0, 0, &RunTotals::default(), &err);
                totals.sources_error += 1;
                errors.push(format!("{}: {err}", def.name));
                continue;
            }
        };

        let finished = now_ms();
        let duration = (finished - src_started).max(0);
        let now = finished;
        match apply_extraction(&state.db, &def.id, &meta, &extracted, run_id, now) {
            Ok(ApplyOutcome::Applied { apply, mapped }) => {
                let source_totals = apply.as_run_totals();
                // `rows_total` reflects rows actually ingested into persons.
                let rows = mapped as i64;
                let mut recorded = source_totals.clone();
                recorded.rows_total = rows;
                let _ = state.db.record_run_source(run_id, &def.id, &def.name, "done", rows, extracted.pages as i64, &recorded, duration, "", src_started, finished);
                job.finish_source(idx, "done", rows, extracted.pages as i64, &recorded, "");
                totals.sources_ok += 1;
                totals.rows_total += rows;
                totals.new_count += apply.new_count;
                totals.updated_count += apply.updated_count;
                totals.verified_count += apply.verified_count;
                totals.missing_count += apply.missing_count;
                totals.positions_added += apply.positions_added;
                totals.positions_removed += apply.positions_removed;
                totals.changes_count += apply.changes_count;
            }
            Ok(ApplyOutcome::Skipped { reason }) => {
                let _ = state.db.record_run_source(run_id, &def.id, &def.name, "skipped", 0, extracted.pages as i64, &RunTotals::default(), duration, &reason, src_started, finished);
                job.finish_source(idx, "skipped", 0, extracted.pages as i64, &RunTotals::default(), &reason);
                totals.sources_error += 1;
                errors.push(format!("{}: {reason}", def.name));
            }
            Err(e) => {
                let err = format!("Не вдалося застосувати дані: {e}");
                let _ = state.db.record_run_source(run_id, &def.id, &def.name, "error", 0, extracted.pages as i64, &RunTotals::default(), duration, &err, src_started, finished);
                job.finish_source(idx, "error", 0, extracted.pages as i64, &RunTotals::default(), &err);
                totals.sources_error += 1;
                errors.push(format!("{}: {err}", def.name));
            }
        }
    }

    let status = if totals.sources_ok > 0 && totals.sources_error == 0 {
        "done"
    } else if totals.sources_ok > 0 {
        "partial"
    } else {
        "error"
    };
    let error_summary = if errors.is_empty() {
        String::new()
    } else {
        let mut s = errors.join("; ");
        if s.chars().count() > 2000 {
            s = s.chars().take(2000).collect::<String>() + "…";
        }
        s
    };
    let finished_at = now_ms();
    let _ = state.db.finish_run(run_id, status, &totals, &error_summary, finished_at);
    crate::logging::info(format!(
        "Синхронізація #{run_id} ({trigger}): {status}; джерел {}/{}, рядків {}, нових {}, оновлених {}, перевірених {}, відсутніх {}, змін {}",
        totals.sources_ok, totals.sources_total, totals.rows_total, totals.new_count, totals.updated_count,
        totals.verified_count, totals.missing_count, totals.changes_count
    ));
    if !error_summary.is_empty() {
        crate::logging::warn(format!("Синхронізація #{run_id}: {error_summary}"));
    }
    // Snapshot the database after every run; failures here must not fail the sync.
    let _ = state.db.create_backup_now();

    job.finish(status, &totals, &error_summary, finished_at);
    let final_view = job.view();
    {
        let mut cur = state.sync.current.lock().unwrap();
        let is_current = cur.as_ref().map(|j| j.id == job.id).unwrap_or(false);
        if is_current {
            *cur = None;
        }
    }
    *state.sync.last.lock().unwrap() = Some(final_view);
    let _ = trigger;
}

// ---------------------------------------------------------------------------
// Scheduler

/// True when the registry has never been synced or the last sync is older
/// than the configured interval.
pub fn needs_auto_sync(settings: &Settings, last_sync_at: Option<i64>, now: i64) -> bool {
    if !settings.auto_sync {
        return false;
    }
    let interval = settings.sync_interval_hours.clamp(1, 168) as i64 * 3_600_000;
    match last_sync_at {
        None => true,
        Some(last) => now.saturating_sub(last) >= interval,
    }
}

/// Background loop: checks periodically whether an automatic sync is due.
/// Runs only while the process (window or server) is alive.
pub async fn scheduler_loop(state: Arc<AppState>) {
    tokio::time::sleep(Duration::from_millis(1500)).await;
    loop {
        let settings = state.settings.read().unwrap().clone();
        let last = state.db.last_sync_at();
        let now = now_ms();
        if needs_auto_sync(&settings, last, now) && state.sync.active().is_none() {
            let _ = start_sync(&state, None, "auto");
        }
        tokio::time::sleep(Duration::from_secs(30)).await;
    }
}
