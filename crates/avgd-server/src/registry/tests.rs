//! Offline tests for the PEP registry: SQLite layer, sync mapping,
//! change journal, related entries, backups, run history and scheduler rules.

use super::db::{collapse_ws, ChangeFilter, MappedRow, RegistryDb, RelatedInput, RunTotals, SourceApply, SourceMeta};
use super::sync::{apply_extraction, map_rows, needs_auto_sync, ApplyOutcome};
use crate::builtin;
use crate::state::Settings;
use avgd_core::engine::extract_offline;
use avgd_core::model::{Column, Diagnostic, Row};
use avgd_core::sources::parse_def;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn temp_data(tag: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("avgd-regtest-{}-{}-{}", std::process::id(), tag, n));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn meta(org: &str) -> SourceMeta {
    SourceMeta {
        category: "national".into(),
        organization: org.into(),
        country: "Україна".into(),
    }
}

fn mrow(pib: &str, ipn: &str, dob: &str, pos: &str, profile: &str) -> MappedRow {
    MappedRow {
        pib: pib.into(),
        ipn: ipn.into(),
        dob: dob.into(),
        profile_url: profile.into(),
        position: pos.into(),
        ..Default::default()
    }
}

fn apply(db: &RegistryDb, source: &str, m: &SourceMeta, rows: &[MappedRow], now: i64) -> SourceApply {
    let run_id = db.create_run("manual", now).unwrap();
    let out = db.apply_source_snapshot(source, m, rows, run_id, now).unwrap();
    db.finish_run(run_id, "done", &out.as_run_totals(), "", now).unwrap();
    out
}

fn outcome(rows: Vec<Vec<(&str, &str)>>) -> avgd_core::engine::ExtractOutcome {
    avgd_core::engine::ExtractOutcome {
        columns: vec![Column::new("pib", "ПІБ"), Column::new("position", "Посада")],
        rows: rows
            .into_iter()
            .map(|cells| {
                let mut m = BTreeMap::new();
                for (k, v) in cells {
                    m.insert(k.to_string(), v.to_string());
                }
                Row { cells: m, ..Default::default() }
            })
            .collect(),
        warnings: Vec::new(),
        final_url: "https://example.test/".into(),
        pages: 1,
    }
}

// ---------------------------------------------------------------------------
// Fixtures: all eight builtin sources

#[test]
fn builtin_fixtures_fill_registry() {
    let dir = temp_data("fixtures");
    let db = RegistryDb::open(&dir).unwrap();
    let root = repo_root();
    // (source id, rows in fixture, unique persons, organization)
    // nbu lists Андрій Пишний twice (Голова НБУ and член Ради) → 13 rows merge into 12 persons.
    let cases: &[(&str, usize, usize, &str)] = &[
        ("nbu", 13, 12, "Національний банк України"),
        ("nazk", 5, 5, "НАЗК"),
        ("cvk", 15, 15, "ЦВК"),
        ("vkksu", 16, 16, "ВККСУ"),
        ("nrada", 8, 8, "Національна рада з питань телебачення і радіомовлення"),
        ("hcj", 21, 21, "Вища рада правосуддя"),
        ("rp", 4, 4, "Рахункова палата"),
        ("rp-cleni", 2, 2, "Рахункова палата"),
    ];
    let now = 1_760_000_000_000i64;
    let mut run_id = 0i64;
    for (idx, (id, expected, expected_persons, org)) in cases.iter().enumerate() {
        let toml_path = root.join("sources").join("builtin").join(format!("{id}.toml"));
        let toml_text = std::fs::read_to_string(&toml_path).unwrap();
        let def = parse_def(&toml_text).unwrap();
        assert!(def.enabled, "{id} disabled");
        let rm = def.registry_meta();
        assert_eq!(rm.category.as_deref(), Some("national"), "{id} category");
        assert_eq!(rm.country.as_deref(), Some("Україна"), "{id} country");
        assert_eq!(rm.organization.as_deref(), Some(*org), "{id} organization");

        let fixture = root.join("tests").join("fixtures").join(format!("{id}.html"));
        let html = std::fs::read_to_string(&fixture).unwrap();
        let base = def.url.clone().unwrap_or_else(|| "https://example.invalid/".into());
        let out = extract_offline(&def, &html, &base).unwrap();
        assert_eq!(out.rows.len(), *expected, "{id} rows");

        let m = SourceMeta {
            category: rm.category.clone().unwrap_or_default(),
            organization: rm.organization.clone().unwrap_or_default(),
            country: rm.country.clone().unwrap_or_default(),
        };
        let run = db.create_run("manual", now + idx as i64).unwrap();
        run_id = run;
        match apply_extraction(&db, id, &m, &out, run, now + idx as i64).unwrap() {
            ApplyOutcome::Applied { apply, mapped } => {
                assert_eq!(mapped, *expected, "{id} mapped rows");
                assert_eq!(apply.new_count, *expected_persons as i64, "{id} new persons");
                assert_eq!(apply.positions_added, *expected as i64, "{id} positions");
                assert_eq!(apply.updated_count, 0, "{id} updated");
                assert_eq!(apply.missing_count, 0, "{id} missing");
                let totals = apply.as_run_totals();
                db.finish_run(run, "done", &totals, "", now + idx as i64).unwrap();
            }
            ApplyOutcome::Skipped { reason } => panic!("{id}: unexpectedly skipped: {reason}"),
        }
    }
    assert!(run_id > 0);

    let persons = db.list_persons().unwrap();
    assert_eq!(persons.len(), 83, "total persons across builtin sources (84 rows, one merged)");
    assert!(persons.iter().all(|p| p.category == "national"));
    assert!(persons.iter().all(|p| p.country == "Україна"));
    assert!(persons.iter().all(|p| !p.organization.is_empty()));
    assert!(persons.iter().all(|p| p.status == "new"));
    assert!(persons.iter().all(|p| p.code.starts_with("PEP-") && p.code.len() == 10));
    assert!(persons.iter().all(|p| p.positions_count >= 1 && !p.position.is_empty()));
    let total_positions: i64 = persons.iter().map(|p| p.positions_count).sum();
    assert_eq!(total_positions, 84, "all 84 extracted rows become positions");
    // Two NBU positions of the same person merged into one record.
    let merged = persons.iter().find(|p| p.pib.contains("Пишний")).unwrap();
    assert_eq!(merged.source_id, "nbu");
    assert_eq!(merged.positions_count, 2);
    assert!(merged.position.contains("Голова") && merged.position.contains("член Ради"), "merged positions: {}", merged.position);
    let rp_cleni = persons.iter().filter(|p| p.source_id == "rp-cleni").count();
    assert_eq!(rp_cleni, 2);
    let nbu = persons.iter().find(|p| p.source_id == "nbu").unwrap();
    assert_eq!(nbu.organization, "Національний банк України");
    let unique_codes: std::collections::HashSet<_> = persons.iter().map(|p| p.code.clone()).collect();
    assert_eq!(unique_codes.len(), 83);

    let stats = db.registry_stats(now - 1000).unwrap();
    assert_eq!(stats.total, 83);
    assert_eq!(stats.new_today, 83);
    assert_eq!(stats.updated_today, 0);
    assert_eq!(stats.missing, 0);
    assert_eq!(stats.last_sync_at, Some(now + 7));

    // Person card carries positions, checks and the creation journal entry.
    let card = db.get_person_card(persons[0].id).unwrap().unwrap();
    assert_eq!(card["positions"].as_array().unwrap().len(), 1);
    assert_eq!(card["checks"].as_array().unwrap().len(), 1);
    let changes = card["changes"].as_array().unwrap();
    assert!(changes.iter().any(|c| c["action"] == "created"));
    assert!(changes.iter().any(|c| c["action"] == "position_added"));
}

// ---------------------------------------------------------------------------
// Identity, dedup, cross-source separation

#[test]
fn identity_priority_and_normalization() {
    let dir = temp_data("identity");
    let db = RegistryDb::open(&dir).unwrap();
    let m = meta("Org");

    // profile_url wins even when name, IPN and DOB all changed
    let a = apply(&db, "s1", &m, &[mrow("Іваненко Іван", "111", "1980-01-01", "Голова", "https://ex/p/1")], 1000);
    assert_eq!(a.new_count, 1);
    let b = apply(&db, "s1", &m, &[mrow("Іваненко І. І.", "222", "1980-01-02", "Голова", "https://ex/p/1")], 2000);
    assert_eq!((b.new_count, b.updated_count, b.verified_count), (0, 1, 0));
    assert_eq!(db.person_count().unwrap(), 1);

    // IPN match without profile
    let c = apply(&db, "s1", &m, &[mrow("Петренко Петро", "333", "", "Член", "")], 3000);
    assert_eq!(c.new_count, 1);
    let d = apply(&db, "s1", &m, &[mrow("Петренко П. П.", "333", "", "Член", "")], 4000);
    assert_eq!((d.new_count, d.updated_count), (0, 1));
    assert_eq!(db.person_count().unwrap(), 2);

    // pib + dob match
    let e = apply(&db, "s1", &m, &[mrow("Сидоренко Сидір", "", "1975-05-05", "Секретар", "")], 5000);
    assert_eq!(e.new_count, 1);
    let f = apply(&db, "s1", &m, &[mrow("Сидоренко Сидір", "", "1975-05-05", "Секретар", "")], 6000);
    assert_eq!((f.new_count, f.updated_count, f.verified_count), (0, 0, 1));
    assert_eq!(db.person_count().unwrap(), 3);

    // normalized pib: case, extra spaces, typographic apostrophe
    let g = apply(&db, "s1", &m, &[mrow("Кам'янець Олег", "", "", "Член", "")], 7000);
    assert_eq!(g.new_count, 1);
    let h = apply(&db, "s1", &m, &[mrow("  кам’янець   ОЛЕГ ", "", "", "Член", "")], 8000);
    assert_eq!(h.new_count, 0);
    assert_eq!(h.updated_count, 1);
    assert_eq!(db.person_count().unwrap(), 4);
}

