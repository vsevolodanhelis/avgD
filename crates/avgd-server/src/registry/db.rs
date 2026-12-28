//! SQLite persistence for the PEP registry: schema, person snapshots,
//! positions, change journal, sync runs, related entries and backups.

use chrono::TimeZone;
use rusqlite::{params, Connection, OptionalExtension};
use crate::registry::titles::full_position_title;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, UNIX_EPOCH};

const SCHEMA_VERSION: &str = "2";
const MAX_BACKUPS: usize = 10;
const MAX_PRE_MIGRATION_BACKUPS: usize = 5;
const MAX_PRE_IMPORT_BACKUPS: usize = 3;
const MAX_PRE_RESTORE_BACKUPS: usize = 3;

const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS persons (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    code TEXT NOT NULL UNIQUE,
    source_id TEXT NOT NULL,
    pib TEXT NOT NULL,
    pib_norm TEXT NOT NULL,
    ipn TEXT NOT NULL DEFAULT '',
    dob TEXT NOT NULL DEFAULT '',
    category TEXT NOT NULL DEFAULT '',
    organization TEXT NOT NULL DEFAULT '',
    country TEXT NOT NULL DEFAULT '',
    profile_url TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'new',
    first_seen INTEGER NOT NULL,
    last_updated INTEGER NOT NULL,
    last_checked INTEGER NOT NULL,
    missing_since INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    snapshot_kind TEXT NOT NULL DEFAULT '',
    snapshot_section TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_persons_source ON persons(source_id);
CREATE INDEX IF NOT EXISTS idx_persons_pib ON persons(source_id, pib_norm);
CREATE INDEX IF NOT EXISTS idx_persons_ipn ON persons(source_id, ipn);
CREATE INDEX IF NOT EXISTS idx_persons_profile ON persons(source_id, profile_url);
CREATE TABLE IF NOT EXISTS positions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    person_id INTEGER NOT NULL REFERENCES persons(id) ON DELETE CASCADE,
    source_id TEXT NOT NULL,
    title TEXT NOT NULL,
    active INTEGER NOT NULL DEFAULT 1,
    first_seen INTEGER NOT NULL,
    last_seen INTEGER NOT NULL,
    organization TEXT NOT NULL DEFAULT '',
    org_code TEXT NOT NULL DEFAULT '',
    start_date TEXT NOT NULL DEFAULT '',
    end_date TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_positions_person ON positions(person_id);
CREATE TABLE IF NOT EXISTS changes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    at INTEGER NOT NULL,
    run_id INTEGER NOT NULL DEFAULT 0,
    person_id INTEGER NOT NULL,
    source_id TEXT NOT NULL DEFAULT '',
    action TEXT NOT NULL,
    field TEXT NOT NULL DEFAULT '',
    old_value TEXT NOT NULL DEFAULT '',
    new_value TEXT NOT NULL DEFAULT '',
    FOREIGN KEY(person_id) REFERENCES persons(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_changes_at ON changes(at DESC);
CREATE INDEX IF NOT EXISTS idx_changes_person ON changes(person_id, at DESC);
CREATE INDEX IF NOT EXISTS idx_changes_run ON changes(run_id);
CREATE TABLE IF NOT EXISTS sync_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    trigger TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'running',
    started_at INTEGER NOT NULL,
    finished_at INTEGER,
    sources_total INTEGER NOT NULL DEFAULT 0,
    sources_ok INTEGER NOT NULL DEFAULT 0,
    sources_error INTEGER NOT NULL DEFAULT 0,
    rows_total INTEGER NOT NULL DEFAULT 0,
    new_count INTEGER NOT NULL DEFAULT 0,
    updated_count INTEGER NOT NULL DEFAULT 0,
    verified_count INTEGER NOT NULL DEFAULT 0,
    missing_count INTEGER NOT NULL DEFAULT 0,
    positions_added INTEGER NOT NULL DEFAULT 0,
    positions_removed INTEGER NOT NULL DEFAULT 0,
    changes_count INTEGER NOT NULL DEFAULT 0,
    error TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS sync_run_sources (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id INTEGER NOT NULL REFERENCES sync_runs(id) ON DELETE CASCADE,
    source_id TEXT NOT NULL,
    source_name TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL,
    rows INTEGER NOT NULL DEFAULT 0,
    pages INTEGER NOT NULL DEFAULT 0,
    new_count INTEGER NOT NULL DEFAULT 0,
    updated_count INTEGER NOT NULL DEFAULT 0,
    verified_count INTEGER NOT NULL DEFAULT 0,
    missing_count INTEGER NOT NULL DEFAULT 0,
    duration_ms INTEGER NOT NULL DEFAULT 0,
    error TEXT NOT NULL DEFAULT '',
    started_at INTEGER NOT NULL,
    finished_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_run_sources_run ON sync_run_sources(run_id);
CREATE TABLE IF NOT EXISTS person_checks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    person_id INTEGER NOT NULL REFERENCES persons(id) ON DELETE CASCADE,
    run_id INTEGER NOT NULL,
    checked_at INTEGER NOT NULL,
    source_id TEXT NOT NULL DEFAULT '',
    UNIQUE(person_id, run_id)
);
CREATE INDEX IF NOT EXISTS idx_checks_person ON person_checks(person_id, checked_at DESC);
CREATE TABLE IF NOT EXISTS related (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    kind TEXT NOT NULL DEFAULT 'person',
    name TEXT NOT NULL,
    relation TEXT NOT NULL DEFAULT '',
    note TEXT NOT NULL DEFAULT '',
    source_url TEXT NOT NULL DEFAULT '',
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS related_links (
    related_id INTEGER NOT NULL REFERENCES related(id) ON DELETE CASCADE,
    person_id INTEGER NOT NULL REFERENCES persons(id) ON DELETE CASCADE,
    PRIMARY KEY (related_id, person_id)
);
CREATE INDEX IF NOT EXISTS idx_related_links_person ON related_links(person_id);
CREATE TABLE IF NOT EXISTS person_relations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    person_id INTEGER NOT NULL REFERENCES persons(id) ON DELETE CASCADE,
    source_id TEXT NOT NULL DEFAULT '',
    ord INTEGER NOT NULL DEFAULT 0,
    name TEXT NOT NULL DEFAULT '',
    position TEXT NOT NULL DEFAULT '',
    organization TEXT NOT NULL DEFAULT '',
    raw TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_person_relations_person ON person_relations(person_id, ord, id);
"#;

/// Normalizes a full name for identity matching: lower case, single spaces,
/// typographic apostrophes folded to ASCII.
pub fn normalize_pib(s: &str) -> String {
    let folded: String = s
        .chars()
        .map(|c| match c {
            '\u{2019}' | '\u{2018}' | '\u{02bc}' | '\u{201b}' | '`' => '\'',
            _ => c,
        })
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

pub fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Debug, Default)]
pub struct SourceMeta {
    pub category: String,
    pub organization: String,
    pub country: String,
}

/// A position with an explicit activity flag (offline snapshot imports) and
/// the per-position details published by the NACP snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MappedPosition {
    pub title: String,
    pub organization: String,
    pub org_code: String,
    pub start: String,
    pub end: String,
    pub active: bool,
}

/// A "Особа пов’язана з:" entry of an offline snapshot: the full source
/// string (`raw`, "ПІБ, посада; організація") plus its parsed parts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MappedRelation {
    pub name: String,
    pub position: String,
    pub organization: String,
    pub raw: String,
}

