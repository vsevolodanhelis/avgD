use crate::registry::db::RegistryDb;
use crate::registry::sync::SyncManager;
use crate::update::UpdateManager;
use avgd_core::fetch::Fetcher;
use avgd_core::sources::Registry;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::RwLock;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub lang: String,
    pub theme: String,
    pub default_format: String,
    pub csv_sep: String,
    pub extra_columns: bool,
    /// Automatic registry refresh while the app window is open.
    pub auto_sync: bool,
    /// Hours between automatic refreshes (1..=168).
    pub sync_interval_hours: u32,
    /// Check GitHub Releases for a newer version (one request per day).
    pub check_updates: bool,
    /// Version the user dismissed with "Later" (banner hidden for it).
    pub skipped_version: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: "uk".into(),
            theme: "system".into(),
            default_format: "xlsx".into(),
            csv_sep: ";".into(),
            extra_columns: false,
            auto_sync: true,
            sync_interval_hours: 12,
            check_updates: true,
            skipped_version: String::new(),
        }
    }
}

pub struct AppState {
    pub data_dir: PathBuf,
    pub portable: bool,
    /// Source definitions registry (TOML files + embedded builtins).
    pub registry: RwLock<Registry>,
    pub fetcher: Fetcher,
    /// Persistent PEP registry (SQLite).
    pub db: RegistryDb,
    pub sync: SyncManager,
    pub settings: RwLock<Settings>,
    pub last_ping: AtomicU64,
    /// True while an offline XML snapshot import is being applied.
    pub importing: AtomicBool,
    pub builtin: &'static [(&'static str, &'static str)],
    pub no_exit: bool,
    /// Bundled seed database (`<exe dir>/seed/registry.db`) if shipped.
    pub seed_path: Option<PathBuf>,
    /// Built-in update check / downloader state.
    pub update: UpdateManager,
}

/// Location of the bundled seed database, if present. `AVGD_SEED_PATH`
/// overrides the default `<exe dir>/seed/registry.db` (used by tests/packaging).
pub fn seed_candidate() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("AVGD_SEED_PATH") {
        let p = PathBuf::from(p.trim());
        if !p.as_os_str().is_empty() && p.exists() {
            return Some(p);
        }
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let cand = dir.join("seed").join("registry.db");
    if cand.exists() {
        Some(cand)
    } else {
        None
    }
}

/// Applies the bundled seed only when the user has no registry yet: an
/// existing database is never overwritten. Returns `true` if the seed was copied.
fn ensure_first_run_seed(registry_dir: &Path, seed: Option<&Path>) -> Result<bool, String> {
    if registry_dir.join("registry.db").exists() {
        return Ok(false);
    }
    let Some(seed) = seed else {
        return Ok(false);
    };
    copy_seed(seed, registry_dir)?;
    Ok(true)
}

/// Copies the seed database into `<data>/registry/registry.db` on first run.
fn copy_seed(seed: &Path, registry_dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(registry_dir).map_err(|e| format!("Не вдалося створити теку реєстру: {e}"))?;
    let tmp = registry_dir.join("registry.db.seed-tmp");
    std::fs::copy(seed, &tmp).map_err(|e| format!("Не вдалося скопіювати вбудований знімок: {e}"))?;
    std::fs::rename(&tmp, registry_dir.join("registry.db")).map_err(|e| format!("Не вдалося застосувати вбудований знімок: {e}"))?;
    let marker = serde_json::json!({
        "seed": seed.display().to_string(),
        "applied_at": avgd_core::util::now_ms(),
        "version": env!("CARGO_PKG_VERSION"),
    });
    let _ = std::fs::write(registry_dir.join("seed_applied.json"), marker.to_string());
    Ok(())
}

impl AppState {
    pub fn new(data_dir: PathBuf, portable: bool, builtin: &'static [(&'static str, &'static str)], no_exit: bool) -> Result<AppState, String> {
        crate::logging::init(&data_dir);
        std::fs::create_dir_all(data_dir.join("sources")).map_err(|e| format!("Не вдалося створити теку джерел: {e}"))?;
        std::fs::create_dir_all(data_dir.join("exports")).map_err(|e| format!("Не вдалося створити теку експортів: {e}"))?;
        let seed_path = seed_candidate();
        let registry_dir = data_dir.join("registry");
        match ensure_first_run_seed(&registry_dir, seed_path.as_deref()) {
            Ok(true) => crate::logging::info(format!(
                "Перший запуск: вбудований знімок {} скопійовано в {}",
                seed_path.as_ref().map(|p| p.display().to_string()).unwrap_or_default(),
                registry_dir.join("registry.db").display()
            )),
            Ok(false) => {}
            Err(e) => crate::logging::warn(format!("Вбудований знімок не застосовано: {e}")),
        }
        let registry = Registry::load(&data_dir, builtin);
        let settings = load_settings_file(&data_dir).unwrap_or_default();
        let db = RegistryDb::open(&data_dir)?;
        Ok(AppState {
            data_dir,
            portable,
            registry: RwLock::new(registry),
            fetcher: Fetcher::new(),
            db,
            sync: SyncManager::default(),
            settings: RwLock::new(settings),
            last_ping: AtomicU64::new(0),
            importing: AtomicBool::new(false),
            builtin,
            no_exit,
            seed_path,
            update: UpdateManager::new(),
        })
    }