#[test]
fn never_merge_across_sources() {
    let dir = temp_data("cross");
    let db = RegistryDb::open(&dir).unwrap();
    let m1 = meta("Org One");
    let mut m2 = meta("Org Two");
    m2.category = "foreign".into();
    m2.country = "Польща".into();
    let a = apply(&db, "s1", &m1, &[mrow("Той Самий", "1", "1980-01-01", "Голова", "https://ex/p/1")], 1000);
    let b = apply(&db, "s2", &m2, &[mrow("Той Самий", "1", "1980-01-01", "Член", "https://ex/p/1")], 1000);
    assert_eq!((a.new_count, b.new_count), (1, 1));
    let persons = db.list_persons().unwrap();
    assert_eq!(persons.len(), 2);
    let p1 = persons.iter().find(|p| p.source_id == "s1").unwrap();
    let p2 = persons.iter().find(|p| p.source_id == "s2").unwrap();
    assert_ne!(p1.id, p2.id);
    assert_eq!(p1.organization, "Org One");
    assert_eq!(p1.category, "national");
    assert_eq!(p2.organization, "Org Two");
    assert_eq!(p2.category, "foreign");
    assert_eq!(p2.country, "Польща");
    // Updating s1 leaves s2 untouched.
    let c = apply(&db, "s1", &m1, &[mrow("Той Самий", "1", "1980-01-01", "Голова", "https://ex/p/1")], 2000);
    assert_eq!((c.verified_count, c.missing_count), (1, 0));
    let p2_after = db.list_persons().unwrap().into_iter().find(|p| p.source_id == "s2").unwrap();
    assert_eq!(p2_after.last_checked, 1000);
}

// ---------------------------------------------------------------------------
// Positions, field changes, journal

#[test]
fn multiple_positions_merge_and_history() {
    let dir = temp_data("positions");
    let db = RegistryDb::open(&dir).unwrap();
    let m = meta("Org");
    let rows = vec![
        mrow("Петренко Петро", "", "", "Голова", "https://ex/p/1"),
        mrow("Петренко Петро", "", "", "Член ради", "https://ex/p/1"),
    ];
    let r1 = apply(&db, "s1", &m, &rows, 1000);
    assert_eq!(r1.new_count, 1);
    assert_eq!(r1.positions_added, 2);
    assert_eq!(db.person_count().unwrap(), 1);
    let p = &db.list_persons().unwrap()[0];
    assert_eq!(p.positions_count, 2);
    assert!(p.position.contains("Голова") && p.position.contains("Член ради"));

    // Same snapshot again → verified, nothing logged.
    let r2 = apply(&db, "s1", &m, &rows, 2000);
    assert_eq!((r2.new_count, r2.updated_count, r2.verified_count), (0, 0, 1));
    assert_eq!((r2.positions_added, r2.positions_removed, r2.changes_count), (0, 0, 0));

    // One position replaced, one kept.
    let next_rows = vec![
        mrow("Петренко Петро", "", "", "Член ради", "https://ex/p/1"),
        mrow("Петренко Петро", "", "", "Секретар", "https://ex/p/1"),
    ];
    let r3 = apply(&db, "s1", &m, &next_rows, 3000);
    assert_eq!((r3.updated_count, r3.verified_count), (1, 0));
    assert_eq!((r3.positions_added, r3.positions_removed), (1, 1));

    let card = db.get_person_card(1).unwrap().unwrap();
    let positions = card["positions"].as_array().unwrap();
    assert_eq!(positions.len(), 3);
    let active: Vec<&str> = positions.iter().filter(|p| p["active"] == true).filter_map(|p| p["title"].as_str()).collect();
    let inactive: Vec<&str> = positions.iter().filter(|p| p["active"] == false).filter_map(|p| p["title"].as_str()).collect();
    assert_eq!(active.len(), 2);
    assert!(active.contains(&"Член ради") && active.contains(&"Секретар"));
    assert_eq!(inactive, vec!["Голова"]);
    let changes = card["changes"].as_array().unwrap();
    assert!(changes.iter().any(|c| c["action"] == "position_removed" && c["old_value"] == "Голова"));
    assert!(changes.iter().any(|c| c["action"] == "position_added" && c["new_value"] == "Секретар"));
    // Archived position survives a re-add.
    let r4 = apply(&db, "s1", &m, &rows, 4000);
    assert_eq!(r4.positions_added, 1);
    assert_eq!(r4.positions_removed, 1);
    let card = db.get_person_card(1).unwrap().unwrap();
    assert_eq!(card["positions"].as_array().unwrap().len(), 3);
    assert_eq!(card["positions"].as_array().unwrap().iter().filter(|p| p["active"] == true).count(), 2);
}

#[test]
fn changed_fields_journal_and_missing_values_do_not_clear() {
    let dir = temp_data("changes");
    let db = RegistryDb::open(&dir).unwrap();
    let m = meta("Org A");
    apply(&db, "s1", &m, &[mrow("Коваленко Олена", "1234567890", "1990-01-01", "Голова", "https://ex/p/1")], 1000);

    let b = apply(&db, "s1", &m, &[mrow("Коваленко Олена", "9999999999", "1990-01-01", "Голова", "https://ex/p/1")], 2000);
    assert_eq!(b.updated_count, 1);
    assert_eq!(b.changes_count, 1);
    let ch = db
        .changes_page(&ChangeFilter { action: "updated".into(), limit: 50, ..Default::default() })
        .unwrap()
        .0;
    assert_eq!(ch.len(), 1);
    assert_eq!((ch[0].field.as_str(), ch[0].old_value.as_str(), ch[0].new_value.as_str()), ("ipn", "1234567890", "9999999999"));
    assert_eq!(ch[0].pib, "Коваленко Олена");
    assert_eq!(ch[0].action, "updated");

    // Empty ipn/dob/profile in a later snapshot never erases stored values.
    let c = apply(&db, "s1", &m, &[mrow("Коваленко Олена", "", "", "Голова", "")], 3000);
    assert_eq!((c.verified_count, c.updated_count, c.changes_count), (1, 0, 0));
    let p = db.list_persons().unwrap().into_iter().next().unwrap();
    assert_eq!(p.ipn, "9999999999");
    assert_eq!(p.dob, "1990-01-01");
    assert_eq!(p.profile_url, "https://ex/p/1");
    assert_eq!(p.last_updated, 2000);
    assert_eq!(p.last_checked, 3000);

    // Source registry metadata changes are tracked as updates.
    let mut m2 = meta("Org B");
    m2.category = "foreign".into();
    m2.country = "Польща".into();
    let d = apply(&db, "s1", &m2, &[mrow("Коваленко Олена", "9999999999", "1990-01-01", "Голова", "https://ex/p/1")], 4000);
    assert_eq!(d.updated_count, 1);
    assert_eq!(d.changes_count, 3);
    let p = db.list_persons().unwrap().into_iter().next().unwrap();
    assert_eq!(p.category, "foreign");
    assert_eq!(p.organization, "Org B");
    assert_eq!(p.country, "Польща");
    assert_eq!(p.last_updated, 4000);

    // Journal filters: by field value and by person.
    let (by_q, total_q) = db.changes_page(&ChangeFilter { q: "Польща".into(), limit: 50, ..Default::default() }).unwrap();
    assert_eq!(total_q, 1);
    assert_eq!(by_q[0].field, "country");
    let (by_person, total_p) = db.changes_page(&ChangeFilter { person_id: Some(p.id), limit: 50, ..Default::default() }).unwrap();
    assert_eq!(total_p as usize, by_person.len());
    assert!(total_p >= 5);
}

// ---------------------------------------------------------------------------
// Missing / restored, skipped snapshots