#[derive(Clone, Debug, Default)]
pub struct MappedRow {
    pub pib: String,
    pub ipn: String,
    pub dob: String,
    pub profile_url: String,
    /// Legacy single position (always treated as active). Ignored when
    /// `positions` is `Some`.
    pub position: String,
    /// Identity code for snapshot imports (`nazk:<id>`). Empty keeps the
    /// legacy matching rules and auto-generated `PEP-000001` codes.
    pub code: String,
    /// Per-row overrides; empty falls back to the source-level metadata.
    pub category: String,
    pub organization: String,
    pub country: String,
    /// Explicit position list with activity flags (`Some`, even when empty)
    /// switches the import into snapshot mode: positions are stored and
    /// archived exactly as listed instead of the legacy "always active" rule.
    pub positions: Option<Vec<MappedPosition>>,
    /// Explicit "Особа пов’язана з:" list (`Some`, even when empty) replaces
    /// the stored snapshot relations of the person; `None` leaves them as-is.
    pub relations: Option<Vec<MappedRelation>>,
    /// NACP person kind and register section (empty for non-snapshot sources).
    pub snapshot_kind: String,
    pub snapshot_section: String,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct RunTotals {
    pub sources_total: i64,
    pub sources_ok: i64,
    pub sources_error: i64,
    pub rows_total: i64,
    pub new_count: i64,
    pub updated_count: i64,
    pub verified_count: i64,
    pub missing_count: i64,
    pub positions_added: i64,
    pub positions_removed: i64,
    pub changes_count: i64,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct SourceApply {
    pub rows: i64,
    pub new_count: i64,
    pub updated_count: i64,
    pub verified_count: i64,
    pub missing_count: i64,
    pub positions_added: i64,
    pub positions_removed: i64,
    pub changes_count: i64,
}

impl SourceApply {
    pub fn as_run_totals(&self) -> RunTotals {
        RunTotals {
            sources_total: 1,
            rows_total: self.rows,
            new_count: self.new_count,
            updated_count: self.updated_count,
            verified_count: self.verified_count,
            missing_count: self.missing_count,
            positions_added: self.positions_added,
            positions_removed: self.positions_removed,
            changes_count: self.changes_count,
            ..Default::default()
        }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct PersonListItem {
    pub id: i64,
    pub code: String,
    pub source_id: String,
    pub pib: String,
    pub ipn: String,
    pub dob: String,
    pub category: String,
    pub organization: String,
    pub country: String,
    pub profile_url: String,
    pub status: String,
    pub first_seen: i64,
    pub last_updated: i64,
    pub last_checked: i64,
    pub missing_since: Option<i64>,
    pub position: String,
    pub positions_count: i64,
    /// Names from the snapshot's "Особа пов’язана з:" block.
    pub related_names: Vec<String>,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct RegistryStats {
    pub total: i64,
    pub new_today: i64,
    pub updated_today: i64,
    pub missing: i64,
    pub last_sync_at: Option<i64>,
}

#[derive(Serialize, Clone, Debug)]
pub struct PositionItem {
    pub id: i64,
    /// Official position wording as published by the source ("Голова").
    pub title: String,
    /// Institution of this particular position (e.g. "Національний банк України").
    pub organization: String,
    /// Institution code (ЄДРПОУ) when published.
    pub org_code: String,
    /// Tenure start/end (ISO `yyyy-mm-dd`), empty when unknown / ongoing.
    pub start_date: String,
    pub end_date: String,
    /// Full display title ("Голова Національного банку України").
    pub full_title: String,
    pub active: bool,
    pub first_seen: i64,
    pub last_seen: i64,
}

#[derive(Serialize, Clone, Debug)]
pub struct CheckItem {
    pub run_id: i64,
    pub checked_at: i64,
    pub run_status: String,
    pub trigger: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ChangeItem {
    pub id: i64,
    pub at: i64,
    pub run_id: i64,
    pub person_id: i64,
    pub person_code: String,
    pub pib: String,
    pub source_id: String,
    pub action: String,
    pub field: String,
    pub old_value: String,
    pub new_value: String,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct ChangeFilter {
    pub action: String,
    pub q: String,
    pub person_id: Option<i64>,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Serialize, Clone, Debug)]
pub struct RelatedItem {
    pub id: i64,
    pub code: String,
    pub kind: String,
    pub name: String,
    pub relation: String,
    pub note: String,
    pub source_url: String,
    pub person_id: Option<i64>,
    pub person_code: String,
    pub person_pib: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct RelatedInput {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub relation: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub source_url: String,
    #[serde(default)]
    pub person_id: Option<i64>,
}

impl RelatedInput {
    pub fn cleaned(&self) -> RelatedInput {
        RelatedInput {
            kind: self.kind.trim().to_lowercase(),
            name: collapse_ws(&self.name),
            relation: collapse_ws(&self.relation),
            note: self.note.trim().to_string(),
            source_url: self.source_url.trim().to_string(),
            person_id: self.person_id.filter(|id| *id > 0),
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.kind != "person" && self.kind != "company" {
            return Err("kind: лише «person» або «company»".into());
        }
        if self.name.is_empty() {
            return Err("name: вкажіть ім’я особи або назву компанії".into());
        }
        if self.name.chars().count() > 300 {
            return Err("name: не довше 300 символів".into());
        }
        if self.relation.chars().count() > 200 {
            return Err("relation: не довше 200 символів".into());
        }
        if self.note.chars().count() > 4000 {
            return Err("note: не довше 4000 символів".into());
        }
        if self.source_url.chars().count() > 1000 {
            return Err("source_url: не довше 1000 символів".into());
        }
        if !self.source_url.is_empty() && !(self.source_url.starts_with("http://") || self.source_url.starts_with("https://")) {
            return Err("source_url: посилання має починатися з http:// або https://".into());
        }
        Ok(())
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct BackupInfo {
    pub name: String,
    pub bytes: u64,
    pub created_at: i64,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct RunRecord {
    pub id: i64,
    pub trigger: String,
    pub status: String,
    pub started_at: i64,
    pub finished_at: Option<i64>,
    pub sources_total: i64,
    pub sources_ok: i64,
    pub sources_error: i64,
    pub rows_total: i64,
    pub new_count: i64,
    pub updated_count: i64,
    pub verified_count: i64,
    pub missing_count: i64,
    pub positions_added: i64,
    pub positions_removed: i64,
    pub changes_count: i64,
    pub error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<RunSourceRecord>>,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct RunSourceRecord {
    pub source_id: String,
    pub source_name: String,
    pub status: String,
    pub rows: i64,
    pub pages: i64,
    pub new_count: i64,
    pub updated_count: i64,
    pub verified_count: i64,
    pub missing_count: i64,
    pub duration_ms: i64,
    pub error: String,
    pub started_at: i64,
    pub finished_at: i64,
}

/// Localized labels used to build the search haystack and sort keys for the
/// paged registry query. Values are plain display strings; matching lowercases
/// them together with the rest of the haystack.
#[derive(Clone, Debug, Default)]
pub struct PersonLabels {
    pub categories: HashMap<String, String>,
    pub statuses: HashMap<String, String>,
    pub sources: HashMap<String, String>,
}

/// Server-side registry filter + sort + paging request.
#[derive(Clone, Debug, Default)]
pub struct PersonQuery {
    pub q: String,
    pub category: String,
    pub status: String,
    pub source: String,
    pub date_days: i64,
    pub sort: String,
    pub desc: bool,
    /// Page size; `0` means "all matching rows" (used for exports).
    pub limit: i64,
    pub offset: i64,
    pub now: i64,
    pub labels: PersonLabels,
}

/// Mirrors the frontend `norm()` helper: lowercase, unify apostrophes,
/// collapse whitespace, trim.
fn norm_match(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut pending_space = false;
    for ch in s.chars() {
        let mapped = match ch {
            '\u{2019}' | '\u{2018}' | '\u{02bc}' | '\u{201b}' | '`' => '\'',
            c if c.is_whitespace() => ' ',
            c => c,
        };
        for lc in mapped.to_lowercase() {
            if lc == ' ' {
                if !out.is_empty() {
                    pending_space = true;
                }
            } else {
                if pending_space {
                    out.push(' ');
                    pending_space = false;
                }
                out.push(lc);
            }
        }
    }
    out
}

/// Collation key approximating Ukrainian dictionary order for case-insensitive
/// sorting: letters map to alphabet ranks (а б в г ґ д е є ж з и і ї й …),
/// apostrophes are ignored and everything else gets a stable fallback rank.
fn collation_key(s: &str) -> Vec<u32> {
    let mut out = Vec::with_capacity(s.len());
    for ch in s.chars() {
        for lc in ch.to_lowercase() {
            let rank: Option<u32> = match lc {
                '\'' | '\u{2019}' | '\u{2018}' | '\u{02bc}' | '\u{201b}' | '`' => None,
                c if c.is_whitespace() => Some(1),
                '0'..='9' => Some(10 + (lc as u32 - '0' as u32)),
                'a'..='z' => Some(30 + (lc as u32 - 'a' as u32)),
                'а' => Some(100),
                'б' => Some(101),
                'в' => Some(102),
                'г' => Some(103),
                'ґ' => Some(104),
                'д' => Some(105),
                'е' => Some(106),
                'ё' => Some(107),
                'є' => Some(108),
                'ж' => Some(109),
                'з' => Some(110),
                'и' => Some(111),
                'і' => Some(112),
                'ї' => Some(113),
                'й' => Some(114),
                'к' => Some(115),
                'л' => Some(116),
                'м' => Some(117),
                'н' => Some(118),
                'о' => Some(119),
                'п' => Some(120),
                'р' => Some(121),
                'с' => Some(122),
                'т' => Some(123),
                'у' => Some(124),
                'ф' => Some(125),
                'х' => Some(126),
                'ц' => Some(127),
                'ч' => Some(128),
                'ш' => Some(129),
                'щ' => Some(130),
                'ъ' => Some(131),
                'ы' => Some(132),
                'ь' => Some(133),
                'э' => Some(134),
                'ю' => Some(135),
                'я' => Some(136),
                _ => Some(10_000 + lc as u32),
            };
            if let Some(r) = rank {
                out.push(r);
            }
        }
    }
    out
}

fn label_for<'a>(map: &'a HashMap<String, String>, key: &'a str) -> &'a str {
    match map.get(key) {
        Some(v) if !v.is_empty() => v.as_str(),
        _ => key,
    }
}

#[derive(Default)]
struct PositionSummary {
    active: String,
    any: String,
    any_key: (bool, i64, i64),
    count: i64,
}

impl PositionSummary {
    fn display(&self) -> &str {
        if !self.active.is_empty() {
            &self.active
        } else {
            &self.any
        }
    }

    fn push(&mut self, full_title: &str, active: bool, last_seen: i64, row_id: i64) {
        self.count += 1;
        if active {
            if !self.active.is_empty() {
                self.active.push_str("; ");
            }
            self.active.push_str(full_title);
        }
        let key = (active, last_seen, row_id);
        if self.count == 1 || key >= self.any_key {
            self.any_key = key;
            self.any = full_title.to_string();
        }
    }
}

fn load_position_summaries(conn: &Connection) -> Result<HashMap<i64, PositionSummary>, String> {
    let mut stmt = conn
        .prepare("SELECT person_id, title, active, last_seen, id, organization FROM positions ORDER BY person_id, id")
        .map_err(sql_err("Не вдалося прочитати посади"))?;
    let mut out: HashMap<i64, PositionSummary> = HashMap::new();
    let mut rows = stmt.query([]).map_err(sql_err("Не вдалося прочитати посади"))?;
    while let Some(r) = rows.next().map_err(sql_err("Не вдалося прочитати посади"))? {
        let pid: i64 = r.get(0).map_err(sql_err("Не вдалося прочитати посади"))?;
        let title: String = r.get(1).map_err(sql_err("Не вдалося прочитати посади"))?;
        let active: bool = r.get::<_, i64>(2).map_err(sql_err("Не вдалося прочитати посади"))? != 0;
        let last_seen: i64 = r.get(3).map_err(sql_err("Не вдалося прочитати посади"))?;
        let row_id: i64 = r.get(4).map_err(sql_err("Не вдалося прочитати посади"))?;
        let organization: String = r.get(5).map_err(sql_err("Не вдалося прочитати посади"))?;
        let full = full_position_title(&title, &organization);
        out.entry(pid).or_default().push(&full, active, last_seen, row_id);
    }
    Ok(out)
}

/// Position summary of a single person (same rules as `load_position_summaries`).
fn position_summary_for(conn: &Connection, person_id: i64) -> Result<PositionSummary, String> {
    let mut stmt = conn
        .prepare("SELECT title, active, last_seen, id, organization FROM positions WHERE person_id = ?1 ORDER BY id")
        .map_err(sql_err("Не вдалося прочитати посади"))?;
    let mut out = PositionSummary::default();
    let rows = stmt
        .query_map(params![person_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? != 0, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?, r.get::<_, String>(4)?))
        })
        .map_err(sql_err("Не вдалося прочитати посади"))?;
    for r in rows {
        let (title, active, last_seen, row_id, organization) = r.map_err(sql_err("Не вдалося прочитати посади"))?;
        let full = full_position_title(&title, &organization);
        out.push(&full, active, last_seen, row_id);
    }
    Ok(out)
}

/// Names from the snapshot "Особа пов’язана з:" block per person, in source order.
fn load_relation_names(conn: &Connection) -> Result<HashMap<i64, Vec<String>>, String> {
    let mut stmt = conn
        .prepare("SELECT person_id, name FROM person_relations ORDER BY person_id, ord ASC, id ASC")
        .map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?;
    let mut out: HashMap<i64, Vec<String>> = HashMap::new();
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        .map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?;
    for r in rows {
        let (pid, name) = r.map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?;
        out.entry(pid).or_default().push(name);
    }
    Ok(out)
}

fn load_relation_names_for(conn: &Connection, ids: &[i64]) -> Result<HashMap<i64, Vec<String>>, String> {
    let mut out: HashMap<i64, Vec<String>> = HashMap::new();
    if ids.is_empty() {
        return Ok(out);
    }
    let mut stmt = conn
        .prepare("SELECT name FROM person_relations WHERE person_id = ?1 ORDER BY ord ASC, id ASC")
        .map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?;
    for &id in ids {
        let rows = stmt
            .query_map(params![id], |r| r.get::<_, String>(0))
            .map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?;
        let mut names = Vec::new();
        for r in rows {
            names.push(r.map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?);
        }
        if !names.is_empty() {
            out.insert(id, names);
        }
    }
    Ok(out)
}

/// Stored snapshot relations of one person in source order.
fn load_relations_for(conn: &Connection, person_id: i64) -> Result<Vec<MappedRelation>, String> {
    let mut stmt = conn
        .prepare("SELECT name, position, organization, raw FROM person_relations WHERE person_id = ?1 ORDER BY ord ASC, id ASC")
        .map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?;
    let rows = stmt
        .query_map(params![person_id], |r| {
            Ok(MappedRelation { name: r.get(0)?, position: r.get(1)?, organization: r.get(2)?, raw: r.get(3)? })
        })
        .map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?);
    }
    Ok(out)
}

fn load_all_relations(conn: &Connection) -> Result<HashMap<i64, Vec<String>>, String> {
    let mut stmt = conn
        .prepare("SELECT person_id, raw FROM person_relations ORDER BY person_id, ord ASC, id ASC")
        .map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?;
    let mut out: HashMap<i64, Vec<String>> = HashMap::new();
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        .map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?;
    for r in rows {
        let (pid, raw) = r.map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?;
        out.entry(pid).or_default().push(raw);
    }
    Ok(out)
}

fn load_all_positions(conn: &Connection) -> Result<HashMap<i64, Vec<String>>, String> {
    let mut stmt = conn
        .prepare("SELECT person_id, title, organization FROM positions ORDER BY person_id, active DESC, id ASC")
        .map_err(sql_err("Не вдалося прочитати посади"))?;
    let mut out: HashMap<i64, Vec<String>> = HashMap::new();
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
        .map_err(sql_err("Не вдалося прочитати посади"))?;
    for r in rows {
        let (pid, title, organization) = r.map_err(sql_err("Не вдалося прочитати посади"))?;
        out.entry(pid).or_default().push(full_position_title(&title, &organization));
    }
    Ok(out)
}

#[derive(Clone)]
struct PersonRow {
    id: i64,
    code: String,
    source_id: String,
    pib: String,
    ipn: String,
    dob: String,
    category: String,
    organization: String,
    country: String,
    profile_url: String,
    status: String,
    first_seen: i64,
    last_updated: i64,
    last_checked: i64,
    missing_since: Option<i64>,
}

fn load_person_rows(conn: &Connection) -> Result<Vec<PersonRow>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, code, source_id, pib, ipn, dob, category, organization, country, profile_url, status, \
             first_seen, last_updated, last_checked, missing_since FROM persons ORDER BY id ASC",
        )
        .map_err(sql_err("Не вдалося прочитати реєстр"))?;
    let rows = stmt
        .query_map([], |r| {
            Ok(PersonRow {
                id: r.get(0)?,
                code: r.get(1)?,
                source_id: r.get(2)?,
                pib: r.get(3)?,
                ipn: r.get(4)?,
                dob: r.get(5)?,
                category: r.get(6)?,
                organization: r.get(7)?,
                country: r.get(8)?,
                profile_url: r.get(9)?,
                status: r.get(10)?,
                first_seen: r.get(11)?,
                last_updated: r.get(12)?,
                last_checked: r.get(13)?,
                missing_since: r.get(14)?,
            })
        })
        .map_err(sql_err("Не вдалося прочитати реєстр"))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(sql_err("Не вдалося прочитати реєстр"))?);
    }
    Ok(out)
}

pub struct RegistryDb {
    conn: Mutex<Connection>,
    db_path: PathBuf,
    backups_dir: PathBuf,
}

fn ensure_column(conn: &Connection, table: &str, column: &str, ddl: &str) -> Result<(), String> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({table})"))
        .map_err(sql_err("Не вдалося перевірити схему реєстру"))?;
    let names: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(1))
        .map_err(sql_err("Не вдалося перевірити схему реєстру"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sql_err("Не вдалося перевірити схему реєстру"))?;
    drop(stmt);
    if !names.iter().any(|n| n == column) {
        conn.execute(&format!("ALTER TABLE {table} ADD COLUMN {column} {ddl}"), [])
            .map_err(sql_err("Не вдалося оновити схему реєстру"))?;
    }
    Ok(())
}

fn sql_err(context: &str) -> impl Fn(rusqlite::Error) -> String + '_ {
    move |e| format!("{context}: {e}")
}

/// Canonical one-line form "ПІБ, посада; організація" for a relation entry.
pub fn relation_line(name: &str, position: &str, organization: &str) -> String {
    let name = collapse_ws(name);
    let position = collapse_ws(position);
    let organization = collapse_ws(organization);
    let mut out = name;
    if !position.is_empty() {
        if !out.is_empty() {
            out.push_str(", ");
        }
        out.push_str(&position);
    }
    if !organization.is_empty() {
        if !out.is_empty() {
            out.push_str("; ");
        }
        out.push_str(&organization);
    }
    out
}

fn insert_relations(
    tx: &rusqlite::Transaction<'_>,
    person_id: i64,
    source_id: &str,
    relations: &[MappedRelation],
) -> Result<(), String> {
    for (i, rel) in relations.iter().enumerate() {
        tx.execute(
            "INSERT INTO person_relations (person_id, source_id, ord, name, position, organization, raw) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![person_id, source_id, i as i64, rel.name, rel.position, rel.organization, rel.raw],
        )
        .map_err(sql_err("Не вдалося зберегти пов’язаних осіб"))?;
    }
    Ok(())
}

fn log_change(
    tx: &rusqlite::Transaction<'_>,
    at: i64,
    run_id: i64,
    person_id: i64,
    source_id: &str,
    action: &str,
    field: &str,
    old_value: &str,
    new_value: &str,
) -> Result<(), String> {
    tx.execute(
        "INSERT INTO changes (at, run_id, person_id, source_id, action, field, old_value, new_value) VALUES (?,?,?,?,?,?,?,?)",
        params![at, run_id, person_id, source_id, action, field, old_value, new_value],
    )
    .map_err(sql_err("Не вдалося записати журнал змін"))?;
    Ok(())
}

#[derive(Clone, Debug)]
struct ExistingPerson {
    id: i64,
    pib: String,
    ipn: String,
    dob: String,
    category: String,
    organization: String,
    country: String,
    profile_url: String,
    status: String,
    last_updated: i64,
    missing_since: Option<i64>,
    snapshot_kind: String,
    snapshot_section: String,
}

struct SeenPerson {
    existing: Option<ExistingPerson>,
    rows: Vec<MappedRow>,
}

struct ExistingPosition {
    id: i64,
    title: String,
    active: bool,
    organization: String,
    used: bool,
}

fn load_person_by(tx: &rusqlite::Transaction<'_>, source_id: &str, column: &str, value: &str) -> Result<Option<ExistingPerson>, String> {
    debug_assert!(matches!(column, "profile_url" | "ipn" | "pib_norm" | "code"));
    let sql = format!(
        "SELECT id, pib, ipn, dob, category, organization, country, profile_url, status, last_updated, missing_since, \
         snapshot_kind, snapshot_section \
         FROM persons WHERE source_id = ?1 AND {column} = ?2 AND {column} <> '' ORDER BY id LIMIT 1"
    );
    tx.query_row(&sql, params![source_id, value], |r| {
        Ok(ExistingPerson {
            id: r.get(0)?,
            pib: r.get(1)?,
            ipn: r.get(2)?,
            dob: r.get(3)?,
            category: r.get(4)?,
            organization: r.get(5)?,
            country: r.get(6)?,
            profile_url: r.get(7)?,
            status: r.get(8)?,
            last_updated: r.get(9)?,
            missing_since: r.get(10)?,
            snapshot_kind: r.get(11)?,
            snapshot_section: r.get(12)?,
        })
    })
    .optional()
    .map_err(sql_err("Не вдалося прочитати запис реєстру"))
}

fn load_person_by_pib_dob(tx: &rusqlite::Transaction<'_>, source_id: &str, pib_norm: &str, dob: &str) -> Result<Option<ExistingPerson>, String> {
    tx.query_row(
        "SELECT id, pib, ipn, dob, category, organization, country, profile_url, status, last_updated, missing_since, \
         snapshot_kind, snapshot_section \
         FROM persons WHERE source_id = ?1 AND pib_norm = ?2 AND dob = ?3 AND dob <> '' ORDER BY id LIMIT 1",
        params![source_id, pib_norm, dob],
        |r| {
            Ok(ExistingPerson {
                id: r.get(0)?,
                pib: r.get(1)?,
                ipn: r.get(2)?,
                dob: r.get(3)?,
                category: r.get(4)?,
                organization: r.get(5)?,
                country: r.get(6)?,
                profile_url: r.get(7)?,
                status: r.get(8)?,
                last_updated: r.get(9)?,
                missing_since: r.get(10)?,
                snapshot_kind: r.get(11)?,
                snapshot_section: r.get(12)?,
            })
        },
    )
    .optional()
    .map_err(sql_err("Не вдалося прочитати запис реєстру"))
}

impl RegistryDb {
    pub fn open(data_dir: &Path) -> Result<RegistryDb, String> {
        let dir = data_dir.join("registry");
        let backups_dir = dir.join("backups");
        std::fs::create_dir_all(&backups_dir).map_err(|e| format!("Не вдалося створити теку реєстру: {e}"))?;
        let db_path = dir.join("registry.db");
        let existed = db_path.exists();
        let conn = Connection::open(&db_path).map_err(|e| format!("Не вдалося відкрити базу реєстру: {e}"))?;
        conn.busy_timeout(Duration::from_secs(5)).map_err(|e| format!("Помилка SQLite: {e}"))?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL;")
            .map_err(|e| format!("Не вдалося налаштувати базу реєстру: {e}"))?;
        if existed {
            let check: String = conn
                .query_row("PRAGMA quick_check", [], |r| r.get(0))
                .map_err(|e| format!("Не вдалося перевірити цілісність бази реєстру: {e}"))?;
            if check != "ok" {
                return Err(format!(
                    "База даних реєстру пошкоджена (перевірка цілісності: {check}). \
                     Відновіть останню резервну копію з теки registry\\backups (avgd restore-backup <файл>)."
                ));
            }
            // Automatic safety copy before any schema migration.
            let old_version = schema_version_conn(&conn).unwrap_or_default();
            if old_version != SCHEMA_VERSION && !old_version.is_empty() {
                let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S-%3f").to_string();
                let name = format!("pre-migration-v{old_version}-{stamp}.db");
                let path = backups_dir.join(&name);
                match conn.execute("VACUUM INTO ?1", params![path.display().to_string()]) {
                    Ok(_) => {
                        crate::logging::info(format!(
                            "Схема реєстру v{old_version} → v{SCHEMA_VERSION}: створено резервну копію {name}"
                        ));
                        prune_backups(&backups_dir, "pre-migration-", MAX_PRE_MIGRATION_BACKUPS);
                    }
                    Err(e) => {
                        crate::logging::warn(format!("Не вдалося створити pre-migration копію: {e}"));
                        return Err(format!(
                            "Не вдалося створити резервну копію перед оновленням схеми реєстру: {e}. \
                             Оновлення скасовано, дані не змінено."
                        ));
                    }
                }
            }
        }
        let db = RegistryDb {
            conn: Mutex::new(conn),
            db_path,
            backups_dir,
        };
        db.migrate()?;
        crate::logging::info(format!(
            "Реєстр відкрито: {} (схема v{}, записів: {})",
            db.db_path.display(),
            SCHEMA_VERSION,
            db.person_count().unwrap_or(0)
        ));
        Ok(db)
    }

    fn migrate(&self) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(SCHEMA_SQL).map_err(sql_err("Не вдалося створити схему реєстру"))?;
        // Additive migrations for databases created by earlier versions.
        for (table, column, ddl) in [
            ("positions", "organization", "TEXT NOT NULL DEFAULT ''"),
            ("positions", "org_code", "TEXT NOT NULL DEFAULT ''"),
            ("positions", "start_date", "TEXT NOT NULL DEFAULT ''"),
            ("positions", "end_date", "TEXT NOT NULL DEFAULT ''"),
            ("persons", "snapshot_kind", "TEXT NOT NULL DEFAULT ''"),
            ("persons", "snapshot_section", "TEXT NOT NULL DEFAULT ''"),
        ] {
            ensure_column(&conn, table, column, ddl)?;
        }
        conn.execute(
            "INSERT INTO meta (key, value) VALUES ('schema_version', ?1) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![SCHEMA_VERSION],
        )
        .map_err(sql_err("Не вдалося записати версію схеми"))?;
        // A run left in `running` means the app was closed mid-sync.
        conn.execute(
            "UPDATE sync_runs SET status = 'error', \
             error = CASE WHEN error = '' THEN 'Синхронізацію перервано (застосунок закрито)' ELSE error END, \
             finished_at = COALESCE(finished_at, started_at) WHERE status = 'running'",
            [],
        )
        .map_err(sql_err("Не вдалося оновити незавершені синхронізації"))?;
        Ok(())
    }

    /// Version of the registry schema stored in `meta` (empty if unknown).
    pub fn schema_version(&self) -> String {
        let conn = self.conn.lock().unwrap();
        schema_version_conn(&conn).unwrap_or_default()
    }

    /// Flushes the write-ahead log into the main database file (graceful exit).
    pub fn checkpoint(&self) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()));
    }

    /// Writes a compacted copy of the database to `path` (VACUUM INTO).
    pub fn vacuum_into(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Не вдалося створити теку: {e}"))?;
        }
        let conn = self.conn.lock().unwrap();
        conn.execute("VACUUM INTO ?1", params![path.display().to_string()])
            .map_err(|e| format!("Не вдалося створити копію бази: {e}"))?;
        Ok(())
    }

    /// Reads a string value from `meta`.
    pub fn meta_value(&self, key: &str) -> Option<String> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT value FROM meta WHERE key = ?1", params![key], |r| r.get::<_, String>(0))
            .optional()
            .ok()
            .flatten()
    }

    /// Writes a string value to `meta`.
    pub fn set_meta_value(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO meta (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )
        .map_err(sql_err("Не вдалося записати метадані реєстру"))?;
        Ok(())
    }

    /// Loads the bundled seed database into an empty registry (same process,
    /// via SQLite ATTACH). Refuses to touch a non-empty registry.
    pub fn load_seed(&self, seed_path: &Path) -> Result<i64, String> {
        if !seed_path.exists() {
            return Err("Вбудовану базу-знімок не знайдено".into());
        }
        let conn = self.conn.lock().unwrap();
        let existing: i64 = conn
            .query_row("SELECT COUNT(*) FROM persons", [], |r| r.get(0))
            .map_err(sql_err("Не вдалося перевірити реєстр"))?;
        if existing > 0 {
            return Err("Реєстр уже містить записи — вбудований знімок не завантажується".into());
        }
        conn.execute("ATTACH DATABASE ?1 AS seed", params![seed_path.display().to_string()])
            .map_err(|e| format!("Не вдалося відкрити вбудовану базу-знімок: {e}"))?;
        let copy = || -> Result<i64, String> {
            conn.execute_batch("BEGIN IMMEDIATE")
                .map_err(sql_err("Не вдалося почати транзакцію"))?;
            let result = (|| -> Result<i64, String> {
                for t in ["related_links", "related", "person_checks", "sync_run_sources", "sync_runs", "changes", "person_relations", "positions", "persons"] {
                    conn.execute(&format!("DELETE FROM {t}"), []).map_err(sql_err("Не вдалося очистити реєстр"))?;
                }
                for t in ["persons", "positions", "person_relations", "changes", "sync_runs", "sync_run_sources", "person_checks", "related", "related_links"] {
                    conn.execute(&format!("INSERT INTO {t} SELECT * FROM seed.{t}"), [])
                        .map_err(|e| format!("Не вдалося скопіювати таблицю {t} зі знімка: {e}"))?;
                }
                conn.query_row("SELECT COUNT(*) FROM persons", [], |r| r.get(0))
                    .map_err(sql_err("Не вдалося порахувати записи"))
            })();
            match result {
                Ok(n) => {
                    conn.execute_batch("COMMIT").map_err(sql_err("Не вдалося зафіксувати знімок"))?;
                    Ok(n)
                }
                Err(e) => {
                    let _ = conn.execute_batch("ROLLBACK");
                    Err(e)
                }
            }
        };
        let res = copy();
        let _ = conn.execute("DETACH DATABASE seed", []);
        res
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    pub fn backups_dir(&self) -> &Path {
        &self.backups_dir
    }

    pub fn db_size(&self) -> u64 {
        let mut total = 0u64;
        for name in ["registry.db", "registry.db-wal", "registry.db-shm"] {
            if let Ok(m) = std::fs::metadata(self.db_path.parent().unwrap_or(Path::new(".")).join(name)) {
                total += m.len();
            }
        }
        total
    }

    pub fn last_sync_at(&self) -> Option<i64> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT value FROM meta WHERE key = 'last_sync_at'", [], |r| r.get::<_, String>(0))
            .optional()
            .ok()
            .flatten()
            .and_then(|s| s.parse::<i64>().ok())
    }

    pub fn person_count(&self) -> Result<i64, String> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT COUNT(*) FROM persons", [], |r| r.get(0)).map_err(sql_err("Не вдалося порахувати записи"))
    }

    pub fn person_exists(&self, id: i64) -> Result<bool, String> {
        let conn = self.conn.lock().unwrap();
        let n: i64 = conn
            .query_row("SELECT COUNT(*) FROM persons WHERE id = ?1", params![id], |r| r.get(0))
            .map_err(sql_err("Не вдалося перевірити запис"))?;
        Ok(n > 0)
    }

    // -----------------------------------------------------------------------
    // Sync runs

    pub fn create_run(&self, trigger: &str, started_at: i64) -> Result<i64, String> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO sync_runs (trigger, status, started_at) VALUES (?1, 'running', ?2)",
            params![trigger, started_at],
        )
        .map_err(sql_err("Не вдалося створити запуск синхронізації"))?;
        Ok(conn.last_insert_rowid())
    }

    pub fn finish_run(&self, run_id: i64, status: &str, totals: &RunTotals, error: &str, finished_at: i64) -> Result<(), String> {
        self.finish_run_impl(run_id, status, totals, error, finished_at, true)
    }

    /// Finishes an offline snapshot import run. Unlike `finish_run` it does not
    /// move the live-sync `last_sync_at` marker, so HTTP auto-refresh keeps its
    /// own schedule and is not postponed by a manual XML import.
    pub fn finish_import_run(&self, run_id: i64, status: &str, totals: &RunTotals, error: &str, finished_at: i64) -> Result<(), String> {
        self.finish_run_impl(run_id, status, totals, error, finished_at, false)
    }

    fn finish_run_impl(&self, run_id: i64, status: &str, totals: &RunTotals, error: &str, finished_at: i64, touch_last_sync: bool) -> Result<(), String> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction().map_err(sql_err("Не вдалося завершити запуск"))?;
        tx.execute(
            "UPDATE sync_runs SET status = ?1, finished_at = ?2, sources_total = ?3, sources_ok = ?4, sources_error = ?5, \
             rows_total = ?6, new_count = ?7, updated_count = ?8, verified_count = ?9, missing_count = ?10, \
             positions_added = ?11, positions_removed = ?12, changes_count = ?13, error = ?14 WHERE id = ?15",
            params![
                status,
                finished_at,
                totals.sources_total,
                totals.sources_ok,
                totals.sources_error,
                totals.rows_total,
                totals.new_count,
                totals.updated_count,
                totals.verified_count,
                totals.missing_count,
                totals.positions_added,
                totals.positions_removed,
                totals.changes_count,
                error,
                run_id
            ],
        )
        .map_err(sql_err("Не вдалося оновити запуск"))?;
        if touch_last_sync {
            tx.execute(
                "INSERT INTO meta (key, value) VALUES ('last_sync_at', ?1) \
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![finished_at.to_string()],
            )
            .map_err(sql_err("Не вдалося оновити час синхронізації"))?;
        }
        tx.commit().map_err(sql_err("Не вдалося зафіксувати запуск"))?;
        Ok(())
    }

    /// Number of registry records belonging to one source (all statuses).
    pub fn source_person_count(&self, source_id: &str) -> i64 {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT COUNT(*) FROM persons WHERE source_id = ?1", params![source_id], |r| r.get(0))
            .unwrap_or(0)
    }

    /// Time of the latest successful import of an offline snapshot source.
    pub fn last_source_import_at(&self, source_id: &str) -> Option<i64> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT MAX(finished_at) FROM sync_run_sources WHERE source_id = ?1 AND status = 'done' AND finished_at > 0",
            params![source_id],
            |r| r.get::<_, Option<i64>>(0),
        )
        .ok()
        .flatten()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_run_source(
        &self,
        run_id: i64,
        source_id: &str,
        source_name: &str,
        status: &str,
        rows: i64,
        pages: i64,
        counts: &RunTotals,
        duration_ms: i64,
        error: &str,
        started_at: i64,
        finished_at: i64,
    ) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO sync_run_sources (run_id, source_id, source_name, status, rows, pages, new_count, updated_count, \
             verified_count, missing_count, duration_ms, error, started_at, finished_at) \
             VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
            params![
                run_id,
                source_id,
                source_name,
                status,
                rows,
                pages,
                counts.new_count,
                counts.updated_count,
                counts.verified_count,
                counts.missing_count,
                duration_ms,
                error,
                started_at,
                finished_at
            ],
        )
        .map_err(sql_err("Не вдалося записати результат джерела"))?;
        Ok(())
    }

    fn run_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<RunRecord> {
        Ok(RunRecord {
            id: r.get(0)?,
            trigger: r.get(1)?,
            status: r.get(2)?,
            started_at: r.get(3)?,
            finished_at: r.get(4)?,
            sources_total: r.get(5)?,
            sources_ok: r.get(6)?,
            sources_error: r.get(7)?,
            rows_total: r.get(8)?,
            new_count: r.get(9)?,
            updated_count: r.get(10)?,
            verified_count: r.get(11)?,
            missing_count: r.get(12)?,
            positions_added: r.get(13)?,
            positions_removed: r.get(14)?,
            changes_count: r.get(15)?,
            error: r.get(16)?,
            sources: None,
        })
    }

    const RUN_COLS: &'static str = "id, trigger, status, started_at, finished_at, sources_total, sources_ok, sources_error, \
         rows_total, new_count, updated_count, verified_count, missing_count, positions_added, positions_removed, changes_count, error";

    pub fn list_runs(&self, limit: i64, offset: i64) -> Result<(Vec<RunRecord>, i64), String> {
        let conn = self.conn.lock().unwrap();
        let total: i64 = conn.query_row("SELECT COUNT(*) FROM sync_runs", [], |r| r.get(0)).map_err(sql_err("Не вдалося порахувати запуски"))?;
        let sql = format!("SELECT {} FROM sync_runs ORDER BY started_at DESC, id DESC LIMIT ?1 OFFSET ?2", Self::RUN_COLS);
        let mut stmt = conn.prepare(&sql).map_err(sql_err("Не вдалося прочитати запуски"))?;
        let rows = stmt
            .query_map(params![limit, offset], Self::run_from_row)
            .map_err(sql_err("Не вдалося прочитати запуски"))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(sql_err("Не вдалося прочитати запуски"))?);
        }
        Ok((out, total))
    }

    pub fn get_run(&self, id: i64) -> Result<Option<RunRecord>, String> {
        let conn = self.conn.lock().unwrap();
        let sql = format!("SELECT {} FROM sync_runs WHERE id = ?1", Self::RUN_COLS);
        let mut run = conn
            .query_row(&sql, params![id], Self::run_from_row)
            .optional()
            .map_err(sql_err("Не вдалося прочитати запуск"))?;
        if let Some(r) = &mut run {
            let mut stmt = conn
                .prepare(
                    "SELECT source_id, source_name, status, rows, pages, new_count, updated_count, verified_count, missing_count, \
                     duration_ms, error, started_at, finished_at FROM sync_run_sources WHERE run_id = ?1 ORDER BY id",
                )
                .map_err(sql_err("Не вдалося прочитати джерела запуску"))?;
            let rows = stmt
                .query_map(params![id], |r| {
                    Ok(RunSourceRecord {
                        source_id: r.get(0)?,
                        source_name: r.get(1)?,
                        status: r.get(2)?,
                        rows: r.get(3)?,
                        pages: r.get(4)?,
                        new_count: r.get(5)?,
                        updated_count: r.get(6)?,
                        verified_count: r.get(7)?,
                        missing_count: r.get(8)?,
                        duration_ms: r.get(9)?,
                        error: r.get(10)?,
                        started_at: r.get(11)?,
                        finished_at: r.get(12)?,
                    })
                })
                .map_err(sql_err("Не вдалося прочитати джерела запуску"))?;
            let mut sources = Vec::new();
            for s in rows {
                sources.push(s.map_err(sql_err("Не вдалося прочитати джерела запуску"))?);
            }
            r.sources = Some(sources);
        }
        Ok(run)
    }

    // -----------------------------------------------------------------------
    // Applying one source snapshot

    #[allow(clippy::too_many_lines)]
    pub fn apply_source_snapshot(
        &self,
        source_id: &str,
        meta: &SourceMeta,
        rows: &[MappedRow],
        run_id: i64,
        now: i64,
    ) -> Result<SourceApply, String> {
        let mut guard = self.conn.lock().unwrap();
        let tx = guard.transaction().map_err(sql_err("Не вдалося почати транзакцію"))?;
        let mut applied = SourceApply::default();

        let mut seen: HashMap<i64, SeenPerson> = HashMap::new();
        let mut order: Vec<i64> = Vec::new();

        // Phase 1: match or create person records.
        for row in rows {
            let pib = collapse_ws(&row.pib);
            if pib.is_empty() {
                continue;
            }
            let pib_norm = normalize_pib(&pib);
            let ipn = row.ipn.trim().to_string();
            let dob = row.dob.trim().to_string();
            let profile_url = row.profile_url.trim().to_string();
            let code = row.code.trim().to_string();
            let pick_field = |row_value: &str, meta_value: &str| -> String {
                let v = row_value.trim();
                if v.is_empty() { meta_value.to_string() } else { v.to_string() }
            };
            let category = pick_field(&row.category, &meta.category);
            let organization = pick_field(&row.organization, &meta.organization);
            let country = pick_field(&row.country, &meta.country);

            let mut existing: Option<ExistingPerson> = None;
            if !code.is_empty() {
                // Snapshot rows are identified strictly by their source code
                // (`nazk:<id>`), so namesakes never merge and renamed persons
                // keep their record.
                existing = load_person_by(&tx, source_id, "code", &code)?;
            } else {
                if !profile_url.is_empty() {
                    existing = load_person_by(&tx, source_id, "profile_url", &profile_url)?;
                }
                if existing.is_none() && !ipn.is_empty() {
                    existing = load_person_by(&tx, source_id, "ipn", &ipn)?;
                }
                if existing.is_none() && !dob.is_empty() {
                    existing = load_person_by_pib_dob(&tx, source_id, &pib_norm, &dob)?;
                }
                if existing.is_none() {
                    existing = load_person_by(&tx, source_id, "pib_norm", &pib_norm)?;
                }
            }

            let id = match existing {
                Some(p) => {
                    let pid = p.id;
                    seen.entry(pid).or_insert_with(|| {
                        order.push(pid);
                        SeenPerson { existing: Some(p), rows: Vec::new() }
                    });
                    pid
                }
                None => {
                    tx.execute(
                        "INSERT INTO persons (code, source_id, pib, pib_norm, ipn, dob, category, organization, country, profile_url, \
                         status, first_seen, last_updated, last_checked, missing_since, created_at, updated_at) \
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'new', ?11, ?11, ?11, NULL, ?11, ?11)",
                        params![code, source_id, pib, pib_norm, ipn, dob, category, organization, country, profile_url, now],
                    )
                    .map_err(sql_err("Не вдалося створити запис реєстру"))?;
                    let id = tx.last_insert_rowid();
                    if code.is_empty() {
                        let auto_code = format!("PEP-{id:06}");
                        tx.execute("UPDATE persons SET code = ?1 WHERE id = ?2", params![auto_code, id])
                            .map_err(sql_err("Не вдалося присвоїти код запису"))?;
                    }
                    order.push(id);
                    seen.insert(id, SeenPerson { existing: None, rows: Vec::new() });
                    id
                }
            };
            let mut row_clean = row.clone();
            row_clean.pib = pib;
            row_clean.ipn = ipn;
            row_clean.dob = dob;
            row_clean.profile_url = profile_url;
            row_clean.code = code;
            row_clean.category = category;
            row_clean.organization = organization;
            row_clean.country = country;
            if let Some(positions) = &row.positions {
                row_clean.positions = Some(
                    positions
                        .iter()
                        .filter_map(|p| {
                            let title = collapse_ws(&p.title);
                            if title.is_empty() {
                                None
                            } else {
                                Some(MappedPosition {
                                    title,
                                    organization: collapse_ws(&p.organization),
                                    org_code: collapse_ws(&p.org_code),
                                    start: p.start.trim().to_string(),
                                    end: p.end.trim().to_string(),
                                    active: p.active,
                                })
                            }
                        })
                        .collect(),
                );
            } else {
                row_clean.position = collapse_ws(&row.position);
            }
            row_clean.snapshot_kind = row.snapshot_kind.trim().to_string();
            row_clean.snapshot_section = row.snapshot_section.trim().to_string();
            if let Some(rels) = &row.relations {
                row_clean.relations = Some(
                    rels.iter()
                        .filter_map(|rel| {
                            let name = collapse_ws(&rel.name);
                            let position = collapse_ws(&rel.position);
                            let organization = collapse_ws(&rel.organization);
                            let raw = collapse_ws(&rel.raw);
                            if raw.is_empty() && name.is_empty() {
                                return None;
                            }
                            let raw = if raw.is_empty() { relation_line(&name, &position, &organization) } else { raw };
                            Some(MappedRelation { name, position, organization, raw })
                        })
                        .collect(),
                );
            }
            seen.get_mut(&id).unwrap().rows.push(row_clean);
        }

        applied.rows = rows.len() as i64;
        let touched: HashSet<i64> = order.iter().copied().collect();

        // Phase 2: compare fields and merge positions per person.
        for id in &order {
            let info = seen.remove(id).unwrap();
            let first_nonempty = |f: fn(&MappedRow) -> &str| -> String {
                info.rows
                    .iter()
                    .map(f)
                    .map(str::trim)
                    .find(|s| !s.is_empty())
                    .unwrap_or("")
                    .to_string()
            };
            let pib = collapse_ws(&first_nonempty(|r| &r.pib));
            let pib_norm = normalize_pib(&pib);
            let ipn = first_nonempty(|r| &r.ipn);
            let dob = first_nonempty(|r| &r.dob);
            let profile_url = first_nonempty(|r| &r.profile_url);
            let category = {
                let v = first_nonempty(|r| &r.category);
                if v.is_empty() { meta.category.clone() } else { v }
            };
            let organization = {
                let v = first_nonempty(|r| &r.organization);
                if v.is_empty() { meta.organization.clone() } else { v }
            };
            let country = {
                let v = first_nonempty(|r| &r.country);
                if v.is_empty() { meta.country.clone() } else { v }
            };
            let parsed_kind = first_nonempty(|r| &r.snapshot_kind);
            let parsed_section = first_nonempty(|r| &r.snapshot_section);
            let (snapshot_kind, snapshot_section) = match &info.existing {
                Some(old) => (
                    if parsed_kind.is_empty() { old.snapshot_kind.clone() } else { parsed_kind },
                    if parsed_section.is_empty() { old.snapshot_section.clone() } else { parsed_section },
                ),
                None => (parsed_kind, parsed_section),
            };
            // Legacy rows carry one implicit active position; snapshot rows
            // carry an explicit list with per-position details and flags.
            let explicit_positions = info.rows.iter().any(|r| r.positions.is_some());
            let mut new_positions: Vec<MappedPosition> = Vec::new();
            let mut pos_idx: HashMap<(String, String), usize> = HashMap::new();
            for r in &info.rows {
                if let Some(list) = &r.positions {
                    for p in list {
                        let title = p.title.trim().to_string();
                        if title.is_empty() {
                            continue;
                        }
                        let key = (title.clone(), p.organization.trim().to_lowercase());
                        if let Some(&i) = pos_idx.get(&key) {
                            let e = &mut new_positions[i];
                            if p.active {
                                e.active = true;
                            }
                            if e.start.is_empty() || (!p.start.is_empty() && p.start < e.start) {
                                e.start = p.start.clone();
                            }
                            if p.end.is_empty() {
                                if p.active {
                                    e.end.clear();
                                }
                            } else if (e.end.is_empty() && !e.active) || (!e.end.is_empty() && p.end > e.end) {
                                e.end = p.end.clone();
                            }
                            if e.org_code.is_empty() && !p.org_code.is_empty() {
                                e.org_code = p.org_code.clone();
                            }
                            if e.organization.is_empty() && !p.organization.is_empty() {
                                e.organization = p.organization.clone();
                            }
                        } else {
                            pos_idx.insert(key, new_positions.len());
                            new_positions.push(p.clone());
                        }
                    }
                } else {
                    let t = r.position.trim();
                    if t.is_empty() {
                        continue;
                    }
                    let key = (t.to_string(), String::new());
                    if let Some(&i) = pos_idx.get(&key) {
                        new_positions[i].active = true;
                    } else {
                        pos_idx.insert(key, new_positions.len());
                        new_positions.push(MappedPosition { title: t.to_string(), active: true, ..Default::default() });
                    }
                }
            }

            let explicit_relations = info.rows.iter().any(|r| r.relations.is_some());
            let mut relations: Vec<MappedRelation> = Vec::new();
            if explicit_relations {
                let mut seen_rel: HashSet<String> = HashSet::new();
                for r in &info.rows {
                    if let Some(list) = &r.relations {
                        for rel in list {
                            if rel.name.is_empty() && rel.raw.is_empty() {
                                continue;
                            }
                            let key = if rel.raw.is_empty() {
                                format!("{}\u{1f}{}\u{1f}{}", rel.name, rel.position, rel.organization)
                            } else {
                                rel.raw.clone()
                            };
                            if seen_rel.insert(key) {
                                relations.push(rel.clone());
                            }
                        }
                    }
                }
            }

            tx.execute(
                "INSERT OR IGNORE INTO person_checks (person_id, run_id, checked_at, source_id) VALUES (?1, ?2, ?3, ?4)",
                params![id, run_id, now, source_id],
            )
            .map_err(sql_err("Не вдалося записати перевірку"))?;

            match info.existing {
                None => {
                    tx.execute(
                        "UPDATE persons SET pib = ?1, pib_norm = ?2, ipn = ?3, dob = ?4, profile_url = ?5, category = ?6, \
                         organization = ?7, country = ?8, status = 'new', first_seen = ?9, last_updated = ?9, last_checked = ?9, \
                         missing_since = NULL, updated_at = ?9, snapshot_kind = ?10, snapshot_section = ?11 WHERE id = ?12",
                        params![pib, pib_norm, ipn, dob, profile_url, category, organization, country, now, snapshot_kind, snapshot_section, id],
                    )
                    .map_err(sql_err("Не вдалося оновити запис реєстру"))?;
                    log_change(&tx, now, run_id, *id, source_id, "created", "", "", &pib)?;
                    applied.new_count += 1;
                    applied.changes_count += 1;
                    for p in &new_positions {
                        tx.execute(
                            "INSERT INTO positions (person_id, source_id, title, active, first_seen, last_seen, organization, org_code, start_date, end_date) \
                             VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6, ?7, ?8, ?9)",
                            params![id, source_id, p.title, p.active as i64, now, p.organization, p.org_code, p.start, p.end],
                        )
                        .map_err(sql_err("Не вдалося створити посаду"))?;
                        let full = full_position_title(&p.title, &p.organization);
                        log_change(&tx, now, run_id, *id, source_id, "position_added", "", "", &full)?;
                        applied.positions_added += 1;
                        applied.changes_count += 1;
                    }
                    if explicit_relations {
                        insert_relations(&tx, *id, source_id, &relations)?;
                    }
                }
                Some(old) => {
                    let mut field_logs: Vec<(&'static str, String, String)> = Vec::new();
                    if pib != old.pib {
                        field_logs.push(("pib", old.pib.clone(), pib.clone()));
                    }
                    if !ipn.is_empty() && ipn != old.ipn {
                        field_logs.push(("ipn", old.ipn.clone(), ipn.clone()));
                    }
                    if !dob.is_empty() && dob != old.dob {
                        field_logs.push(("dob", old.dob.clone(), dob.clone()));
                    }
                    if !profile_url.is_empty() && profile_url != old.profile_url {
                        field_logs.push(("profile", old.profile_url.clone(), profile_url.clone()));
                    }
                    if category != old.category {
                        field_logs.push(("category", old.category.clone(), category.clone()));
                    }
                    if organization != old.organization {
                        field_logs.push(("organization", old.organization.clone(), organization.clone()));
                    }
                    if country != old.country {
                        field_logs.push(("country", old.country.clone(), country.clone()));
                    }
                    let mut changed = !field_logs.is_empty();
                    for (field, old_v, new_v) in &field_logs {
                        log_change(&tx, now, run_id, *id, source_id, "updated", field, old_v, new_v)?;
                        applied.changes_count += 1;
                    }

                    let new_ipn = if ipn.is_empty() { old.ipn.clone() } else { ipn };
                    let new_dob = if dob.is_empty() { old.dob.clone() } else { dob };
                    let new_profile = if profile_url.is_empty() { old.profile_url.clone() } else { profile_url };

                    // Positions.
                    let mut stmt = tx
                        .prepare("SELECT id, title, active, organization FROM positions WHERE person_id = ?1 ORDER BY id")
                        .map_err(sql_err("Не вдалося прочитати посади"))?;
                    let mut existing_positions: Vec<ExistingPosition> = stmt
                        .query_map(params![id], |r| {
                            Ok(ExistingPosition {
                                id: r.get(0)?,
                                title: r.get(1)?,
                                active: r.get::<_, i64>(2)? != 0,
                                organization: r.get(3)?,
                                used: false,
                            })
                        })
                        .map_err(sql_err("Не вдалося прочитати посади"))?
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(sql_err("Не вдалося прочитати посади"))?;
                    drop(stmt);

                    for p in &new_positions {
                        // Exact (title, institution) match; fall back to a legacy
                        // row with the same title and no stored institution so the
                        // first re-import upgrades it in place.
                        let match_idx = existing_positions
                            .iter()
                            .position(|e| !e.used && e.title == p.title && e.organization.eq_ignore_ascii_case(&p.organization))
                            .or_else(|| {
                                if p.organization.is_empty() {
                                    None
                                } else {
                                    existing_positions
                                        .iter()
                                        .position(|e| !e.used && e.title == p.title && e.organization.is_empty())
                                }
                            });
                        let p_full = full_position_title(&p.title, &p.organization);
                        if let Some(mi) = match_idx {
                            let e = &mut existing_positions[mi];
                            e.used = true;
                            let was_active = e.active;
                            if explicit_positions {
                                if was_active == p.active {
                                    tx.execute(
                                        "UPDATE positions SET last_seen = ?1, organization = ?2, org_code = ?3, start_date = ?4, end_date = ?5 WHERE id = ?6",
                                        params![now, p.organization, p.org_code, p.start, p.end, e.id],
                                    )
                                    .map_err(sql_err("Не вдалося оновити посаду"))?;
                                } else if p.active {
                                    tx.execute(
                                        "UPDATE positions SET active = 1, last_seen = ?1, organization = ?2, org_code = ?3, start_date = ?4, end_date = ?5 WHERE id = ?6",
                                        params![now, p.organization, p.org_code, p.start, p.end, e.id],
                                    )
                                    .map_err(sql_err("Не вдалося відновити посаду"))?;
                                    log_change(&tx, now, run_id, *id, source_id, "position_added", "", "", &p_full)?;
                                    applied.positions_added += 1;
                                    applied.changes_count += 1;
                                    changed = true;
                                } else {
                                    tx.execute(
                                        "UPDATE positions SET active = 0, last_seen = ?1, organization = ?2, org_code = ?3, start_date = ?4, end_date = ?5 WHERE id = ?6",
                                        params![now, p.organization, p.org_code, p.start, p.end, e.id],
                                    )
                                    .map_err(sql_err("Не вдалося архівувати посаду"))?;
                                    log_change(&tx, now, run_id, *id, source_id, "position_removed", "", &p_full, "")?;
                                    applied.positions_removed += 1;
                                    applied.changes_count += 1;
                                    changed = true;
                                }
                            } else if was_active {
                                tx.execute("UPDATE positions SET last_seen = ?1 WHERE id = ?2", params![now, e.id])
                                    .map_err(sql_err("Не вдалося оновити посаду"))?;
                            } else {
                                tx.execute("UPDATE positions SET active = 1, last_seen = ?1 WHERE id = ?2", params![now, e.id])
                                    .map_err(sql_err("Не вдалося відновити посаду"))?;
                                log_change(&tx, now, run_id, *id, source_id, "position_added", "", "", &p_full)?;
                                applied.positions_added += 1;
                                applied.changes_count += 1;
                                changed = true;
                            }
                        } else {
                            tx.execute(
                                "INSERT INTO positions (person_id, source_id, title, active, first_seen, last_seen, organization, org_code, start_date, end_date) \
                                 VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6, ?7, ?8, ?9)",
                                params![id, source_id, p.title, p.active as i64, now, p.organization, p.org_code, p.start, p.end],
                            )
                            .map_err(sql_err("Не вдалося створити посаду"))?;
                            log_change(&tx, now, run_id, *id, source_id, "position_added", "", "", &p_full)?;
                            applied.positions_added += 1;
                            applied.changes_count += 1;
                            changed = true;
                        }
                    }
                    if explicit_positions || !new_positions.is_empty() {
                        for e in existing_positions.iter().filter(|e| !e.used && e.active) {
                            tx.execute("UPDATE positions SET active = 0 WHERE id = ?1", params![e.id])
                                .map_err(sql_err("Не вдалося архівувати посаду"))?;
                            let full = full_position_title(&e.title, &e.organization);
                            log_change(&tx, now, run_id, *id, source_id, "position_removed", "", &full, "")?;
                            applied.positions_removed += 1;
                            applied.changes_count += 1;
                            changed = true;
                        }
                    }

                    if explicit_relations {
                        let existing_rel = load_relations_for(&tx, *id)?;
                        if existing_rel != relations {
                            let old_val = existing_rel.iter().map(|r| r.raw.as_str()).collect::<Vec<_>>().join("\n");
                            let new_val = relations.iter().map(|r| r.raw.as_str()).collect::<Vec<_>>().join("\n");
                            tx.execute("DELETE FROM person_relations WHERE person_id = ?1", params![id])
                                .map_err(sql_err("Не вдалося оновити пов’язаних осіб"))?;
                            insert_relations(&tx, *id, source_id, &relations)?;
                            log_change(&tx, now, run_id, *id, source_id, "updated", "relations", &old_val, &new_val)?;
                            applied.changes_count += 1;
                            changed = true;
                        }
                    }

                    let was_missing = old.status == "missing" || old.missing_since.is_some();
                    if was_missing {
                        log_change(&tx, now, run_id, *id, source_id, "restored", "", "", &pib)?;
                        applied.changes_count += 1;
                    }
                    let became_different = changed || was_missing;
                    let new_status = if became_different { "updated" } else { "verified" };
                    let last_updated = if became_different { now } else { old.last_updated };
                    tx.execute(
                        "UPDATE persons SET pib = ?1, pib_norm = ?2, ipn = ?3, dob = ?4, category = ?5, organization = ?6, \
                         country = ?7, profile_url = ?8, status = ?9, last_updated = ?10, last_checked = ?11, \
                         missing_since = NULL, updated_at = ?11, snapshot_kind = ?12, snapshot_section = ?13 WHERE id = ?14",
                        params![
                            pib,
                            pib_norm,
                            new_ipn,
                            new_dob,
                            category,
                            organization,
                            country,
                            new_profile,
                            new_status,
                            last_updated,
                            now,
                            snapshot_kind,
                            snapshot_section,
                            id
                        ],
                    )
                    .map_err(sql_err("Не вдалося оновити запис реєстру"))?;
                    if became_different {
                        applied.updated_count += 1;
                    } else {
                        applied.verified_count += 1;
                    }
                }
            }
        }

        // Phase 3: persons not seen in this snapshot become `missing` (never deleted).
        {
            let mut stmt = tx
                .prepare("SELECT id, status, missing_since FROM persons WHERE source_id = ?1 ORDER BY id")
                .map_err(sql_err("Не вдалося прочитати записи джерела"))?;
            let all: Vec<(i64, String, Option<i64>)> = stmt
                .query_map(params![source_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .map_err(sql_err("Не вдалося прочитати записи джерела"))?
                .collect::<Result<Vec<_>, _>>()
                .map_err(sql_err("Не вдалося прочитати записи джерела"))?;
            drop(stmt);
            for (pid, status, missing_since) in all {
                if touched.contains(&pid) {
                    continue;
                }
                tx.execute(
                    "INSERT OR IGNORE INTO person_checks (person_id, run_id, checked_at, source_id) VALUES (?1, ?2, ?3, ?4)",
                    params![pid, run_id, now, source_id],
                )
                .map_err(sql_err("Не вдалося записати перевірку"))?;
                if status != "missing" || missing_since.is_none() {
                    tx.execute(
                        "UPDATE persons SET status = 'missing', missing_since = COALESCE(missing_since, ?1), last_checked = ?1, updated_at = ?1 WHERE id = ?2",
                        params![now, pid],
                    )
                    .map_err(sql_err("Не вдалося позначити запис відсутнім"))?;
                    log_change(&tx, now, run_id, pid, source_id, "missing", "", "", "")?;
                    applied.missing_count += 1;
                    applied.changes_count += 1;
                } else {
                    tx.execute(
                        "UPDATE persons SET last_checked = ?1, updated_at = ?1 WHERE id = ?2",
                        params![now, pid],
                    )
                    .map_err(sql_err("Не вдалося оновити перевірку"))?;
                }
            }
        }

        tx.commit().map_err(sql_err("Не вдалося зафіксувати знімок джерела"))?;
        Ok(applied)
    }

    // -----------------------------------------------------------------------
    // Reading the registry

    /// Per-person position titles (active first, then archived) and relation
    /// lines (source order) for the split-column export table.
    pub fn export_lists(&self) -> Result<(HashMap<i64, Vec<String>>, HashMap<i64, Vec<String>>), String> {
        let conn = self.conn.lock().unwrap();
        let positions = load_all_positions(&conn)?;
        let relations = load_all_relations(&conn)?;
        Ok((positions, relations))
    }

    #[allow(dead_code)]
    pub fn list_persons(&self) -> Result<Vec<PersonListItem>, String> {
        let (items, _, _) = self.query_persons(&PersonQuery::default())?;
        Ok(items)
    }

    /// Filter, sort and page the registry. Returns `(items, total, page)` where
    /// `total` is the number of records matching the filters and `page` is the
    /// effective 1-based page (clamped when the requested page is out of range).
    /// With `limit == 0` all matching records are returned on page 1.
    pub fn query_persons(&self, q: &PersonQuery) -> Result<(Vec<PersonListItem>, i64, i64), String> {
        let conn = self.conn.lock().unwrap();
        let rows = load_person_rows(&conn)?;

        let terms: Vec<String> = norm_match(&q.q)
            .split(' ')
            .filter(|t| !t.is_empty())
            .map(str::to_string)
            .collect();
        let cutoff = if q.date_days > 0 { q.now - q.date_days * 86_400_000 } else { 0 };
        let mut cand: Vec<PersonRow> = rows
            .into_iter()
            .filter(|p| {
                (q.category.is_empty() || p.category == q.category)
                    && (q.status.is_empty() || p.status == q.status)
                    && (q.source.is_empty() || p.source_id == q.source)
                    && (cutoff == 0 || p.last_checked >= cutoff)
            })
            .collect();

        let need_positions = !terms.is_empty() || q.sort == "position";
        let positions = if need_positions { Some(load_position_summaries(&conn)?) } else { None };
        let relation_names = load_relation_names(&conn)?;

        if !terms.is_empty() {
            let pos = positions.as_ref().unwrap();
            let cats = &q.labels.categories;
            let stats_lbl = &q.labels.statuses;
            let srcs = &q.labels.sources;
            cand.retain(|p| {
                let position = pos.get(&p.id).map(|s| s.display()).unwrap_or("");
                let related = relation_names.get(&p.id).map(|v| v.join(" ")).unwrap_or_default();
                let hay = norm_match(&format!(
                    "{} {} {} {} {} {} {} {} {} {} {} {}",
                    p.code,
                    p.pib,
                    position,
                    p.organization,
                    p.country,
                    p.ipn,
                    p.dob,
                    p.source_id,
                    label_for(srcs, &p.source_id),
                    label_for(cats, &p.category),
                    label_for(stats_lbl, &p.status),
                    related
                ));
                terms.iter().all(|t| hay.contains(t.as_str()))
            });
        }

        let total = cand.len() as i64;

        match q.sort.as_str() {
            "pib" | "organization" | "country" | "code" | "source" | "category" | "status" | "position" => {
                let pos = positions.as_ref();
                let key_of = |p: &PersonRow| -> Vec<u32> {
                    let s: &str = match q.sort.as_str() {
                        "pib" => &p.pib,
                        "organization" => &p.organization,
                        "country" => &p.country,
                        "code" => &p.code,
                        "source" => label_for(&q.labels.sources, &p.source_id),
                        "category" => label_for(&q.labels.categories, &p.category),
                        "status" => label_for(&q.labels.statuses, &p.status),
                        "position" => pos.and_then(|m| m.get(&p.id)).map(|s| s.display()).unwrap_or(""),
                        _ => "",
                    };
                    collation_key(s)
                };
                let mut keyed: Vec<(Vec<u32>, PersonRow)> = cand.into_iter().map(|p| {
                    let k = key_of(&p);
                    (k, p)
                }).collect();
                // Empty keys always go last (both directions); descending
                // reverses the key order and the id tie-break.
                keyed.sort_by(|a, b| {
                    let ea = a.0.is_empty();
                    let eb = b.0.is_empty();
                    if ea != eb {
                        return if ea { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less };
                    }
                    let ord = if q.desc { b.0.cmp(&a.0) } else { a.0.cmp(&b.0) };
                    if ord != std::cmp::Ordering::Equal {
                        return ord;
                    }
                    if q.desc { b.1.id.cmp(&a.1.id) } else { a.1.id.cmp(&b.1.id) }
                });
                cand = keyed.into_iter().map(|(_, p)| p).collect();
            }
            "first_seen" | "last_checked" => {
                let is_first = q.sort == "first_seen";
                cand.sort_by(|a, b| {
                    let na = if is_first { a.first_seen } else { a.last_checked };
                    let nb = if is_first { b.first_seen } else { b.last_checked };
                    if (na == 0) != (nb == 0) {
                        return if na == 0 { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less };
                    }
                    let ord = if q.desc { nb.cmp(&na) } else { na.cmp(&nb) };
                    if ord != std::cmp::Ordering::Equal {
                        return ord;
                    }
                    if q.desc { b.id.cmp(&a.id) } else { a.id.cmp(&b.id) }
                });
            }
            _ => {}
        }

        let limit = if q.limit > 0 { q.limit } else { 0 };
        let total_pages = if limit > 0 { std::cmp::max(1, (total + limit - 1) / limit) } else { 1 };
        let mut page = if limit > 0 { q.offset.max(0) / limit + 1 } else { 1 };
        if page > total_pages {
            page = total_pages;
        }
        if page < 1 {
            page = 1;
        }
        let (start, end) = if limit > 0 {
            let start = (((page - 1) * limit) as usize).min(cand.len());
            let end = start.saturating_add(limit as usize).min(cand.len());
            (start, end)
        } else {
            (0, cand.len())
        };

        let positions = match positions {
            Some(p) => p,
            None => load_position_summaries(&conn)?,
        };
        let items: Vec<PersonListItem> = cand[start..end]
            .iter()
            .map(|p| {
                let ps = positions.get(&p.id);
                PersonListItem {
                    id: p.id,
                    code: p.code.clone(),
                    source_id: p.source_id.clone(),
                    pib: p.pib.clone(),
                    ipn: p.ipn.clone(),
                    dob: p.dob.clone(),
                    category: p.category.clone(),
                    organization: p.organization.clone(),
                    country: p.country.clone(),
                    profile_url: p.profile_url.clone(),
                    status: p.status.clone(),
                    first_seen: p.first_seen,
                    last_updated: p.last_updated,
                    last_checked: p.last_checked,
                    missing_since: p.missing_since,
                    position: ps.map(|s| s.display().to_string()).unwrap_or_default(),
                    positions_count: ps.map(|s| s.count).unwrap_or(0),
                    related_names: relation_names.get(&p.id).cloned().unwrap_or_default(),
                }
            })
            .collect();
        Ok((items, total, page))
    }

    /// Single-record lookup with the same shape as `query_persons` items.
    fn person_item_by_id_conn(conn: &Connection, id: i64) -> Result<Option<PersonListItem>, String> {
        let summary = position_summary_for(conn, id)?;
        let item = conn
            .query_row(
                "SELECT p.id, p.code, p.source_id, p.pib, p.ipn, p.dob, p.category, p.organization, p.country, p.profile_url, \
                 p.status, p.first_seen, p.last_updated, p.last_checked, p.missing_since \
                 FROM persons p WHERE p.id = ?1",
                params![id],
                |r| {
                    Ok(PersonListItem {
                        id: r.get(0)?,
                        code: r.get(1)?,
                        source_id: r.get(2)?,
                        pib: r.get(3)?,
                        ipn: r.get(4)?,
                        dob: r.get(5)?,
                        category: r.get(6)?,
                        organization: r.get(7)?,
                        country: r.get(8)?,
                        profile_url: r.get(9)?,
                        status: r.get(10)?,
                        first_seen: r.get(11)?,
                        last_updated: r.get(12)?,
                        last_checked: r.get(13)?,
                        missing_since: r.get(14)?,
                        position: String::new(),
                        positions_count: 0,
                        related_names: Vec::new(),
                    })
                },
            )
            .optional()
            .map_err(sql_err("Не вдалося прочитати реєстр"))?;
        Ok(item.map(|mut it| {
            it.position = summary.display().to_string();
            it.positions_count = summary.count;
            it.related_names = load_relation_names_for(conn, &[it.id]).ok().and_then(|mut m| m.remove(&it.id)).unwrap_or_default();
            it
        }))
    }

    pub fn registry_stats(&self, today_start: i64) -> Result<RegistryStats, String> {
        let conn = self.conn.lock().unwrap();
        let total: i64 = conn.query_row("SELECT COUNT(*) FROM persons", [], |r| r.get(0)).map_err(sql_err("Не вдалося порахувати реєстр"))?;
        let missing: i64 = conn
            .query_row("SELECT COUNT(*) FROM persons WHERE status = 'missing'", [], |r| r.get(0))
            .map_err(sql_err("Не вдалося порахувати реєстр"))?;
        let new_today: i64 = conn
            .query_row("SELECT COUNT(*) FROM persons WHERE first_seen >= ?1", params![today_start], |r| r.get(0))
            .map_err(sql_err("Не вдалося порахувати реєстр"))?;
        let updated_today: i64 = conn
            .query_row(
                "SELECT COUNT(DISTINCT c.person_id) FROM changes c JOIN persons p ON p.id = c.person_id \
                 WHERE c.at >= ?1 AND p.first_seen < ?1 AND c.action IN ('updated','restored','position_added','position_removed')",
                params![today_start],
                |r| r.get(0),
            )
            .map_err(sql_err("Не вдалося порахувати реєстр"))?;
        let last_sync_at = conn
            .query_row("SELECT value FROM meta WHERE key = 'last_sync_at'", [], |r| r.get::<_, String>(0))
            .optional()
            .ok()
            .flatten()
            .and_then(|s| s.parse::<i64>().ok());
        Ok(RegistryStats { total, new_today, updated_today, missing, last_sync_at })
    }

    fn change_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<ChangeItem> {
        Ok(ChangeItem {
            id: r.get(0)?,
            at: r.get(1)?,
            run_id: r.get(2)?,
            person_id: r.get(3)?,
            person_code: r.get(4)?,
            pib: r.get(5)?,
            source_id: r.get(6)?,
            action: r.get(7)?,
            field: r.get(8)?,
            old_value: r.get(9)?,
            new_value: r.get(10)?,
        })
    }

    pub fn changes_page(&self, f: &ChangeFilter) -> Result<(Vec<ChangeItem>, i64), String> {
        let conn = self.conn.lock().unwrap();
        let action = f.action.trim().to_string();
        let q = f.q.trim().to_string();
        let like = format!("%{}%", q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
        let pid = f.person_id.unwrap_or(0);
        let where_sql = "WHERE (?1 = '' OR c.action = ?1) AND (?2 = 0 OR c.person_id = ?2) \
             AND (?3 = '' OR p.pib LIKE ?4 ESCAPE '\\' OR p.code LIKE ?4 ESCAPE '\\' OR c.old_value LIKE ?4 ESCAPE '\\' \
                  OR c.new_value LIKE ?4 ESCAPE '\\' OR c.field LIKE ?4 ESCAPE '\\')";
        let count_sql = format!("SELECT COUNT(*) FROM changes c JOIN persons p ON p.id = c.person_id {where_sql}");
        let total: i64 = conn
            .query_row(&count_sql, params![action, pid, q, like], |r| r.get(0))
            .map_err(sql_err("Не вдалося порахувати журнал змін"))?;
        let sql = format!(
            "SELECT c.id, c.at, c.run_id, c.person_id, p.code, p.pib, c.source_id, c.action, c.field, c.old_value, c.new_value \
             FROM changes c JOIN persons p ON p.id = c.person_id {where_sql} ORDER BY c.at DESC, c.id DESC LIMIT ?5 OFFSET ?6"
        );
        let mut stmt = conn.prepare(&sql).map_err(sql_err("Не вдалося прочитати журнал змін"))?;
        let rows = stmt
            .query_map(params![action, pid, q, like, f.limit, f.offset], Self::change_from_row)
            .map_err(sql_err("Не вдалося прочитати журнал змін"))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(sql_err("Не вдалося прочитати журнал змін"))?);
        }
        Ok((out, total))
    }

    pub fn list_related(&self) -> Result<Vec<RelatedItem>, String> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT r.id, r.kind, r.name, r.relation, r.note, r.source_url, r.created_at, r.updated_at, \
                 (SELECT rl.person_id FROM related_links rl WHERE rl.related_id = r.id ORDER BY rl.person_id LIMIT 1) AS person_id, \
                 COALESCE((SELECT p.code FROM related_links rl JOIN persons p ON p.id = rl.person_id WHERE rl.related_id = r.id ORDER BY rl.person_id LIMIT 1), '') AS person_code, \
                 COALESCE((SELECT p.pib FROM related_links rl JOIN persons p ON p.id = rl.person_id WHERE rl.related_id = r.id ORDER BY rl.person_id LIMIT 1), '') AS person_pib \
                 FROM related r ORDER BY r.id DESC",
            )
            .map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?;
        let rows = stmt
            .query_map([], related_from_row)
            .map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(sql_err("Не вдалося прочитати пов’язаних осіб"))?);
        }
        Ok(out)
    }

    pub fn related_for_person(&self, person_id: i64) -> Result<Vec<RelatedItem>, String> {
        let all = self.list_related()?;
        Ok(all.into_iter().filter(|r| r.person_id == Some(person_id)).collect())
    }

    pub fn get_person_card(&self, id: i64) -> Result<Option<serde_json::Value>, String> {
        let conn = self.conn.lock().unwrap();
        let Some(person) = Self::person_item_by_id_conn(&conn, id)? else {
            return Ok(None);
        };

        let (snapshot_kind, snapshot_section): (String, String) = conn
            .query_row("SELECT snapshot_kind, snapshot_section FROM persons WHERE id = ?1", params![id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .map_err(sql_err("Не вдалося прочитати реєстр"))?;

        let positions: Vec<PositionItem> = {
            let mut stmt = conn
                .prepare(
                    "SELECT id, title, active, first_seen, last_seen, organization, org_code, start_date, end_date \
                     FROM positions WHERE person_id = ?1 ORDER BY active DESC, id ASC",
                )
                .map_err(sql_err("Не вдалося прочитати посади"))?;
            let rows = stmt
                .query_map(params![id], |r| {
                    let title: String = r.get(1)?;
                    let organization: String = r.get(5)?;
                    let full_title = full_position_title(&title, &organization);
                    Ok(PositionItem {
                        id: r.get(0)?,
                        title,
                        organization,
                        org_code: r.get(6)?,
                        start_date: r.get(7)?,
                        end_date: r.get(8)?,
                        full_title,
                        active: r.get::<_, i64>(2)? != 0,
                        first_seen: r.get(3)?,
                        last_seen: r.get(4)?,
                    })
                })
                .map_err(sql_err("Не вдалося прочитати посади"))?;
            let mut v = Vec::new();
            for r in rows {
                v.push(r.map_err(sql_err("Не вдалося прочитати посади"))?);
            }
            v
        };

        let checks: Vec<CheckItem> = {
            let mut stmt = conn
                .prepare(
                    "SELECT pc.run_id, pc.checked_at, COALESCE(sr.status, 'done'), COALESCE(sr.trigger, '') \
                     FROM person_checks pc LEFT JOIN sync_runs sr ON sr.id = pc.run_id \
                     WHERE pc.person_id = ?1 ORDER BY pc.checked_at DESC, pc.id DESC",
                )
                .map_err(sql_err("Не вдалося прочитати перевірки"))?;
            let rows = stmt
                .query_map(params![id], |r| {
                    Ok(CheckItem {
                        run_id: r.get(0)?,
                        checked_at: r.get(1)?,
                        run_status: r.get(2)?,
                        trigger: r.get(3)?,
                    })
                })
                .map_err(sql_err("Не вдалося прочитати перевірки"))?;
            let mut v = Vec::new();
            for r in rows {
                v.push(r.map_err(sql_err("Не вдалося прочитати перевірки"))?);
            }
            v
        };

        let changes: Vec<ChangeItem> = {
            let mut stmt = conn
                .prepare(
                    "SELECT c.id, c.at, c.run_id, c.person_id, p.code, p.pib, c.source_id, c.action, c.field, c.old_value, c.new_value \
                     FROM changes c JOIN persons p ON p.id = c.person_id WHERE c.person_id = ?1 \
                     ORDER BY c.at DESC, c.id DESC LIMIT 500",
                )
                .map_err(sql_err("Не вдалося прочитати журнал змін"))?;
            let rows = stmt
                .query_map(params![id], Self::change_from_row)
                .map_err(sql_err("Не вдалося прочитати журнал змін"))?;
            let mut v = Vec::new();
            for r in rows {
                v.push(r.map_err(sql_err("Не вдалося прочитати журнал змін"))?);
            }
            v
        };
        let relations: Vec<serde_json::Value> = {
            let stored = load_relations_for(&conn, id)?;
            let mut out = Vec::with_capacity(stored.len());
            let mut stmt = conn
                .prepare("SELECT id, code, pib FROM persons WHERE source_id = ?1 AND pib_norm = ?2 ORDER BY id LIMIT 2")
                .map_err(sql_err("Не вдалося прочитати реєстр"))?;
            for rel in stored {
                let norm = normalize_pib(&rel.name);
                let mut linked: Option<(i64, String, String)> = None;
                if !norm.is_empty() {
                    let rows: Vec<(i64, String, String)> = stmt
                        .query_map(params![person.source_id, norm], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                        .map_err(sql_err("Не вдалося прочитати реєстр"))?
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(sql_err("Не вдалося прочитати реєстр"))?;
                    if rows.len() == 1 {
                        linked = rows.into_iter().next();
                    }
                }
                out.push(serde_json::json!({
                    "name": rel.name,
                    "position": rel.position,
                    "organization": rel.organization,
                    "raw": rel.raw,
                    "person_id": linked.as_ref().map(|l| l.0),
                    "person_code": linked.as_ref().map(|l| l.1.clone()).unwrap_or_default(),
                    "person_pib": linked.as_ref().map(|l| l.2.clone()).unwrap_or_default(),
                }));
            }
            out
        };
        drop(conn);
        let related = self.related_for_person(id)?;

        Ok(Some(serde_json::json!({
            "id": person.id,
            "code": person.code,
            "source_id": person.source_id,
            "pib": person.pib,
            "ipn": person.ipn,
            "dob": person.dob,
            "category": person.category,
            "organization": person.organization,
            "country": person.country,
            "profile_url": person.profile_url,
            "status": person.status,
            "first_seen": person.first_seen,
            "last_updated": person.last_updated,
            "last_checked": person.last_checked,
            "missing_since": person.missing_since,
            "position": person.position,
            "positions_count": person.positions_count,
            "snapshot_kind": snapshot_kind,
            "snapshot_section": snapshot_section,
            "positions": positions,
            "checks": checks,
            "changes": changes,
            "related": related,
            "relations": relations,
        })))
    }

    // -----------------------------------------------------------------------
    // Related persons / companies (manual CRUD)

    pub fn create_related(&self, input: &RelatedInput, now: i64) -> Result<RelatedItem, String> {
        let input = &input.cleaned();
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction().map_err(sql_err("Не вдалося створити запис"))?;
        tx.execute(
            "INSERT INTO related (kind, name, relation, note, source_url, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            params![input.kind, input.name, input.relation, input.note, input.source_url, now],
        )
        .map_err(sql_err("Не вдалося створити запис"))?;
        let id = tx.last_insert_rowid();
        if let Some(pid) = input.person_id {
            tx.execute("INSERT OR IGNORE INTO related_links (related_id, person_id) VALUES (?1, ?2)", params![id, pid])
                .map_err(sql_err("Не вдалося прив’язати запис до ПЕП"))?;
        }
        tx.commit().map_err(sql_err("Не вдалося зберегти запис"))?;
        drop(conn);
        self.list_related()?
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(|| "Не вдалося прочитати створений запис".to_string())
    }

    pub fn update_related(&self, id: i64, input: &RelatedInput, now: i64) -> Result<Option<RelatedItem>, String> {
        let input = &input.cleaned();
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction().map_err(sql_err("Не вдалося оновити запис"))?;
        let changed = tx
            .execute(
                "UPDATE related SET kind = ?1, name = ?2, relation = ?3, note = ?4, source_url = ?5, updated_at = ?6 WHERE id = ?7",
                params![input.kind, input.name, input.relation, input.note, input.source_url, now, id],
            )
            .map_err(sql_err("Не вдалося оновити запис"))?;
        if changed == 0 {
            return Ok(None);
        }
        tx.execute("DELETE FROM related_links WHERE related_id = ?1", params![id])
            .map_err(sql_err("Не вдалося оновити прив’язку"))?;
        if let Some(pid) = input.person_id {
            tx.execute("INSERT OR IGNORE INTO related_links (related_id, person_id) VALUES (?1, ?2)", params![id, pid])
                .map_err(sql_err("Не вдалося прив’язати запис до ПЕП"))?;
        }
        tx.commit().map_err(sql_err("Не вдалося зберегти запис"))?;
        drop(conn);
        Ok(self.list_related()?.into_iter().find(|r| r.id == id))
    }

    pub fn delete_related(&self, id: i64) -> Result<bool, String> {
        let conn = self.conn.lock().unwrap();
        let n = conn.execute("DELETE FROM related WHERE id = ?1", params![id]).map_err(sql_err("Не вдалося видалити запис"))?;
        Ok(n > 0)
    }

    // -----------------------------------------------------------------------
    // Backups (VACUUM INTO; auto copies are pruned per prefix)

    pub fn backups_list(&self) -> Vec<BackupInfo> {
        let mut out: Vec<BackupInfo> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&self.backups_dir) {
            for e in rd.flatten() {
                let p = e.path();
                let Some(name) = p.file_name().and_then(|s| s.to_str()).map(|s| s.to_string()) else { continue };
                if !name.ends_with(".db") || !is_backup_name(&name) {
                    continue;
                }
                let Ok(meta) = e.metadata() else { continue };
                let created_at = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0);
                out.push(BackupInfo { name, bytes: meta.len(), created_at });
            }
        }
        out.sort_by(|a, b| b.name.cmp(&a.name));
        out
    }

    pub fn create_backup_at(&self, now: i64) -> Result<BackupInfo, String> {
        self.create_named_backup("registry", now)
    }

    /// Creates a backup named `<prefix>-<stamp>.db` and prunes older copies of
    /// the same prefix (`registry` keeps 10, safety copies keep fewer).
    pub fn create_named_backup(&self, prefix: &str, now: i64) -> Result<BackupInfo, String> {
        std::fs::create_dir_all(&self.backups_dir).map_err(|e| format!("Не вдалося створити теку резервних копій: {e}"))?;
        let dt = chrono::Local
            .timestamp_millis_opt(now)
            .single()
            .unwrap_or_else(chrono::Local::now);
        let stamp = dt.format("%Y%m%d-%H%M%S-%3f").to_string();
        let mut name = format!("{prefix}-{stamp}.db");
        let mut n = 2;
        while self.backups_dir.join(&name).exists() {
            name = format!("{prefix}-{stamp}-{n}.db");
            n += 1;
            if n > 999 {
                return Err("Не вдалося підібрати ім’я резервної копії".into());
            }
        }
        let path = self.backups_dir.join(&name);
        {
            let conn = self.conn.lock().unwrap();
            conn.execute("VACUUM INTO ?1", params![path.display().to_string()])
                .map_err(|e| format!("Не вдалося створити резервну копію: {e}"))?;
        }
        let keep = match prefix {
            "registry" => MAX_BACKUPS,
            "pre-migration" => MAX_PRE_MIGRATION_BACKUPS,
            "pre-import" => MAX_PRE_IMPORT_BACKUPS,
            "pre-restore" => MAX_PRE_RESTORE_BACKUPS,
            _ => MAX_BACKUPS,
        };
        prune_backups(&self.backups_dir, &format!("{prefix}-"), keep);
        let meta = std::fs::metadata(&path).map_err(|e| format!("Не вдалося прочитати резервну копію: {e}"))?;
        Ok(BackupInfo { name, bytes: meta.len(), created_at: now })
    }

    pub fn create_backup_now(&self) -> Result<BackupInfo, String> {
        self.create_backup_at(chrono::Local::now().timestamp_millis())
    }
}