    pub fn seed_available(&self) -> bool {
        self.seed_path.as_ref().map(|p| p.exists()).unwrap_or(false)
    }

    pub fn log_dir(&self) -> PathBuf {
        crate::logging::log_dir(&self.data_dir)
    }

    pub fn reload_registry(&self) {
        let reg = Registry::load(&self.data_dir, self.builtin);
        *self.registry.write().unwrap() = reg;
    }

    pub fn save_settings(&self, s: &Settings) -> Result<(), String> {
        *self.settings.write().unwrap() = s.clone();
        let path = self.data_dir.join("settings.json");
        let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| e.to_string())
    }

    pub fn exports_dir(&self) -> PathBuf {
        self.data_dir.join("exports")
    }
}

pub fn load_settings_file(data_dir: &std::path::Path) -> Option<Settings> {
    let text = std::fs::read_to_string(data_dir.join("settings.json")).ok()?;
    let mut s = serde_json::from_str::<Settings>(&text).ok()?;
    s.sync_interval_hours = s.sync_interval_hours.clamp(1, 168);
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("avgd_state_{}_{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn seed_copy_only_on_first_run_and_load_seed_into_empty_db() {
        let base = temp_dir("seed");
        let xml = base.join("mini.xml");
        let doc = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<personlist>\n  <person>\n    <id>9001</id>\n    <name>СІД ОСОБА</name>\n    <prizv>СІД</prizv>\n    <fname>ОСОБА</fname>\n    <birth>01.01.1980</birth>\n    <bio>Країна: Україна\nПублічний діяч\n18. Тест\nВідомості про роботу:\nМісце роботи: Голова; Національний банк України\nДата початку: 2022-01-01 Дата завершення:\n</bio>\n  </person>\n</personlist>\n";
        std::fs::write(&xml, doc).unwrap();
        let seed = base.join("seed.db");
        let summary = crate::registry::snapshot::build_seed_db(&xml, &seed, 1_800_000_000_000).unwrap();
        assert_eq!(summary.rows, 1);
        assert!(seed.exists());
        {
            let c = rusqlite::Connection::open(&seed).unwrap();
            let snap: String = c
                .query_row("SELECT value FROM meta WHERE key = 'seed_snapshot'", [], |r| r.get(0))
                .unwrap();
            assert_eq!(snap, "NACP ShortPEP 02.2025");
            let ver: String = c.query_row("SELECT value FROM meta WHERE key = 'schema_version'", [], |r| r.get(0)).unwrap();
            assert_eq!(ver, "2");
        }
        let reg_dir = base.join("data").join("registry");
        assert!(ensure_first_run_seed(&reg_dir, Some(&seed)).unwrap());
        assert!(reg_dir.join("registry.db").exists());
        assert!(reg_dir.join("seed_applied.json").exists());
        // Second call must not overwrite the user's database.
        std::fs::write(reg_dir.join("registry.db"), b"user-data").unwrap();
        assert!(!ensure_first_run_seed(&reg_dir, Some(&seed)).unwrap());
        assert_eq!(std::fs::read(reg_dir.join("registry.db")).unwrap(), b"user-data");
        // Loading the seed into an already opened empty registry.
        let data2 = base.join("data2");
        let db2 = RegistryDb::open(&data2).unwrap();
        let n = db2.load_seed(&seed).unwrap();
        assert_eq!(n, 1);
        assert_eq!(db2.person_count().unwrap(), 1);
        assert!(db2.load_seed(&seed).is_err(), "non-empty registry is not overwritten");
        let card = db2.get_person_card(1).unwrap().unwrap();
        assert_eq!(card["positions"][0]["full_title"], "Голова Національного банку України");
    }

    #[test]
    fn settings_defaults_and_backwards_compatible_load() {
        let base = temp_dir("settings");
        // Old settings.json without the update fields still loads with defaults.
        std::fs::write(
            base.join("settings.json"),
            r#"{"lang":"en","theme":"dark","default_format":"csv","csv_sep":";","extra_columns":false,"auto_sync":false,"sync_interval_hours":999}"#,
        )
        .unwrap();
        let s = load_settings_file(&base).unwrap();
        assert_eq!(s.lang, "en");
        assert!(s.check_updates, "new update check defaults to on");
        assert_eq!(s.skipped_version, "");
        assert_eq!(s.sync_interval_hours, 168);
    }
}