#[test]
fn missing_persons_are_kept_and_restored() {
    let dir = temp_data("missing");
    let db = RegistryDb::open(&dir).unwrap();
    let m = meta("Org");
    let both = vec![mrow("Альфа Особа", "", "", "Голова", ""), mrow("Бета Особа", "", "", "Член", "")];
    apply(&db, "s1", &m, &both, 1000);

    let r2 = apply(&db, "s1", &m, &[mrow("Альфа Особа", "", "", "Голова", "")], 2000);
    assert_eq!((r2.new_count, r2.updated_count, r2.verified_count, r2.missing_count), (0, 0, 1, 1));
    let persons = db.list_persons().unwrap();
    let beta = persons.iter().find(|p| p.pib == "Бета Особа").unwrap().clone();
    assert_eq!(beta.status, "missing");
    assert!(beta.missing_since.is_some());
    assert_eq!(beta.last_checked, 2000);
    assert_eq!(beta.last_updated, 1000);

    // Missing on a later run: stays missing, journal not spammed, check still recorded.
    let r3 = apply(&db, "s1", &m, &[mrow("Альфа Особа", "", "", "Голова", "")], 3000);
    assert_eq!(r3.missing_count, 0);
    assert_eq!(r3.changes_count, 0);
    let card = db.get_person_card(beta.id).unwrap().unwrap();
    assert_eq!(card["checks"].as_array().unwrap().len(), 3);
    assert_eq!(card["changes"].as_array().unwrap().iter().filter(|c| c["action"] == "missing").count(), 1);

    // Empty extraction is skipped: nobody is marked missing.
    let run_id = db.create_run("manual", 3500).unwrap();
    let empty = avgd_core::engine::ExtractOutcome {
        columns: vec![],
        rows: vec![],
        warnings: vec![Diagnostic::warn("no_rows", "Жодного запису не знайдено")],
        final_url: "https://example.test/".into(),
        pages: 1,
    };
    match apply_extraction(&db, "s1", &m, &empty, run_id, 3500).unwrap() {
        ApplyOutcome::Skipped { reason } => assert!(!reason.is_empty()),
        _ => panic!("empty extraction must be skipped"),
    }
    // Partial fetch (page_error warning) is skipped as well.
    let mut partial = outcome(vec![vec![("pib", "Альфа Особа"), ("position", "Голова")]]);
    partial.warnings.push(Diagnostic::warn("page_error", "Сторінка 2: таймаут"));
    let run2 = db.create_run("manual", 3600).unwrap();
    assert!(matches!(apply_extraction(&db, "s1", &m, &partial, run2, 3600).unwrap(), ApplyOutcome::Skipped { .. }));
    let after_skip = db.list_persons().unwrap();
    let beta_after = after_skip.iter().find(|p| p.pib == "Бета Особа").unwrap();
    assert_eq!(beta_after.status, "missing");
    assert_eq!(beta_after.last_checked, 3000);
    let alpha_after = after_skip.iter().find(|p| p.pib == "Альфа Особа").unwrap();
    assert_eq!(alpha_after.last_checked, 3000);

    // Person reappears → restored, status updated.
    let r4 = apply(&db, "s1", &m, &both, 4000);
    assert_eq!((r4.new_count, r4.updated_count, r4.verified_count, r4.missing_count), (0, 1, 1, 0));
    let beta3 = db.list_persons().unwrap().into_iter().find(|p| p.pib == "Бета Особа").unwrap();
    assert_eq!(beta3.status, "updated");
    assert!(beta3.missing_since.is_none());
    assert_eq!(beta3.last_updated, 4000);
    assert_eq!(beta3.last_checked, 4000);
    let card = db.get_person_card(beta.id).unwrap().unwrap();
    assert!(card["changes"].as_array().unwrap().iter().any(|c| c["action"] == "restored"));
    assert!(card["changes"].as_array().unwrap().iter().any(|c| c["action"] == "missing"));
}

// ---------------------------------------------------------------------------
// Registry stats

#[test]
fn stats_count_new_and_updated_today() {
    let dir = temp_data("stats");
    let db = RegistryDb::open(&dir).unwrap();
    let m = meta("Org");
    let now = 1_700_000_000_000i64;
    let today_start = now - 3_600_000;
    let older = now - 7_200_000;
    apply(&db, "s1", &m, &[mrow("Старий Запис", "1", "", "Голова", "")], older);
    apply(&db, "s1", &m, &[mrow("Старий Запис", "2", "", "Голова", "")], now);
    apply(&db, "s1", &m, &[mrow("Старий Запис", "2", "", "Голова", ""), mrow("Новий Запис", "3", "", "Член", "")], now);
    let st = db.registry_stats(today_start).unwrap();
    assert_eq!(st.total, 2);
    assert_eq!(st.new_today, 1);
    assert_eq!(st.updated_today, 1);
    assert_eq!(st.missing, 0);
    assert_eq!(st.last_sync_at, Some(now));
}

// ---------------------------------------------------------------------------
// Mapping & skip rules

#[test]
fn maps_field_aliases_and_rejects_nameless_rows() {
    let out = outcome(vec![
        vec![
            ("Name", "Іван Іванов"),
            ("tax_id", "123"),
            ("birth_date", "1980-01-01"),
            ("Посада", "Голова"),
            ("profile_url", "https://ex/1"),
        ],
        vec![("піб", "Петро Петрів"), ("IPN", "456"), ("role", "Член"), ("link", "https://ex/2")],
    ]);
    let rows = map_rows(&out);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].pib, "Іван Іванов");
    assert_eq!(rows[0].ipn, "123");
    assert_eq!(rows[0].dob, "1980-01-01");
    assert_eq!(rows[0].position, "Голова");
    assert_eq!(rows[0].profile_url, "https://ex/1");
    assert_eq!(rows[1].pib, "Петро Петрів");
    assert_eq!(rows[1].ipn, "456");
    assert_eq!(rows[1].position, "Член");
    assert_eq!(rows[1].profile_url, "https://ex/2");

    let dir = temp_data("nameless");
    let db = RegistryDb::open(&dir).unwrap();
    let run = db.create_run("manual", 1).unwrap();
    let no_names = outcome(vec![vec![("position", "Голова"), ("ipn", "999")]]);
    assert!(matches!(apply_extraction(&db, "s1", &meta("Org"), &no_names, run, 1).unwrap(), ApplyOutcome::Skipped { .. }));
    assert_eq!(db.person_count().unwrap(), 0);

    // Valid extraction through apply_extraction (custom source without [registry] block keeps meta fallback).
    let good = outcome(vec![vec![("pib", "Гарний Запис"), ("position", "Член")]]);
    let run2 = db.create_run("manual", 2).unwrap();
    match apply_extraction(&db, "s1", &meta("Моє джерело"), &good, run2, 2).unwrap() {
        ApplyOutcome::Applied { apply, mapped } => {
            assert_eq!(mapped, 1);
            assert_eq!(apply.new_count, 1);
            assert_eq!(apply.positions_added, 1);
        }
        _ => panic!("valid extraction must apply"),
    }
    let p = db.list_persons().unwrap().remove(0);
    assert_eq!(p.organization, "Моє джерело");
    assert_eq!(collapse_ws("  a   b  "), "a b");
}

// ---------------------------------------------------------------------------
// Related persons / companies

#[test]
fn related_crud_and_card() {
    let dir = temp_data("related");
    let db = RegistryDb::open(&dir).unwrap();
    let m = meta("Org");
    apply(&db, "s1", &m, &[mrow("ПЕП Особа", "", "", "Голова", "")], 1000);
    let person = db.list_persons().unwrap().remove(0);
    assert!(db.person_exists(person.id).unwrap());
    assert!(!db.person_exists(99999).unwrap());
    assert!(db.get_person_card(99999).unwrap().is_none());

    let item = db
        .create_related(
            &RelatedInput {
                kind: "company".into(),
                name: " ТОВ «Приклад» ".into(),
                relation: "Пов’язана компанія".into(),
                note: "нотатка".into(),
                source_url: "https://ex/company".into(),
                person_id: Some(person.id),
            },
            1000,
        )
        .unwrap();
    assert_eq!(item.kind, "company");
    assert_eq!(item.name, "ТОВ «Приклад»");
    assert_eq!(item.person_id, Some(person.id));
    assert_eq!(item.person_pib, "ПЕП Особа");
    assert_eq!(item.person_code, person.code);
    assert!(item.code.starts_with("REL-"));
    assert_eq!(db.list_related().unwrap().len(), 1);
    assert_eq!(db.related_for_person(person.id).unwrap().len(), 1);
    let card = db.get_person_card(person.id).unwrap().unwrap();
    assert_eq!(card["related"].as_array().unwrap().len(), 1);
    assert_eq!(card["related"][0]["name"], "ТОВ «Приклад»");

    let upd = db
        .update_related(
            item.id,
            &RelatedInput {
                kind: "person".into(),
                name: "Інша Особа".into(),
                relation: "Сім’я".into(),
                note: String::new(),
                source_url: String::new(),
                person_id: None,
            },
            2000,
        )
        .unwrap()
        .unwrap();
    assert_eq!(upd.kind, "person");
    assert_eq!(upd.name, "Інша Особа");
    assert_eq!(upd.person_id, None);
    assert_eq!(upd.updated_at, 2000);
    assert_eq!(upd.created_at, 1000);
    assert!(db.related_for_person(person.id).unwrap().is_empty());
    assert!(db.update_related(99999, &RelatedInput { kind: "person".into(), name: "X".into(), ..Default::default() }, 3000).unwrap().is_none());

    // Validation rules.
    assert!(RelatedInput { kind: "other".into(), name: "X".into(), ..Default::default() }.cleaned().validate().is_err());
    assert!(RelatedInput { kind: "person".into(), name: "   ".into(), ..Default::default() }.cleaned().validate().is_err());
    assert!(RelatedInput { kind: "person".into(), name: "X".into(), source_url: "ftp://x".into(), ..Default::default() }.cleaned().validate().is_err());
    let mut long = RelatedInput { kind: "company".into(), name: "X".into(), ..Default::default() }.cleaned();
    long.note = "а".repeat(4001);
    assert!(long.validate().is_err());
    let ok = RelatedInput { kind: " Person ".into(), name: "  Іван   Іваненко ".into(), ..Default::default() }.cleaned();
    assert_eq!(ok.kind, "person");
    assert_eq!(ok.name, "Іван Іваненко");
    assert!(ok.validate().is_ok());

    assert!(db.delete_related(item.id).unwrap());
    assert!(!db.delete_related(item.id).unwrap());
    assert!(db.list_related().unwrap().is_empty());
}