fn is_backup_name(name: &str) -> bool {
    ["registry-", "pre-migration-", "pre-import-", "pre-restore-"].iter().any(|p| name.starts_with(p))
}

fn prune_backups(dir: &Path, prefix: &str, keep: usize) {
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if let Some(fname) = p.file_name().and_then(|s| s.to_str()).map(|s| s.to_string()) {
                if fname.starts_with(prefix) && fname.ends_with(".db") {
                    files.push((fname, p));
                }
            }
        }
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, p) in files.into_iter().skip(keep) {
        let _ = std::fs::remove_file(p);
    }
}

fn schema_version_conn(conn: &Connection) -> Option<String> {
    let has_meta: i64 = conn
        .query_row("SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'meta'", [], |r| r.get(0))
        .ok()?;
    if has_meta == 0 {
        return None;
    }
    conn.query_row("SELECT value FROM meta WHERE key = 'schema_version'", [], |r| r.get::<_, String>(0))
        .optional()
        .ok()
        .flatten()
}

fn related_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<RelatedItem> {
    let id: i64 = r.get(0)?;
    Ok(RelatedItem {
        id,
        code: format!("REL-{id:06}"),
        kind: r.get(1)?,
        name: r.get(2)?,
        relation: r.get(3)?,
        note: r.get(4)?,
        source_url: r.get(5)?,
        created_at: r.get(6)?,
        updated_at: r.get(7)?,
        person_id: r.get(8)?,
        person_code: r.get(9)?,
        person_pib: r.get(10)?,
    })
}
