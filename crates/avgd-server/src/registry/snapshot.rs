//! Offline NACP PEP snapshot import (XML export of the Ukrainian NACP
//! "ShortPEP" registry, `personlist` format).
//!
//! Every `<person>` block that carries a personal name (`prizv` / `fname`)
//! becomes a registry record — current public officials, persons who ceased
//! performing public functions (sections 19/20), persons who lost the status
//! and family members / related persons. Blocks without a personal name
//! (legal entities, foreign organisations) are skipped.
//!
//! The mapping is intentionally self-contained: positions, organisations,
//! categories and countries are taken from each person's `bio`, while the
//! record identity is the NACP id (`nazk:<id>`), so re-imports update the same
//! records even when a person was renamed.

use crate::registry::db::{
    collapse_ws, MappedPosition, MappedRelation, MappedRow, RegistryDb, RunTotals, SourceApply, SourceMeta,
};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

pub const SNAPSHOT_SOURCE_ID: &str = "nazk-shortpep";
pub const SNAPSHOT_NAME_UK: &str = "НАЗК PEP (знімок 02.2025)";
pub const SNAPSHOT_NAME_EN: &str = "NACP PEP (snapshot 02.2025)";
pub const SNAPSHOT_DESCRIPTION_UK: &str =
    "Офлайн-знімок реєстру НАЗК (XML, лютий 2025). Лише читання: посади, категорії та країни беруться з файлу.";
pub const SNAPSHOT_DESCRIPTION_EN: &str =
    "Offline snapshot of the NACP PEP registry (XML, February 2025). Read-only: positions, categories and countries come from the file.";
/// Upper bound for the uploaded XML file (the reference snapshot is ~69 MB).
pub const SNAPSHOT_MAX_BYTES: usize = 128 * 1024 * 1024;

/// Categories stored in `persons.category` (must match `DisplayLabels`).
pub const CAT_NATIONAL: &str = "national";
pub const CAT_INTERNATIONAL: &str = "international";
pub const CAT_FOREIGN: &str = "foreign";
pub const CAT_RELATED: &str = "related";

/// What kind of person a `<person>` block describes. Not persisted; used for
/// parsing rules and diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersonKind {
    /// Public figure currently performing public functions (sections 18, 5, 2 …).
    Public,
    /// Family member (sections 6, 7, 8, 9, 99 with bio line "Член сім'ї").
    Family,
    /// Related person (sections 9, 6, 99 … with bio line "Пов'язана особа").
    Related,
    /// Lost the status of a public figure ("Особи, що втратили статус політично значущої особи").
    LostPublic,
    /// Lost the status of a close / related person.
    LostRelated,
    /// Unrecognised bio layout; mapped to `related` unless the section says otherwise.
    Unknown,
}

/// Stable machine name of the person kind stored in `persons.snapshot_kind`.
pub fn kind_name(kind: PersonKind) -> &'static str {
    match kind {
        PersonKind::Public => "Public",
        PersonKind::Family => "Family",
        PersonKind::Related => "Related",
        PersonKind::LostPublic => "LostPublic",
        PersonKind::LostRelated => "LostRelated",
        PersonKind::Unknown => "Unknown",
    }
}

impl PersonKind {
    pub fn is_lost(self) -> bool {
        matches!(self, PersonKind::LostPublic | PersonKind::LostRelated)
    }
}

#[derive(Clone, Debug, Default)]
pub struct ParsedSnapshot {
    pub rows: Vec<MappedRow>,
    /// Total `<person>` blocks found in the file.
    pub total_blocks: usize,
    /// Blocks without `prizv`/`fname` (legal entities, foreign organisations).
    pub skipped_non_person: usize,
    /// Blocks without a usable `<id>`.
    pub skipped_no_id: usize,
    /// Blocks whose `<id>` already appeared earlier (first one wins).
    pub duplicate_ids: usize,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct ImportSummary {
    pub run_id: i64,
    pub source_id: String,
    pub rows: i64,
    pub positions: i64,
    pub active_positions: i64,
    pub new_count: i64,
    pub updated_count: i64,
    pub verified_count: i64,
    pub missing_count: i64,
    pub positions_added: i64,
    pub positions_removed: i64,
    pub changes_count: i64,
    pub skipped_non_person: i64,
    pub duration_ms: i64,
    pub imported_at: i64,
}

/// Maps a numbered bio section to a registry category.
pub fn category_for_section(section: &str) -> Option<&'static str> {
    match section {
        "18" | "19" | "20" => Some(CAT_NATIONAL),
        "5" => Some(CAT_INTERNATIONAL),
        "2" => Some(CAT_FOREIGN),
        "6" | "7" | "8" | "9" | "10" | "12" | "14" | "15" | "99" => Some(CAT_RELATED),
        _ => None,
    }
}