// ---------------------------------------------------------------------------
// Backups & runs

#[test]
fn backups_keep_last_ten_and_are_readable() {
    let dir = temp_data("backups");
    let db = RegistryDb::open(&dir).unwrap();
    apply(&db, "s1", &meta("Org"), &[mrow("Особа Один", "", "", "Голова", "")], 1000);
    let base = 1_760_000_000_000i64;
    let mut created = Vec::new();
    for i in 0..12 {
        created.push(db.create_backup_at(base + i * 1000).unwrap());
    }
    assert_eq!(created.len(), 12);
    assert!(created[0].bytes > 0);
    let list = db.backups_list();
    assert_eq!(list.len(), 10, "only the last 10 backups are kept");
    assert_eq!(list[0].name, created[11].name, "newest backup first");
    assert_eq!(list[9].name, created[2].name);
    let dir_count = std::fs::read_dir(db.backups_dir()).unwrap().count();
    assert_eq!(dir_count, 10);
    for b in &list {
        assert!(db.backups_dir().join(&b.name).exists());
    }
    for b in &created[..2] {
        assert!(!db.backups_dir().join(&b.name).exists(), "oldest backups are pruned");
    }
    let conn = rusqlite::Connection::open(db.backups_dir().join(&list[0].name)).unwrap();
    let persons: i64 = conn.query_row("SELECT COUNT(*) FROM persons", [], |r| r.get(0)).unwrap();
    assert_eq!(persons, 1);
    let nowb = db.create_backup_now().unwrap();
    assert!(nowb.bytes > 0);
    assert_eq!(db.backups_list().len(), 10);
}

#[test]
fn runs_are_recorded_and_stale_running_cleaned_on_open() {
    let dir = temp_data("runs");
    let now = 1_760_000_000_000i64;
    {
        let db = RegistryDb::open(&dir).unwrap();
        assert!(db.db_path().ends_with("registry.db"));
        assert_eq!(db.last_sync_at(), None);
        let rid = db.create_run("manual", now).unwrap();
        let totals = RunTotals {
            sources_total: 1,
            sources_ok: 1,
            rows_total: 2,
            new_count: 2,
            changes_count: 2,
            ..Default::default()
        };
        db.record_run_source(rid, "nbu", "НБУ", "done", 2, 1, &totals, 55, "", now, now + 55).unwrap();
        db.finish_run(rid, "done", &totals, "", now + 100).unwrap();
        let (runs, total) = db.list_runs(10, 0).unwrap();
        assert_eq!(total, 1);
        assert_eq!(runs[0].status, "done");
        assert_eq!(runs[0].new_count, 2);
        assert!(runs[0].sources.is_none());
        let run = db.get_run(rid).unwrap().unwrap();
        assert_eq!(run.trigger, "manual");
        assert_eq!(run.finished_at, Some(now + 100));
        let sources = run.sources.unwrap();
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].source_id, "nbu");
        assert_eq!(sources[0].pages, 1);
        assert_eq!(sources[0].duration_ms, 55);
        assert_eq!(db.last_sync_at(), Some(now + 100));
        assert!(db.get_run(99999).unwrap().is_none());
        let _dangling = db.create_run("auto", now + 200).unwrap();
        assert_eq!(db.list_runs(10, 0).unwrap().1, 2);
    }
    {
        let db = RegistryDb::open(&dir).unwrap();
        let dangling = db.get_run(2).unwrap().unwrap();
        assert_eq!(dangling.status, "error");
        assert!(dangling.finished_at.is_some());
        assert!(!dangling.error.is_empty());
        // Data survives reopening.
        assert_eq!(db.person_count().unwrap(), 0);
        assert!(db.db_size() > 0);
    }
}

// ---------------------------------------------------------------------------
// Scheduler decision

#[test]
fn auto_sync_schedule_rules() {
    let s = Settings::default();
    assert!(s.auto_sync);
    assert_eq!(s.sync_interval_hours, 12);
    let now = 1_760_000_000_000i64;
    let hour = 3_600_000i64;
    assert!(needs_auto_sync(&s, None, now), "never synced → due");
    assert!(!needs_auto_sync(&s, Some(now - 11 * hour), now));
    assert!(needs_auto_sync(&s, Some(now - 12 * hour), now));
    assert!(needs_auto_sync(&s, Some(now - 13 * hour), now));

    let mut off = s.clone();
    off.auto_sync = false;
    assert!(!needs_auto_sync(&off, None, now));
    assert!(!needs_auto_sync(&off, Some(now - 100 * hour), now));

    let mut hourly = s.clone();
    hourly.sync_interval_hours = 1;
    assert!(!needs_auto_sync(&hourly, Some(now - 3_500_000), now));
    assert!(needs_auto_sync(&hourly, Some(now - hour), now));

    // Settings JSON without the new fields falls back to defaults.
    let old_json = r#"{"lang":"en","theme":"dark"}"#;
    let parsed: Settings = serde_json::from_str(old_json).unwrap();
    assert!(parsed.auto_sync);
    assert_eq!(parsed.sync_interval_hours, 12);
    assert_eq!(parsed.lang, "en");

    // Builtin list matches the fixture registry (8 sources).
    assert_eq!(builtin::BUILTIN.len(), 8);
}

#[test]
fn app_state_opens_empty_registry_and_validates_sync_sources() {
    use super::sync::start_sync;
    use crate::state::AppState;
    use std::sync::Arc;

    let dir = temp_data("state");
    let st = Arc::new(AppState::new(dir.clone(), true, builtin::BUILTIN, true).unwrap());
    assert!(dir.join("registry").join("registry.db").exists());
    assert!(dir.join("registry").join("backups").is_dir());
    assert_eq!(st.db.person_count().unwrap(), 0, "registry starts empty (no demo data)");
    assert_eq!(st.settings.read().unwrap().sync_interval_hours, 12);
    assert!(st.db.list_persons().unwrap().is_empty());
    assert_eq!(st.registry.read().unwrap().defs.len(), 8);

    // Unknown source id is rejected before any job starts.
    let err = start_sync(&st, Some(vec!["no-such-source".into()]), "manual").err().unwrap();
    assert_eq!(err.code, "source_not_found");
    assert!(st.sync.active().is_none());
    assert!(st.sync.latest_view().is_none());
}

// ---------------------------------------------------------------------------
// Offline NACP XML snapshot (phase 3)

