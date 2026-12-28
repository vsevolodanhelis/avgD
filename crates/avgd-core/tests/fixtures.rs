//! Offline regression tests over saved HTML snapshots of the builtin sources.
//!
//! Fixtures live in `tests/fixtures/<id>.html` and were captured from the live
//! official pages (see `tests/fixtures/README.md`). They let us verify the
//! selectors without network access and catch page-layout drift early.

use avgd_core::engine::extract_offline;
use avgd_core::sources::parse_def;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// (source id, expected number of rows in the saved snapshot)
const CASES: &[(&str, usize)] = &[
    ("nbu", 13),
    ("nazk", 5),
    ("cvk", 15),
    ("vkksu", 16),
    ("nrada", 8),
    ("hcj", 21),
    ("rp", 4),
    ("rp-cleni", 2),
];

#[test]
fn builtin_sources_extract_from_saved_fixtures() {
    let root = repo_root();
    let mut total = 0usize;
    for (id, expected) in CASES {
        let toml_path = root.join("sources").join("builtin").join(format!("{id}.toml"));
        let toml_text = std::fs::read_to_string(&toml_path)
            .unwrap_or_else(|e| panic!("{}: {e}", toml_path.display()));
        let def = parse_def(&toml_text).unwrap_or_else(|e| panic!("{id}: invalid TOML: {e}"));
        assert_eq!(def.id, *id, "source id mismatch in {id}.toml");

        let fixture_path = root.join("tests").join("fixtures").join(format!("{id}.html"));
        let html = std::fs::read_to_string(&fixture_path)
            .unwrap_or_else(|e| panic!("{}: {e}", fixture_path.display()));
        let base = def.url.clone().unwrap_or_else(|| "https://example.invalid/".to_string());
        let out = extract_offline(&def, &html, &base).unwrap_or_else(|e| panic!("{id}: extract failed: {}", e.message));

        assert_eq!(out.rows.len(), *expected, "{id}: row count changed (page layout drift?)");
        assert_eq!(out.columns.len(), def.fields.len(), "{id}: column count");
        for (i, row) in out.rows.iter().enumerate() {
            let pib = row.cells.get("pib").map(String::as_str).unwrap_or("");
            let position = row.cells.get("position").map(String::as_str).unwrap_or("");
            assert!(!pib.trim().is_empty(), "{id}: row {} has empty pib", i + 1);
            assert!(!position.trim().is_empty(), "{id}: row {} has empty position", i + 1);
            if let Some(profile) = row.cells.get("profile") {
                if !profile.is_empty() {
                    assert!(profile.starts_with("http"), "{id}: row {} profile is not a URL: {profile}", i + 1);
                }
            }
        }
        total += out.rows.len();
    }
    assert_eq!(total, 84, "total rows across builtin sources");
}