#[derive(Clone, Debug)]
struct ParsedPosition {
    title: String,
    organization: String,
    org_code: String,
    start: String,
    end: String,
    active: bool,
}

/// Result of reading one person's `bio` text.
#[derive(Clone, Debug)]
pub struct ParsedBio {
    pub country: String,
    pub kind: PersonKind,
    /// Register section from the bio (kept for diagnostics and tests).
    #[allow(dead_code)]
    pub section: String,
    pub category: String,
    /// Person ceased performing public functions or lost the status.
    #[allow(dead_code)]
    pub ceased: bool,
    pub organization: String,
    pub positions: Vec<MappedPosition>,
    /// Entries of the "Особа пов’язана з:" block in source order.
    pub relations: Vec<MappedRelation>,
}

#[derive(Default)]
struct RawPerson {
    id: String,
    name: String,
    prizv: String,
    fname: String,
    birth: String,
    bio: String,
}

// ---------------------------------------------------------------------------
// XML scanning (the snapshot is a flat `<personlist><person>…</person>…` file)

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        let tail = &rest[pos..];
        let semi = tail.find(';').filter(|&i| i <= 12);
        let rep = semi.and_then(|semi| {
            let ent = &tail[1..semi];
            let c = match ent {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => {
                    if let Some(hex) = ent.strip_prefix("#x").or_else(|| ent.strip_prefix("#X")) {
                        u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
                    } else if let Some(dec) = ent.strip_prefix('#') {
                        dec.parse::<u32>().ok().and_then(char::from_u32)
                    } else {
                        None
                    }
                }
            };
            c.map(|c| (c, semi))
        });
        match rep {
            Some((c, semi)) => {
                out.push(c);
                rest = &tail[semi + 1..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn normalize_text(s: &str) -> String {
    decode_entities(s).replace("\r\n", "\n").replace('\r', "\n")
}

/// Reads the known leaf fields of one `<person>` block. Unknown tags are
/// ignored; values may span several lines (the `bio` field does).
fn scan_person_block(block: &str, out: &mut RawPerson) {
    let mut i = 0usize;
    while let Some(rel) = block[i..].find('<') {
        let start = i + rel;
        let Some(gt_rel) = block[start..].find('>') else { break };
        let gt = start + gt_rel;
        let inside = &block[start + 1..gt];
        if inside.is_empty() || inside.starts_with('!') || inside.starts_with('?') || inside.starts_with('/') {
            i = gt + 1;
            continue;
        }
        let self_closing = inside.ends_with('/');
        let tag = inside.trim_end_matches('/').split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or("");
        if self_closing || tag.is_empty() {
            i = gt + 1;
            continue;
        }
        let close = format!("</{tag}>");
        let Some(close_rel) = block[gt + 1..].find(&close) else {
            i = gt + 1;
            continue;
        };
        let content = &block[gt + 1..gt + 1 + close_rel];
        let slot = match tag {
            "id" => Some(&mut out.id),
            "name" => Some(&mut out.name),
            "prizv" => Some(&mut out.prizv),
            "fname" => Some(&mut out.fname),
            "birth" => Some(&mut out.birth),
            "bio" => Some(&mut out.bio),
            _ => None,
        };
        if let Some(slot) = slot {
            if slot.is_empty() {
                *slot = normalize_text(content);
            }
        }
        i = gt + 1 + close_rel + close.len();
    }
}

// ---------------------------------------------------------------------------
// Bio parsing

/// `"Країна: Україна"` → `Some("Україна")`; tolerates spaces before the colon.
fn strip_label<'a>(line: &'a str, label: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(label)?;
    let rest = rest.trim_start();
    rest.strip_prefix(':')
}

/// First line that starts with a 1–2 digit section number followed by a dot.
fn numbered_section(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 || i > 2 || bytes.get(i) != Some(&b'.') {
        return None;
    }
    line[..i].parse::<u32>().ok().map(|n| n.to_string())
}

fn fold_apostrophes(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{2019}' | '\u{2018}' | '\u{02bc}' | '\u{201b}' | '`' => '\'',
            _ => c,
        })
        .collect()
}

fn classify_kind(kind_line: &str) -> PersonKind {
    let k = fold_apostrophes(kind_line.trim());
    if k.starts_with("Особи, що втратили статус") {
        if k.contains("політично значущої") {
            PersonKind::LostPublic
        } else {
            PersonKind::LostRelated
        }
    } else if k.starts_with("Публічний діяч") {
        PersonKind::Public
    } else if k.starts_with("Член сім'ї") || k.starts_with("Члени сім'ї") {
        PersonKind::Family
    } else if k.starts_with("Пов'язана особа") || k.starts_with("Пов'язані особи") {
        PersonKind::Related
    } else {
        PersonKind::Unknown
    }
}

/// Category fallback when the numbered section is missing or unknown:
/// derived from the bio line that names the person type.
fn category_from_kind(kind: PersonKind) -> &'static str {
    match kind {
        PersonKind::Public | PersonKind::LostPublic => CAT_NATIONAL,
        PersonKind::Family | PersonKind::Related | PersonKind::LostRelated | PersonKind::Unknown => CAT_RELATED,
    }
}

/// `dd.mm.yyyy` / `dd/mm/yyyy` → `yyyy-mm-dd`; ISO input is normalised;
/// anything else is kept as-is (never fails the import).
pub fn dob_to_iso(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() {
        return String::new();
    }
    let parts: Vec<&str> = s.split(['.', '/', '-']).collect();
    if parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())) {
        let (y, m, d) = if parts[0].len() == 4 {
            (parts[0], parts[1], parts[2])
        } else if parts[2].len() == 4 {
            (parts[2], parts[1], parts[0])
        } else {
            return s.to_string();
        };
        let (Ok(y), Ok(m), Ok(d)) = (y.parse::<u32>(), m.parse::<u32>(), d.parse::<u32>()) else {
            return s.to_string();
        };
        if (1..=12).contains(&m) && (1..=31).contains(&d) {
            return format!("{y:04}-{m:02}-{d:02}");
        }
    }
    s.to_string()
}

/// Picks the organisation of the person's current position (active with the
/// latest start date), falling back to the most recent position overall.
fn choose_organization(positions: &[ParsedPosition]) -> String {
    let key = |p: &ParsedPosition| -> String {
        if !p.end.is_empty() { p.end.clone() } else { p.start.clone() }
    };
    let mut best: Option<&ParsedPosition> = None;
    for p in positions.iter().filter(|p| p.active) {
        let better = match best {
            None => true,
            Some(b) => p.start >= b.start,
        };
        if better {
            best = Some(p);
        }
    }
    if best.is_none() {
        for p in positions {
            let better = match best {
                None => true,
                Some(b) => {
                    let (pk, bk) = (key(p), key(b));
                    pk > bk || (pk == bk && p.start >= b.start)
                }
            };
            if better {
                best = Some(p);
            }
        }
    }
    best.map(|p| p.organization.clone()).unwrap_or_default()
}

/// `Особа пов'язана з:` label (apostrophes folded before matching). Returns
/// the text after the colon (the label may share a line with the first entry).
fn relation_label_rest(line: &str) -> Option<String> {
    let folded = fold_apostrophes(line);
    let rest = folded.strip_prefix("Особа пов'язана з")?;
    let rest = rest.trim_start().strip_prefix(':')?;
    Some(rest.trim().to_string())
}

/// Lines that end the related-persons block.
fn is_relation_stop(line: &str) -> bool {
    let low = fold_apostrophes(line);
    if low.starts_with("Відомості про роботу")
        || low.starts_with("Місце роботи")
        || low.starts_with("Країна")
        || low.starts_with("Втратив")
        || low.starts_with("Втратила")
        || numbered_section(line).is_some()
    {
        return true;
    }
    // A bare "Label:" line (no comma/semicolon → not a person entry).
    low.trim_end().ends_with(':') && !line.contains(',') && !line.contains(';')
}

fn starts_lowercase(s: &str) -> bool {
    s.chars().find(|c| c.is_alphabetic()).map(|c| c.is_lowercase()).unwrap_or(false)
}

/// "2–4 capitalized words then a comma before any `;`" — looks like the start
/// of a new related person rather than a hard-wrapped continuation.
fn looks_like_new_relation(s: &str) -> bool {
    let head = match s.find(';') {
        Some(p) => &s[..p],
        None => s,
    };
    let Some(comma) = head.find(',') else { return false };
    let words: Vec<&str> = head[..comma].split_whitespace().collect();
    if !(2..=4).contains(&words.len()) {
        return false;
    }
    words.iter().all(|w| w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false))
}

/// Heuristic for hard-wrapped lines inside the related-persons block.
fn is_relation_continuation(prev: &str, cur: &str) -> bool {
    if starts_lowercase(cur) {
        return true;
    }
    if prev.trim_end().ends_with(',') {
        return true;
    }
    if !prev.contains(';') {
        return !looks_like_new_relation(cur);
    }
    if !cur.contains(',') {
        let has_lower = cur.chars().any(|c| c.is_lowercase());
        let has_upper = cur.chars().any(|c| c.is_uppercase());
        let all_caps = has_upper && !has_lower;
        let first = cur.chars().next().unwrap_or(' ');
        let special = matches!(first, '"' | '\'' | '«' | '“' | '„' | '(' | '[' | '{') || first.is_ascii_digit();
        let single_word = cur.split_whitespace().count() == 1;
        if all_caps || special || single_word {
            return true;
        }
    }
    false
}

/// Parses one related-person line: "ПІБ, посада; організація". Tolerates
/// missing `;` (name + position only) and missing position (e.g. notes or
/// foreign officials listed by office).
fn parse_relation_entry(raw: &str) -> Option<MappedRelation> {
    let raw = collapse_ws(raw);
    if raw.is_empty() {
        return None;
    }
    let (left, organization) = match raw.find(';') {
        Some(p) => (raw[..p].trim(), collapse_ws(&raw[p + 1..])),
        None => (raw.as_str(), String::new()),
    };
    let (name, position) = match left.find(',') {
        Some(p) => (collapse_ws(&left[..p]), collapse_ws(&left[p + 1..])),
        None => (collapse_ws(left), String::new()),
    };
    Some(MappedRelation { name, position, organization, raw })
}

/// Reads the "Особа пов'язана з:" block of one bio.
fn parse_relations(lines: &[&str]) -> Vec<MappedRelation> {
    let Some(idx) = lines.iter().position(|ln| relation_label_rest(ln).is_some()) else {
        return Vec::new();
    };
    let mut body: Vec<String> = Vec::new();
    if let Some(rest) = relation_label_rest(lines[idx]) {
        if !rest.is_empty() {
            body.push(rest);
        }
    }
    for ln in &lines[idx + 1..] {
        if is_relation_stop(ln) {
            break;
        }
        body.push((*ln).to_string());
    }
    let mut entries: Vec<String> = Vec::new();
    for line in body {
        let line = collapse_ws(&line);
        if line.is_empty() {
            continue;
        }
        if let Some(prev) = entries.last_mut() {
            if is_relation_continuation(prev, &line) {
                prev.push(' ');
                prev.push_str(&line);
                continue;
            }
        }
        entries.push(line);
    }
    entries.into_iter().filter_map(|raw| parse_relation_entry(&raw)).collect()
}

/// Parses the `bio` text of one person. `bio` lines are: country, person type
/// / lost-status line, numbered section, optional "Особа пов'язана з:" block,
/// optional work history (`Місце роботи:` + `Код місця роботи:` +
/// `Дата початку: … Дата завершення: …`), optional "Втратив статус …" line.
pub fn parse_bio(bio: &str) -> ParsedBio {
    let lines: Vec<&str> = bio.lines().map(str::trim).filter(|l| !l.is_empty()).collect();

    // Country and the person-type line that follows it.
    let mut country = String::new();
    let mut country_idx: Option<usize> = None;
    for (i, ln) in lines.iter().enumerate() {
        if let Some(rest) = strip_label(ln, "Країна") {
            country = collapse_ws(rest);
            country_idx = Some(i);
            break;
        }
    }
    let kind_line = match country_idx {
        Some(i) => lines.get(i + 1).copied().unwrap_or(""),
        None => lines.first().copied().unwrap_or(""),
    };
    let kind = classify_kind(kind_line);

    // First numbered line = section of the register.
    let section = lines.iter().find_map(|ln| numbered_section(ln)).unwrap_or_default();

    // Category: lost-status lines are authoritative for lost persons; for
    // everyone else the numbered section wins, with the person-type line as a
    // fallback when the section is missing or unknown ("glitched" records).
    let category = if kind.is_lost() {
        category_from_kind(kind).to_string()
    } else {
        match category_for_section(&section) {
            Some(c) => c.to_string(),
            None => category_from_kind(kind).to_string(),
        }
    };

    let ceased = kind.is_lost() || matches!(section.as_str(), "19" | "20");

    // Positions from the work history.
    let mut positions: Vec<ParsedPosition> = Vec::new();
    let mut by_key: HashMap<(String, String), usize> = HashMap::new();
    let mut i = 0usize;
    while i < lines.len() {
        let Some(rest) = strip_label(lines[i], "Місце роботи") else {
            i += 1;
            continue;
        };
        let text = collapse_ws(rest);
        if text.is_empty() {
            i += 1;
            continue;
        }
        let (title, organization) = match text.find(';') {
            Some(p) => (collapse_ws(&text[..p]), collapse_ws(&text[p + 1..])),
            None => (text.clone(), String::new()),
        };
        if title.is_empty() && organization.is_empty() {
            i += 1;
            continue;
        }
        // Workplace code and dates: the lines after the job line ("Код місця
        // роботи:" may be absent, dates may be split across two lines).
        let mut org_code = String::new();
        let mut start = String::new();
        let mut end = String::new();
        let mut j = i + 1;
        let mut looked = 0;
        while j < lines.len() && looked < 3 {
            let l = lines[j];
            if l.starts_with("Місце роботи") || l.starts_with("Відомості про роботу") {
                break;
            }
            if let Some(c) = strip_label(l, "Код місця роботи") {
                org_code = collapse_ws(c);
                j += 1;
                looked += 1;
                continue;
            }
            if let Some(d) = strip_label(l, "Дата початку") {
                match d.find("Дата завершення") {
                    Some(p) => {
                        start = d[..p].trim().to_string();
                        end = d[p + "Дата завершення".len()..].trim_start().strip_prefix(':').unwrap_or("").trim().to_string();
                    }
                    None => {
                        start = d.trim().to_string();
                        if let Some(next) = lines.get(j + 1) {
                            if let Some(e) = strip_label(next, "Дата завершення") {
                                end = e.trim().to_string();
                            }
                        }
                    }
                }
                break;
            }
            if let Some(e) = strip_label(l, "Дата завершення") {
                end = e.trim().to_string();
                break;
            }
            break;
        }
        i += 1;
        let start = dob_to_iso(&start);
        let end = dob_to_iso(&end);

        // A position is current when it has no end date and the person still
        // holds the status (not ceased, not lost).
        let active = !ceased && end.is_empty();
        // The same title in different institutions is a different position;
        // repeated periods of the same (title, institution) merge into one.
        let key = (title.clone(), organization.to_lowercase());
        if let Some(&idx) = by_key.get(&key) {
            let e = &mut positions[idx];
            if e.start.is_empty() || (!start.is_empty() && start < e.start) {
                e.start = start;
            }
            if end.is_empty() {
                if active {
                    e.end.clear();
                }
            } else if (e.end.is_empty() && !e.active) || (!e.end.is_empty() && end > e.end) {
                e.end = end;
            }
            if active {
                e.active = true;
            }
            if e.org_code.is_empty() && !org_code.is_empty() {
                e.org_code = org_code;
            }
            continue;
        }
        by_key.insert(key, positions.len());
        positions.push(ParsedPosition { title, organization, org_code, start, end, active });
    }

    // Chronological order (by end date, then start date) so that the most
    // recent position is stored last and becomes the default fallback title
    // for archived records.
    positions.sort_by(|a, b| {
        let ka = (if !a.end.is_empty() { a.end.as_str() } else { a.start.as_str() }, a.start.as_str());
        let kb = (if !b.end.is_empty() { b.end.as_str() } else { b.start.as_str() }, b.start.as_str());
        ka.cmp(&kb)
    });

    let organization = choose_organization(&positions);
    let mapped = positions
        .iter()
        .map(|p| MappedPosition {
            title: p.title.clone(),
            organization: p.organization.clone(),
            org_code: p.org_code.clone(),
            start: p.start.clone(),
            end: p.end.clone(),
            active: p.active,
        })
        .collect();
    let relations = parse_relations(&lines);

    ParsedBio {
        country,
        kind,
        section,
        category,
        ceased,
        organization,
        positions: mapped,
        relations,
    }
}

fn build_row(raw: &RawPerson) -> Option<(MappedRow, PersonKind)> {
    let id = raw.id.trim();
    let prizv = raw.prizv.trim();
    let fname = raw.fname.trim();
    if prizv.is_empty() && fname.is_empty() {
        return None;
    }
    let mut pib = collapse_ws(&raw.name);
    if pib.is_empty() {
        pib = collapse_ws(&format!("{prizv} {fname}"));
    }
    let bio = parse_bio(&raw.bio);
    let row = MappedRow {
        pib,
        ipn: String::new(),
        dob: dob_to_iso(&raw.birth),
        profile_url: String::new(),
        position: String::new(),
        code: format!("nazk:{id}"),
        category: bio.category.clone(),
        organization: bio.organization.clone(),
        country: bio.country.clone(),
        positions: Some(bio.positions.clone()),
        relations: Some(bio.relations.clone()),
        snapshot_kind: kind_name(bio.kind).to_string(),
        snapshot_section: bio.section.clone(),
    };
    Some((row, bio.kind))
}

/// Parses the whole XML document into registry rows.
pub fn parse_shortpep(text: &str) -> Result<ParsedSnapshot, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if !text.contains("<personlist") {
        return Err("Файл не схожий на знімок НАЗК: немає кореневого елемента <personlist>".into());
    }
    let mut out = ParsedSnapshot::default();
    let mut seen_ids: HashSet<String> = HashSet::new();
    let mut idx = 0usize;
    while let Some(rel) = text[idx..].find("<person") {
        let p_start = idx + rel;
        let after = text.as_bytes().get(p_start + "<person".len()).copied();
        if !matches!(after, Some(b'>') | Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n')) {
            idx = p_start + "<person".len();
            continue;
        }
        let Some(gt_rel) = text[p_start..].find('>') else { break };
        let gt = p_start + gt_rel;
        if text[p_start..gt].trim_end().ends_with('/') {
            idx = gt + 1;
            continue;
        }
        let Some(end_rel) = text[gt + 1..].find("</person>") else { break };
        let block = &text[gt + 1..gt + 1 + end_rel];
        idx = gt + 1 + end_rel + "</person>".len();
        out.total_blocks += 1;

        let mut raw = RawPerson::default();
        scan_person_block(block, &mut raw);
        let id = raw.id.trim().to_string();
        if id.is_empty() {
            out.skipped_no_id += 1;
            continue;
        }
        match build_row(&raw) {
            None => out.skipped_non_person += 1,
            Some((row, _kind)) => {
                if !seen_ids.insert(id) {
                    out.duplicate_ids += 1;
                    continue;
                }
                out.rows.push(row);
            }
        }
    }
    if out.total_blocks == 0 {
        return Err("У файлі немає жодного блоку <person> — це не знімок НАЗК".into());
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Import into SQLite

/// Parses the XML bytes and applies them to the registry as the synthetic
/// read-only snapshot source, recording a `sync_runs` entry with the trigger
/// `import`. A safety backup (`pre-import-*.db`) is created before applying.
pub fn import_snapshot_bytes(db: &RegistryDb, bytes: &[u8], started_at: i64) -> Result<ImportSummary, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "Файл не є текстом у кодуванні UTF-8".to_string())?;
    let parsed = parse_shortpep(text)?;
    if parsed.rows.is_empty() {
        return Err("У файлі не знайдено жодної фізичної особи з ПІБ — реєстр не змінено".into());
    }
    let now_ms0 = avgd_core::util::now_ms() as i64;
    match db.create_named_backup("pre-import", now_ms0) {
        Ok(b) => crate::logging::info(format!("Перед імпортом знімка створено резервну копію {}", b.name)),
        Err(e) => crate::logging::warn(format!("Не вдалося створити резервну копію перед імпортом: {e}")),
    }
    let rows_total = parsed.rows.len() as i64;
    let positions_total: i64 = parsed
        .rows
        .iter()
        .map(|r| r.positions.as_ref().map(|v| v.len()).unwrap_or(0) as i64)
        .sum();
    let active_positions: i64 = parsed
        .rows
        .iter()
        .map(|r| r.positions.as_ref().map(|v| v.iter().filter(|p| p.active).count()).unwrap_or(0) as i64)
        .sum();

    let run_id = db.create_run("import", started_at)?;
    let now = avgd_core::util::now_ms() as i64;
    let apply: SourceApply = match db.apply_source_snapshot(SNAPSHOT_SOURCE_ID, &SourceMeta::default(), &parsed.rows, run_id, now) {
        Ok(a) => a,
        Err(e) => {
            let finished = avgd_core::util::now_ms() as i64;
            let totals = RunTotals { sources_total: 1, sources_error: 1, ..Default::default() };
            let _ = db.record_run_source(run_id, SNAPSHOT_SOURCE_ID, SNAPSHOT_NAME_UK, "error", 0, 0, &RunTotals::default(), (finished - started_at).max(0), &e, started_at, finished);
            let _ = db.finish_import_run(run_id, "error", &totals, &e, finished);
            return Err(format!("Не вдалося застосувати знімок: {e}"));
        }
    };
    let finished = avgd_core::util::now_ms() as i64;
    let duration = (finished - started_at).max(0);
    let mut totals = apply.as_run_totals();
    totals.sources_ok = 1;
    totals.rows_total = rows_total;
    db.record_run_source(run_id, SNAPSHOT_SOURCE_ID, SNAPSHOT_NAME_UK, "done", rows_total, 0, &totals, duration, "", started_at, finished)?;
    db.finish_import_run(run_id, "done", &totals, "", finished)?;
    crate::logging::info(format!(
        "Імпорт знімка НАЗК: осіб {rows_total}, позицій {positions_total} (активних {active_positions}), \
         нових {}, оновлених {}, перевірених {}, відсутніх {}, змін {}, за {} мс",
        apply.new_count, apply.updated_count, apply.verified_count, apply.missing_count, apply.changes_count, duration
    ));

    Ok(ImportSummary {
        run_id,
        source_id: SNAPSHOT_SOURCE_ID.to_string(),
        rows: rows_total,
        positions: positions_total,
        active_positions,
        new_count: apply.new_count,
        updated_count: apply.updated_count,
        verified_count: apply.verified_count,
        missing_count: apply.missing_count,
        positions_added: apply.positions_added,
        positions_removed: apply.positions_removed,
        changes_count: apply.changes_count,
        skipped_non_person: parsed.skipped_non_person as i64,
        duration_ms: duration,
        imported_at: finished,
    })
}

/// Builds a compact seed database (`seed/registry.db`) from an NACP snapshot
/// XML file. The seed contains the full snapshot registry and is copied into
/// the user's data directory on first launch only when no registry exists.
pub fn build_seed_db(xml_path: &std::path::Path, out_path: &std::path::Path, now: i64) -> Result<ImportSummary, String> {
    let bytes = std::fs::read(xml_path).map_err(|e| format!("Не вдалося прочитати {}: {e}", xml_path.display()))?;
    let tmp = std::env::temp_dir().join(format!("avgd-seed-build-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let db = RegistryDb::open(&tmp)?;
    let summary = match import_snapshot_bytes(&db, &bytes, now) {
        Ok(s) => s,
        Err(e) => {
            drop(db);
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(e);
        }
    };
    db.set_meta_value("seed_version", env!("CARGO_PKG_VERSION"))?;
    db.set_meta_value("seed_created_at", &now.to_string())?;
    let _ = db.set_meta_value("seed_snapshot", "NACP ShortPEP 02.2025");
    db.checkpoint();
    if out_path.exists() {
        let _ = std::fs::remove_file(out_path);
    }
    db.vacuum_into(out_path)?;
    drop(db);
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(summary)
}