#[test]
fn snapshot_bio_parsing_rules() {
    use super::snapshot::{category_for_section, dob_to_iso, parse_bio, PersonKind};

    // Categories by register section.
    for (sec, cat) in [
        ("18", "national"),
        ("19", "national"),
        ("20", "national"),
        ("5", "international"),
        ("2", "foreign"),
        ("6", "related"),
        ("7", "related"),
        ("8", "related"),
        ("9", "related"),
        ("10", "related"),
        ("12", "related"),
        ("14", "related"),
        ("15", "related"),
        ("99", "related"),
    ] {
        assert_eq!(category_for_section(sec), Some(cat), "section {sec}");
    }
    assert_eq!(category_for_section(""), None);
    assert_eq!(category_for_section("123"), None);

    // Dates of birth → ISO, anything else kept as-is.
    assert_eq!(dob_to_iso("01.02.1980"), "1980-02-01");
    assert_eq!(dob_to_iso("1.2.1980"), "1980-02-01");
    assert_eq!(dob_to_iso("1980-02-01"), "1980-02-01");
    assert_eq!(dob_to_iso(" 05/12/1975 "), "1975-12-05");
    assert_eq!(dob_to_iso(""), "");
    assert_eq!(dob_to_iso("31.13.2020"), "31.13.2020");
    assert_eq!(dob_to_iso("unknown"), "unknown");

    // Current public official (18) with an active and an ended position.
    let bio = parse_bio(
        "Країна: Україна\n\
         Публічний діяч\n\
         18. Президент України\n\
         Відомості про роботу:\n\
         Місце роботи: Президент України; Офіс Президента України\n\
         Код місця роботи: 123\n\
         Дата початку: 2019-05-20 Дата завершення:\n\
         Місце роботи: Радник; ТОВ «Приклад»\n\
         Код місця роботи: 456\n\
         Дата початку: 2010-01-01 Дата завершення: 2014-02-22\n",
    );
    assert_eq!(bio.country, "Україна");
    assert_eq!(bio.kind, PersonKind::Public);
    assert_eq!(bio.section, "18");
    assert_eq!(bio.category, "national");
    assert!(!bio.ceased);
    assert_eq!(bio.organization, "Офіс Президента України");
    assert_eq!(
        bio.positions.iter().map(|p| (p.title.as_str(), p.active)).collect::<Vec<_>>(),
        vec![("Радник", false), ("Президент України", true)],
        "positions are chronological so the newest one is stored last"
    );

    // Ceased performing public functions within the last year (19).
    let bio = parse_bio(
        "Країна: Україна\n\
         Публічний діяч\n\
         19. Особи, які припинили виконання публічних функцій\n\
         Відомості про роботу:\n\
         Місце роботи: Голова; Орган А\n\
         Код місця роботи: 1\n\
         Дата початку: 2015-01-01 Дата завершення: 2024-05-01\n",
    );
    assert_eq!((bio.kind, bio.section.as_str(), bio.category.as_str()), (PersonKind::Public, "19", "national"));
    assert!(bio.ceased, "section 19 → ceased");
    assert_eq!(bio.organization, "Орган А", "fallback to the most recent position");
    assert_eq!(bio.positions.iter().map(|p| (p.title.as_str(), p.active)).collect::<Vec<_>>(), vec![("Голова", false)]);

    // Ceased more than a year ago (20), no end date: still inactive.
    let bio = parse_bio(
        "Країна: Україна\n\
         Публічний діяч\n\
         20. Особи, які припинили виконання публічних функцій понад рік тому\n\
         Відомості про роботу:\n\
         Місце роботи: Суддя; Суд\n\
         Код місця роботи: 2\n\
         Дата початку: 2001-01-01 Дата завершення: 2016-01-01\n",
    );
    assert_eq!((bio.kind, bio.section.as_str(), bio.category.as_str()), (PersonKind::Public, "20", "national"));
    assert!(bio.ceased);
    assert!(!bio.positions[0].active);

    // Lost the status of a public figure: category national, positions inactive.
    let bio = parse_bio(
        "Країна: Україна\n\
         Особи, що втратили статус політично значущої особи\n\
         Відомості про роботу:\n\
         Місце роботи: Суддя; Суд\n\
         Код місця роботи: 1\n\
         Дата початку: 2000-01-01 Дата завершення: 2010-01-01\n\
         Втратив статус політично значущої особи внаслідок смерті.\n",
    );
    assert_eq!(bio.kind, PersonKind::LostPublic);
    assert_eq!(bio.section, "");
    assert_eq!(bio.category, "national");
    assert!(bio.ceased);
    assert_eq!(bio.organization, "Суд");
    assert_eq!(bio.positions.iter().map(|p| (p.title.as_str(), p.active)).collect::<Vec<_>>(), vec![("Суддя", false)]);

    // Lost the status of a close person → related, no positions.
    let bio = parse_bio(
        "Країна: Україна\n\
         Особи, що втратили статус близької особи\n\
         Втратив статус близької особи.\n",
    );
    assert_eq!(bio.kind, PersonKind::LostRelated);
    assert_eq!(bio.category, "related");
    assert!(bio.ceased);
    assert!(bio.positions.is_empty());
    assert_eq!(bio.organization, "");

    let bio = parse_bio(
        "Країна: Україна\n\
         Особи, що втратили статус пов'язаної особи\n\
         Втратив статус пов’язаної особи.\n",
    );
    assert_eq!(bio.kind, PersonKind::LostRelated);
    assert_eq!(bio.category, "related");

    // Family member (6) without work history.
    let bio = parse_bio(
        "Країна: Україна\n\
         Член сім'ї\n\
         6. Члени сім'ї національних публічних діячів\n\
         Особа пов'язана з:\n\
         Філатов Борис Альбертович, Член Головної Ради Партії; ПАРТІЯ\n",
    );
    assert_eq!(bio.kind, PersonKind::Family);
    assert_eq!(bio.section, "6");
    assert_eq!(bio.category, "related");
    assert!(!bio.ceased);
    assert!(bio.positions.is_empty());
    assert_eq!(bio.organization, "");
    assert_eq!(bio.relations.len(), 1);
    assert_eq!(bio.relations[0].name, "Філатов Борис Альбертович");
    assert_eq!(bio.relations[0].position, "Член Головної Ради Партії");
    assert_eq!(bio.relations[0].organization, "ПАРТІЯ");
    assert_eq!(bio.relations[0].raw, "Філатов Борис Альбертович, Член Головної Ради Партії; ПАРТІЯ");

    // Related-persons block: several entries, wrapped lines joined, missing ";"
    // and missing position tolerated, parsing stops at the work history.
    let bio = parse_bio(
        "Країна: Україна\n\
         Член сім'ї\n\
         6. Члени сім'ї національних публічних діячів\n\
         Особа пов’язана з:\n\
         ПЕТРЕНКО ПЕТРО ІВАНОВИЧ, Президент України; Офіс Президента України\n\
         Іванов Іван Іванович, Керівник; ДЕРЖАВНЕ ПІДПРИЄМСТВО\n\
         ГОСПОДАРСТВА (133)\"\n\
         Vice Secretary; International Commercial Arbitration Court\n\
         Петренко Марія Іванівна, в. о. державного секретаря\n\
         Відомості про роботу:\n\
         Місце роботи: Радник; Орган\n",
    );
    let rels: Vec<(&str, &str, &str)> = bio.relations.iter().map(|r| (r.name.as_str(), r.position.as_str(), r.organization.as_str())).collect();
    assert_eq!(
        rels,
        vec![
            ("ПЕТРЕНКО ПЕТРО ІВАНОВИЧ", "Президент України", "Офіс Президента України"),
            ("Іванов Іван Іванович", "Керівник", "ДЕРЖАВНЕ ПІДПРИЄМСТВО ГОСПОДАРСТВА (133)\""),
            ("Vice Secretary", "", "International Commercial Arbitration Court"),
            ("Петренко Марія Іванівна", "в. о. державного секретаря", ""),
        ]
    );
    assert_eq!(bio.relations[1].raw, "Іванов Іван Іванович, Керівник; ДЕРЖАВНЕ ПІДПРИЄМСТВО ГОСПОДАРСТВА (133)\"");
    assert_eq!(bio.positions.len(), 1, "the work history after the block still parses");
    assert!(parse_bio("Країна: Україна\nПублічний діяч\n18. Президент\n").relations.is_empty());

    // Related person (9) with work info (no ";" → title only, no date line → active).
    let bio = parse_bio(
        "Країна: Україна\n\
         Пов'язана особа\n\
         9. Особи, пов'язані з публічними діячами\n\
         Відомості про роботу:\n\
         Місце роботи: Член наглядової ради\n",
    );
    assert_eq!(bio.kind, PersonKind::Related);
    assert_eq!(bio.category, "related");
    assert_eq!(bio.organization, "");
    assert_eq!(bio.positions.iter().map(|p| (p.title.as_str(), p.active)).collect::<Vec<_>>(), vec![("Член наглядової ради", true)]);

    // Foreign public figure (2): foreign category.
    let bio = parse_bio(
        "Країна: Сполучені Штати Америки\n\
         Публічний діяч\n\
         2. Іноземні публічні діячі\n\
         Відомості про роботу:\n\
         Місце роботи: Сенатор; Сенат США\n\
         Код місця роботи: 7\n\
         Дата початку: 2017-01-03 Дата завершення:\n",
    );
    assert_eq!((bio.kind, bio.section.as_str(), bio.category.as_str()), (PersonKind::Public, "2", "foreign"));
    assert_eq!(bio.country, "Сполучені Штати Америки");
    assert_eq!(bio.organization, "Сенат США");
    assert!(bio.positions[0].active);

    // Missing section: falls back to the person-type line.
    let bio = parse_bio(
        "Країна: Україна\n\
         Публічний діяч\n\
         Відомості про роботу:\n\
         Місце роботи: Секретар; Орган\n\
         Код місця роботи: 9\n\
         Дата початку: 2020-01-01 Дата завершення:\n",
    );
    assert_eq!(bio.kind, PersonKind::Public);
    assert_eq!(bio.section, "");
    assert_eq!(bio.category, "national");
    assert!(!bio.ceased);
    assert_eq!(bio.organization, "Орган");
    assert_eq!(bio.positions.iter().map(|p| (p.title.as_str(), p.active)).collect::<Vec<_>>(), vec![("Секретар", true)]);

    let bio = parse_bio("Країна: Україна\nЧлен сім'ї\nОсоба пов'язана з:\nХтось\n");
    assert_eq!(bio.kind, PersonKind::Family);
    assert_eq!(bio.category, "related");

    // The same title in two different institutions stays two positions
    // (institution context matters); each keeps its own dates and code.
    let bio = parse_bio(
        "Країна: Україна\n\
         Публічний діяч\n\
         18. Президент України\n\
         Відомості про роботу:\n\
         Місце роботи: Радник; \n\
         Код місця роботи: 1\n\
         Дата початку: 2010-01-01 Дата завершення: 2014-01-01\n\
         Місце роботи: Радник; Орган Б\n\
         Код місця роботи: 2\n\
         Дата початку: 2016-01-01 Дата завершення:\n",
    );
    assert_eq!(bio.positions.len(), 2);
    let old_advisor = bio.positions.iter().find(|p| p.title == "Радник" && p.organization.is_empty()).unwrap();
    assert_eq!((old_advisor.start.as_str(), old_advisor.end.as_str(), old_advisor.active), ("2010-01-01", "2014-01-01", false));
    let new_advisor = bio.positions.iter().find(|p| p.title == "Радник" && p.organization == "Орган Б").unwrap();
    assert_eq!(
        (new_advisor.org_code.as_str(), new_advisor.start.as_str(), new_advisor.end.as_str(), new_advisor.active),
        ("2", "2016-01-01", "", true)
    );
    assert_eq!(bio.organization, "Орган Б");

    // The same title in the same institution with consecutive periods merges
    // into one position (earliest start, latest end).
    let bio = parse_bio(
        "Країна: Україна\n\
         Публічний діяч\n\
         20. Особи, які припинили виконання публічних функцій понад рік тому\n\
         Відомості про роботу:\n\
         Місце роботи: Голова правління; АТ Ощадбанк\n\
         Код місця роботи: 00032129\n\
         Дата початку: 2014-03-21 Дата завершення: 2019-08-02\n\
         Місце роботи: Голова правління; АТ Ощадбанк\n\
         Код місця роботи: 00032129\n\
         Дата початку: 2019-08-02 Дата завершення: 2020-10-02\n",
    );
    assert_eq!(bio.positions.len(), 1);
    let p = &bio.positions[0];
    assert_eq!(
        (p.title.as_str(), p.organization.as_str(), p.org_code.as_str(), p.start.as_str(), p.end.as_str(), p.active),
        ("Голова правління", "АТ Ощадбанк", "00032129", "2014-03-21", "2020-10-02", false)
    );
    assert_eq!(bio.organization, "АТ Ощадбанк");

    // The latest-starting active position defines the organisation.
    let bio = parse_bio(
        "Країна: Україна\n\
         Публічний діяч\n\
         18. Президент України\n\
         Відомості про роботу:\n\
         Місце роботи: Посада 1; Стара організація\n\
         Код місця роботи: 1\n\
         Дата початку: 2010-01-01 Дата завершення:\n\
         Місце роботи: Посада 2; Нова організація\n\
         Код місця роботи: 2\n\
         Дата початку: 2020-01-01 Дата завершення:\n",
    );
    assert_eq!(bio.organization, "Нова організація");
    assert!(bio.positions.iter().all(|p| p.active));
}

fn xml_block(id: &str, name: &str, prizv: &str, fname: &str, birth: &str, bio: &str) -> String {
    format!(
        "  <person>\n    <id>{id}</id>\n    <name>{name}</name>\n    <termin>11.11.2222</termin>\n    <prizv>{prizv}</prizv>\n    <fname>{fname}</fname>\n    <birth>{birth}</birth>\n    <bio>{bio}</bio>\n    <terminmod>01.01.2025</terminmod>\n  </person>\n"
    )
}

fn xml_doc(blocks: &[String]) -> String {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<personlist>\n{}</personlist>\n", blocks.join(""))
}

#[test]
fn snapshot_xml_import_roundtrip() {
    use super::snapshot::{import_snapshot_bytes, parse_shortpep, SNAPSHOT_SOURCE_ID};

    let current = xml_block(
        "101",
        "ПЕТРЕНКО ПЕТРО ІВАНОВИЧ",
        "ПЕТРЕНКО",
        "ПЕТРО",
        "01.02.1980",
        "Країна: Україна\nПублічний діяч\n18. Президент України\nВідомості про роботу:\nМісце роботи: Президент України; Офіс Президента України\nКод місця роботи: 123\nДата початку: 2019-05-20 Дата завершення:\nМісце роботи: Радник &amp; консультант; ТОВ «Приклад»\nКод місця роботи: 456\nДата початку: 2010-01-01 Дата завершення: 2014-02-22\n",
    );
    let ceased = xml_block(
        "102",
        "ІВАНЕНКО ІВАН ІВАНОВИЧ",
        "ІВАНЕНКО",
        "ІВАН",
        "02.03.1970",
        "Країна: Україна\nПублічний діяч\n19. Особи, які припинили виконання публічних функцій\nВідомості про роботу:\nМісце роботи: Голова; Орган А\nКод місця роботи: 1\nДата початку: 2015-01-01 Дата завершення: 2024-05-01\n",
    );
    let lost = xml_block(
        "103",
        "СИДОРЕНКО СИДІР СИДОРОВИЧ",
        "СИДОРЕНКО",
        "СИДІР",
        "",
        "Країна: Україна\nОсоби, що втратили статус політично значущої особи\nВідомості про роботу:\nМісце роботи: Суддя; Суд\nКод місця роботи: 1\nДата початку: 2000-01-01 Дата завершення: 2010-01-01\nВтратив статус політично значущої особи внаслідок смерті.\n",
    );
    let family = xml_block(
        "104",
        "ПЕТРЕНКО МАРІЯ ІВАНІВНА",
        "ПЕТРЕНКО",
        "МАРІЯ",
        "05.06.1982",
        "Країна: Україна\nЧлен сім'ї\n6. Члени сім'ї національних публічних діячів\nОсоба пов'язана з:\nПЕТРЕНКО ПЕТРО ІВАНОВИЧ, Президент України; Офіс Президента України\nІВАНОВАНКО ІВАН ІВАНОВИЧ, Радник; Організація Б\n",
    );
    let legal = "  <person>\n    <id>105</id>\n    <name>ТОВАРИСТВО З ОБМЕЖЕНОЮ ВІДПОВІДАЛЬНІСТЮ «ПРИКЛАД»</name>\n    <termin>11.11.2222</termin>\n    <prizv />\n    <fname />\n    <birth />\n    <bio>Країна: Україна\nПов'язана особа\n9. Особи, пов'язані з публічними діячами\n</bio>\n    <terminmod>01.01.2025</terminmod>\n  </person>\n".to_string();
    let foreign = xml_block(
        "106",
        "ДЖОН СМІТ",
        "СМІТ",
        "ДЖОН",
        "10.11.1965",
        "Країна: Сполучені Штати Америки\nПублічний діяч\n2. Іноземні публічні діячі\nВідомості про роботу:\nМісце роботи: Сенатор; Сенат США\nКод місця роботи: 7\nДата початку: 2017-01-03 Дата завершення:\n",
    );
    let glitched = xml_block(
        "107",
        "КОВАЛЕНКО ОЛЕНА ПЕТРІВНА",
        "КОВАЛЕНКО",
        "ОЛЕНА",
        "1975-12-05",
        "Країна: Україна\nПублічний діяч\nВідомості про роботу:\nМісце роботи: Секретар\n",
    );
    // Same NACP id repeated: the first block wins.
    let duplicate = xml_block("101", "ДУБЛЬ ДУБЛЕВИЧ", "ДУБЛЬ", "ДУБЛЬ", "01.01.1990", "Країна: Україна\nПублічний діяч\n18. Тест\n");
    let doc = xml_doc(&[current, ceased, lost, family, legal.clone(), foreign, glitched, duplicate]);

    let parsed = parse_shortpep(&doc).unwrap();
    assert_eq!(parsed.total_blocks, 8);
    assert_eq!(parsed.rows.len(), 6);
    assert_eq!(parsed.skipped_non_person, 1, "legal entity is skipped");
    assert_eq!(parsed.duplicate_ids, 1);
    assert_eq!(parsed.rows[0].code, "nazk:101");
    assert_eq!(parsed.rows[0].pib, "ПЕТРЕНКО ПЕТРО ІВАНОВИЧ");
    assert_eq!(parsed.rows[0].dob, "1980-02-01");
    assert_eq!(parsed.rows[0].positions.as_ref().unwrap().len(), 2);

    // Not an NACP snapshot at all.
    assert!(parse_shortpep("<html><body>nope</body></html>").is_err());
    assert!(parse_shortpep("<personlist></personlist>").is_err(), "an empty list is rejected as not a snapshot");

    let dir = temp_data("snapshot");
    let db = RegistryDb::open(&dir).unwrap();
    let started = avgd_core::util::now_ms() as i64;
    let first = import_snapshot_bytes(&db, doc.as_bytes(), started).unwrap();
    assert_eq!(first.source_id, SNAPSHOT_SOURCE_ID);
    assert_eq!(first.rows, 6);
    assert_eq!(first.positions, 6);
    assert_eq!(first.active_positions, 3, "101 Президент, 106 Сенатор, 107 Секретар");
    assert_eq!(first.new_count, 6);
    assert_eq!(first.updated_count, 0);
    assert_eq!(first.verified_count, 0);
    assert_eq!(first.missing_count, 0);
    assert_eq!(first.positions_added, 6);
    assert_eq!(first.positions_removed, 0);
    assert_eq!(first.changes_count, 12, "6 created + 6 positions");
    assert_eq!(first.skipped_non_person, 1);
    assert!(first.imported_at >= started, "import time comes from the wall clock");
    assert!(first.imported_at <= avgd_core::util::now_ms() as i64);
    assert_eq!(db.source_person_count(SNAPSHOT_SOURCE_ID), 6);
    assert_eq!(db.source_person_count("other-source"), 0);
    // An XML import is not an HTTP refresh: the live-sync marker stays untouched.
    assert_eq!(db.last_sync_at(), None);
    assert_eq!(db.last_source_import_at(SNAPSHOT_SOURCE_ID), Some(first.imported_at));
    assert_eq!(db.last_source_import_at("other-source"), None);
    let (runs, total) = db.list_runs(10, 0).unwrap();
    assert_eq!(total, 1);
    assert_eq!(runs[0].trigger, "import");
    assert_eq!(runs[0].status, "done");
    assert!(runs[0].new_count == 6);
    let run = db.get_run(first.run_id).unwrap().unwrap();
    let run_sources = run.sources.unwrap();
    assert_eq!(run_sources.len(), 1);
    assert_eq!(run_sources[0].source_id, SNAPSHOT_SOURCE_ID);
    assert_eq!(run_sources[0].status, "done");

    let persons = db.list_persons().unwrap();
    assert_eq!(persons.len(), 6);
    let p101 = persons.iter().find(|p| p.code == "nazk:101").unwrap();
    assert_eq!(p101.pib, "ПЕТРЕНКО ПЕТРО ІВАНОВИЧ");
    assert_eq!(p101.source_id, SNAPSHOT_SOURCE_ID);
    assert_eq!(p101.dob, "1980-02-01");
    assert_eq!(p101.category, "national");
    assert_eq!(p101.country, "Україна");
    assert_eq!(p101.organization, "Офіс Президента України");
    assert_eq!(p101.positions_count, 2);
    assert!(p101.position.contains("Президент України"), "the only active position is shown in the list");

    let p102 = persons.iter().find(|p| p.code == "nazk:102").unwrap();
    assert_eq!(p102.category, "national");
    assert_eq!(p102.organization, "Орган А");
    assert_eq!(p102.position, "Голова Органу А", "full title combines position and institution; archived person still shows the most recent position");
    assert_eq!(p102.dob, "1970-03-02");

    let p103 = persons.iter().find(|p| p.code == "nazk:103").unwrap();
    assert_eq!(p103.category, "national");
    assert_eq!(p103.organization, "Суд");
    assert_eq!(p103.position, "Суддя Суду");

    let p104 = persons.iter().find(|p| p.code == "nazk:104").unwrap();
    assert_eq!(p104.category, "related");
    assert_eq!(p104.positions_count, 0);
    assert_eq!(p104.position, "");
    assert_eq!(
        p104.related_names,
        vec!["ПЕТРЕНКО ПЕТРО ІВАНОВИЧ".to_string(), "ІВАНОВАНКО ІВАН ІВАНОВИЧ".to_string()]
    );

    let p106 = persons.iter().find(|p| p.code == "nazk:106").unwrap();
    assert_eq!(p106.category, "foreign");
    assert_eq!(p106.country, "Сполучені Штати Америки");
    assert_eq!(p106.organization, "Сенат США");
    assert_eq!(p106.position, "Сенатор");

    let p107 = persons.iter().find(|p| p.code == "nazk:107").unwrap();
    assert_eq!(p107.category, "national");
    assert_eq!(p107.dob, "1975-12-05");
    assert_eq!(p107.organization, "");
    assert_eq!(p107.position, "Секретар");

    // Card of the current official: explicit active flags, termin "11.11.2222" ignored.
    let card = db.get_person_card(p101.id).unwrap().unwrap();
    let pos: Vec<(&str, bool)> = card["positions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["title"].as_str().unwrap(), p["active"].as_bool().unwrap()))
        .collect();
    assert_eq!(pos.len(), 2);
    assert!(pos.contains(&("Президент України", true)));
    assert!(pos.contains(&("Радник & консультант", false)));
    // Per-position details from the snapshot: institution, code, tenure dates
    // and the composed full title.
    let pos_items = card["positions"].as_array().unwrap();
    let president = pos_items.iter().find(|p| p["title"] == "Президент України").unwrap();
    assert_eq!(president["organization"], "Офіс Президента України");
    assert_eq!(president["org_code"], "123");
    assert_eq!(president["start_date"], "2019-05-20");
    assert_eq!(president["end_date"], "");
    assert_eq!(president["full_title"], "Президент України");
    let advisor = pos_items.iter().find(|p| p["title"] == "Радник & консультант").unwrap();
    assert_eq!(advisor["organization"], "ТОВ «Приклад»");
    assert_eq!(advisor["org_code"], "456");
    assert_eq!(advisor["start_date"], "2010-01-01");
    assert_eq!(advisor["end_date"], "2014-02-22");
    assert_eq!(advisor["full_title"], "Радник & консультант ТОВ «Приклад»");
    assert_eq!(card["snapshot_kind"], "Public");
    assert_eq!(card["snapshot_section"], "18");
    let ceased_card = db.get_person_card(p102.id).unwrap().unwrap();
    assert!(ceased_card["positions"].as_array().unwrap().iter().all(|p| p["active"] == false));
    assert_eq!(ceased_card["checks"][0]["trigger"], "import");
    assert_eq!(ceased_card["positions"][0]["full_title"], "Голова Органу А");
    assert_eq!(ceased_card["snapshot_kind"], "Public");
    assert_eq!(ceased_card["snapshot_section"], "19");

    // Snapshot relations: stored per person, unique PIB match links to the card.
    let card104 = db.get_person_card(p104.id).unwrap().unwrap();
    let rels104 = card104["relations"].as_array().unwrap();
    assert_eq!(rels104.len(), 2);
    assert_eq!(rels104[0]["name"], "ПЕТРЕНКО ПЕТРО ІВАНОВИЧ");
    assert_eq!(rels104[0]["position"], "Президент України");
    assert_eq!(rels104[0]["organization"], "Офіс Президента України");
    assert_eq!(rels104[0]["raw"], "ПЕТРЕНКО ПЕТРО ІВАНОВИЧ, Президент України; Офіс Президента України");
    assert_eq!(rels104[0]["person_id"], p101.id);
    assert_eq!(rels104[0]["person_code"], "nazk:101");
    assert_eq!(rels104[0]["person_pib"], "ПЕТРЕНКО ПЕТРО ІВАНОВИЧ");
    assert!(rels104[1]["person_id"].is_null(), "no registry person with that ПІБ → no link");
    assert!(db.get_person_card(p101.id).unwrap().unwrap()["relations"].as_array().unwrap().is_empty());

    // Registry search matches related names as well.
    use super::db::PersonQuery;
    let (found, total, _) = db.query_persons(&PersonQuery { q: "ІВАНОВАНКО".into(), ..Default::default() }).unwrap();
    assert_eq!(total, 1);
    assert_eq!(found[0].id, p104.id);
    let (found, _, _) = db.query_persons(&PersonQuery { q: "петренко петро".into(), ..Default::default() }).unwrap();
    assert!(found.iter().any(|p| p.id == p104.id), "related name 104 matches too");
    let (found, _, _) = db.query_persons(&PersonQuery { q: "немає такого".into(), ..Default::default() }).unwrap();
    assert!(found.is_empty());

    // Re-import of the same file: everything verified, nothing changed, ids stable.
    let second = import_snapshot_bytes(&db, doc.as_bytes(), avgd_core::util::now_ms() as i64).unwrap();
    assert_eq!((second.new_count, second.updated_count, second.verified_count, second.missing_count), (0, 0, 6, 0));
    assert_eq!((second.positions_added, second.positions_removed, second.changes_count), (0, 0, 0));
    assert_eq!(db.list_runs(10, 0).unwrap().1, 2);
    assert_eq!(db.last_sync_at(), None);
    assert!(db.last_source_import_at(SNAPSHOT_SOURCE_ID).unwrap() >= second.imported_at);
    let p101_after = db.list_persons().unwrap().into_iter().find(|p| p.code == "nazk:101").unwrap();
    assert_eq!(p101_after.id, p101.id);

    // Modified snapshot: rename 101, flip its position flags, drop 104, add 108.
    let current2 = xml_block(
        "101",
        "ПЕТРЕНКО ПЕТРО ІВАНОВИЧ-НОВИЙ",
        "ПЕТРЕНКО",
        "ПЕТРО",
        "01.02.1980",
        "Країна: Україна\nПублічний діяч\n18. Президент України\nВідомості про роботу:\nМісце роботи: Президент України; Офіс Президента України\nКод місця роботи: 123\nДата початку: 2019-05-20 Дата завершення: 2025-01-01\nМісце роботи: Радник &amp; консультант; ТОВ «Приклад»\nКод місця роботи: 456\nДата початку: 2010-01-01 Дата завершення:\n",
    );
    let added = xml_block(
        "108",
        "НОВЕНКО НОВА ОСОБА",
        "НОВЕНКО",
        "НОВА",
        "01.01.1990",
        "Країна: Україна\nПублічний діяч\n5. Керівники міжнародних організацій\nВідомості про роботу:\nМісце роботи: Директор; Міжнародна організація\nКод місця роботи: 1\nДата початку: 2021-01-01 Дата завершення:\n",
    );
    let doc2 = xml_doc(&[
        current2,
        xml_block(
            "102",
            "ІВАНЕНКО ІВАН ІВАНОВИЧ",
            "ІВАНЕНКО",
            "ІВАН",
            "02.03.1970",
            "Країна: Україна\nПублічний діяч\n19. Особи, які припинили виконання публічних функцій\nВідомості про роботу:\nМісце роботи: Голова; Орган А\nКод місця роботи: 1\nДата початку: 2015-01-01 Дата завершення: 2024-05-01\n",
        ),
        xml_block(
            "103",
            "СИДОРЕНКО СИДІР СИДОРОВИЧ",
            "СИДОРЕНКО",
            "СИДІР",
            "",
            "Країна: Україна\nОсоби, що втратили статус політично значущої особи\nВідомості про роботу:\nМісце роботи: Суддя; Суд\nКод місця роботи: 1\nДата початку: 2000-01-01 Дата завершення: 2010-01-01\nВтратив статус політично значущої особи внаслідок смерті.\n",
        ),
        xml_block(
            "106",
            "ДЖОН СМІТ",
            "СМІТ",
            "ДЖОН",
            "10.11.1965",
            "Країна: Сполучені Штати Америки\nПублічний діяч\n2. Іноземні публічні діячі\nВідомості про роботу:\nМісце роботи: Сенатор; Сенат США\nКод місця роботи: 7\nДата початку: 2017-01-03 Дата завершення:\n",
        ),
        xml_block(
            "107",
            "КОВАЛЕНКО ОЛЕНА ПЕТРІВНА",
            "КОВАЛЕНКО",
            "ОЛЕНА",
            "1975-12-05",
            "Країна: Україна\nПублічний діяч\nВідомості про роботу:\nМісце роботи: Секретар\nОсоба пов'язана з:\nПЕТРЕНКО ПЕТРО ІВАНОВИЧ-НОВИЙ, Президент України; Офіс Президента України\n",
        ),
        added,
    ]);
    let third = import_snapshot_bytes(&db, doc2.as_bytes(), avgd_core::util::now_ms() as i64).unwrap();
    assert_eq!(
        (third.new_count, third.updated_count, third.verified_count, third.missing_count),
        (1, 2, 3, 1),
        "101 changed + 107 gained a relation; 104 is missing"
    );
    assert_eq!(
        (third.positions_added, third.positions_removed),
        (2, 1),
        "Радник restored, Президент archived, plus one position of the new person 108"
    );

    let persons = db.list_persons().unwrap();
    assert_eq!(persons.len(), 7, "missing records are kept, new one added");
    let p101b = persons.iter().find(|p| p.code == "nazk:101").unwrap();
    assert_eq!(p101b.id, p101.id, "identity survives a rename");
    assert_eq!(p101b.pib, "ПЕТРЕНКО ПЕТРО ІВАНОВИЧ-НОВИЙ");
    assert_eq!(p101b.organization, "ТОВ «Приклад»", "now the current position is Радник");
    assert_eq!(p101b.position, "Радник & консультант ТОВ «Приклад»");
    let card101 = db.get_person_card(p101.id).unwrap().unwrap();
    let pos: Vec<(&str, bool)> = card101["positions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["title"].as_str().unwrap(), p["active"].as_bool().unwrap()))
        .collect();
    assert!(pos.contains(&("Президент України", false)));
    assert!(pos.contains(&("Радник & консультант", true)));
    let p104b = persons.iter().find(|p| p.code == "nazk:104").unwrap();
    assert_eq!(p104b.status, "missing");
    assert_eq!(p104b.id, p104.id);
    let p108 = persons.iter().find(|p| p.code == "nazk:108").unwrap();
    assert_eq!(p108.category, "international");
    assert_eq!(p108.organization, "Міжнародна організація");

    // Relation change of 107 is journaled; the renamed 101 is linked by new ПІБ.
    let card107 = db.get_person_card(p107.id).unwrap().unwrap();
    let rels107 = card107["relations"].as_array().unwrap();
    assert_eq!(rels107.len(), 1);
    assert_eq!(rels107[0]["person_id"], p101.id, "unique match against the renamed person");
    assert_eq!(card107["changes"][0]["action"], "updated");
    assert_eq!(card107["changes"][0]["field"], "relations");
    assert_eq!(card107["changes"][0]["new_value"], "ПЕТРЕНКО ПЕТРО ІВАНОВИЧ-НОВИЙ, Президент України; Офіс Президента України");
    assert_eq!(p104b.related_names.len(), 2, "missing records keep stored relations");
    assert_eq!(
        db.get_person_card(p104.id).unwrap().unwrap()["relations"].as_array().unwrap().len(),
        2,
        "relations of a missing record are not wiped by absence"
    );
    // Same snapshot again: only verification, relations are not re-logged.
    let fourth = import_snapshot_bytes(&db, doc2.as_bytes(), avgd_core::util::now_ms() as i64).unwrap();
    assert_eq!((fourth.new_count, fourth.updated_count, fourth.missing_count, fourth.changes_count), (0, 0, 0, 0));

    // Broken / empty input never touches the registry and logs no run.
    let runs_before = db.list_runs(10, 0).unwrap().1;
    assert!(import_snapshot_bytes(&db, b"\xff\xfe\x00", 1).is_err());
    assert!(import_snapshot_bytes(&db, b"<html></html>", 1).is_err());
    let err = import_snapshot_bytes(&db, xml_doc(&[legal]).as_bytes(), 1).unwrap_err();
    assert!(err.contains("фізичної особи"), "unexpected error: {err}");
    assert_eq!(db.list_runs(10, 0).unwrap().1, runs_before);
    assert_eq!(db.source_person_count(SNAPSHOT_SOURCE_ID), 7);

    // Legacy rows in other sources are unaffected by snapshot-mode rules.
    let legacy = apply(&db, "s1", &meta("Org"), &[mrow("Легасі Особа", "", "", "Посада", "")], avgd_core::util::now_ms() as i64);
    assert_eq!(legacy.new_count, 1);
    let leg = db.list_persons().unwrap().into_iter().find(|p| p.pib == "Легасі Особа").unwrap();
    assert!(leg.code.starts_with("PEP-"), "legacy auto code preserved: {}", leg.code);
    assert_eq!(leg.position, "Посада");
}

#[test]
fn schema_migration_creates_safety_backup_and_new_columns_work() {
    use super::db::{MappedPosition, RegistryDb};
    let dir = temp_data("migrate_v1");
    {
        let db = RegistryDb::open(&dir).unwrap();
        assert_eq!(db.schema_version(), "2");
        let conn = rusqlite::Connection::open(db.db_path()).unwrap();
        conn.execute_batch(
            "ALTER TABLE positions DROP COLUMN organization; \
             ALTER TABLE positions DROP COLUMN org_code; \
             ALTER TABLE positions DROP COLUMN start_date; \
             ALTER TABLE positions DROP COLUMN end_date; \
             ALTER TABLE persons DROP COLUMN snapshot_kind; \
             ALTER TABLE persons DROP COLUMN snapshot_section; \
             UPDATE meta SET value = '1' WHERE key = 'schema_version';",
        )
        .unwrap();
    }
    let db = RegistryDb::open(&dir).unwrap();
    assert_eq!(db.schema_version(), "2");
    let backups = db.backups_list();
    assert!(
        backups.iter().any(|b| b.name.starts_with("pre-migration-v1-")),
        "pre-migration backup expected, got {:?}",
        backups.iter().map(|b| &b.name).collect::<Vec<_>>()
    );
    let run = db.create_run("manual", 10).unwrap();
    let mut row = mrow("Тест Особа", "", "", "Голова", "");
    row.positions = Some(vec![MappedPosition {
        title: "Голова".into(),
        organization: "Національний банк України".into(),
        org_code: "00032106".into(),
        start: "2022-10-07".into(),
        end: String::new(),
        active: true,
    }]);
    row.snapshot_kind = "Public".into();
    row.snapshot_section = "18".into();
    let out = db.apply_source_snapshot("s1", &meta("Org"), &[row], run, 10).unwrap();
    assert_eq!(out.new_count, 1);
    db.finish_run(run, "done", &out.as_run_totals(), "", 10).unwrap();
    let persons = db.list_persons().unwrap();
    let p = persons.iter().find(|p| p.pib == "Тест Особа").unwrap();
    let card = db.get_person_card(p.id).unwrap().unwrap();
    assert_eq!(card["positions"][0]["organization"], "Національний банк України");
    assert_eq!(card["positions"][0]["full_title"], "Голова Національного банку України");
    assert_eq!(card["snapshot_kind"], "Public");
    assert_eq!(card["snapshot_section"], "18");

    // Snapshot import creates a safety backup before applying.
    let doc = xml_doc(&[xml_block(
        "201",
        "БЕКУП ОСОБА",
        "БЕКУП",
        "ОСОБА",
        "01.01.1990",
        "Країна: Україна\nПублічний діяч\n18. Тест\n",
    )]);
    let _ = super::snapshot::import_snapshot_bytes(&db, doc.as_bytes(), 20).unwrap();
    let names: Vec<String> = db.backups_list().into_iter().map(|b| b.name).collect();
    assert!(names.iter().any(|n| n.starts_with("pre-import-")), "pre-import backup expected, got {names:?}");
}
