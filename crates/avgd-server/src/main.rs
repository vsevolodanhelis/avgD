#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! AvgD — lightweight metadata extractor with a local web UI.
//!
//! Without arguments (or with `gui`) the binary opens a native WebView2 window
//! and runs the local server in-process; `serve` keeps the classic browser
//! mode, and `probe` / `test-source` / `lookup` are console commands.

mod api;
mod builtin;
mod gui;
mod logging;
mod registry;
mod state;
mod update;

use avgd_core::engine::{build_search_url, extract_generic, extract_with_source, outcome_to_result, resolve, Resolved};
use avgd_core::fetch::{quick_title, Fetcher};
use avgd_core::model::ExtractionResult;
use avgd_core::sources::parse_def;
use avgd_core::util::{looks_like_url, normalize_url, now_ms};
use state::AppState;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;

const DEFAULT_PORT: u16 = 17373;
const PORT_TRIES: u16 = 50;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Release builds use the GUI subsystem (no console window on double-click),
    // so console commands attach to the parent terminal explicitly.
    #[cfg(windows)]
    if !args.is_empty() {
        attach_parent_console();
    }
    let code = match args.first().map(String::as_str) {
        None => gui_entry(&[]),
        Some("gui") => gui_args(&args[1..]),
        // `avgd --port N --data-dir DIR [--browser]` is the same as `avgd gui ...`.
        Some(first) if is_gui_flag(first) => gui_args(&args),
        _ => run_runtime_async(args),
    };
    std::process::exit(code);
}

fn is_gui_flag(arg: &str) -> bool {
    matches!(arg, "--port" | "--data-dir" | "--browser")
        || arg.starts_with("--port=")
        || arg.starts_with("--data-dir=")
}

/// Window mode arguments: with `--browser` it degrades to the classic `serve` mode.
fn gui_args(gargs: &[String]) -> i32 {
    if has_flag(gargs, "--browser") {
        let filtered: Vec<String> = gargs.iter().filter(|a| a.as_str() != "--browser").cloned().collect();
        run_runtime_serve(&filtered)
    } else {
        gui_entry(gargs)
    }
}

/// Attaches to the console of the calling terminal (GUI-subsystem release build).
#[cfg(windows)]
fn attach_parent_console() {
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn run_runtime_async(args: Vec<String>) -> i32 {
    let rt = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("Не вдалося запустити середовище виконання: {e}");
            return 1;
        }
    };
    rt.block_on(async_main(args))
}

fn run_runtime_serve(args: &[String]) -> i32 {
    let rt = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("Не вдалося запустити середовище виконання: {e}");
            return 1;
        }
    };
    rt.block_on(serve_cmd(args))
}

fn gui_entry(args: &[String]) -> i32 {
    let (data_dir, portable) = resolve_data_dir(flag_value(args, "--data-dir"));
    logging::init(&data_dir);
    logging::install_panic_hook(data_dir.clone());
    logging::info(format!(
        "Запуск AvgD {} (GUI), тека даних: {}, портативно: {}",
        env!("CARGO_PKG_VERSION"),
        data_dir.display(),
        portable
    ));
    let port_arg = flag_value(args, "--port").or_else(|| std::env::var("AVGD_PORT").ok());
    let start_port: u16 = port_arg.and_then(|p| p.parse().ok()).unwrap_or(DEFAULT_PORT);
    gui::run(gui::GuiOpts { data_dir, portable, start_port })
}

async fn async_main(args: Vec<String>) -> i32 {
    match args.first().map(|s| s.as_str()) {
        None => serve_cmd(&args).await,
        Some("serve") => serve_cmd(&args[1..]).await,
        Some("probe") => probe_cmd(&args[1..]).await,
        Some("test-source") => test_source_cmd(&args[1..]).await,
        Some("lookup") => lookup_cmd(&args[1..]).await,
        Some("seed-db") => seed_db_cmd(&args[1..]),
        Some("restore-backup") => restore_backup_cmd(&args[1..]),
        Some("apply-update") => update::apply_update_cmd(&args[1..]),
        Some("help") | Some("--help") | Some("-h") => {
            print_help();
            0
        }
        Some("--version") | Some("-V") | Some("version") => {
            println!("avgd {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Some(other) => {
            eprintln!("Невідома команда: {other}\n");
            print_help();
            2
        }
    }
}

fn print_help() {
    println!(
        "AvgD {} — швидкий видобувач даних і метаданих із вебсторінок\n\n\
         Використання:\n  \
           avgd [gui] [--port N] [--data-dir DIR] [--browser]\n      \
             відкрити інтерфейс у власному вікні WebView2 (без аргументів — те саме);\n      \
             --browser — відкрити у браузері замість вікна\n  \
           avgd serve [--no-open] [--no-exit] [--port N] [--data-dir DIR]\n      \
             запустити локальний веб-сервер для браузера (типово http://127.0.0.1:{DEFAULT_PORT})\n  \
           avgd probe <url>\n      \
             перевірити доступність сторінки (robots.txt, кодування, розмір)\n  \
           avgd test-source <файл.toml> [url]\n      \
             прогнати джерело на живій сторінці й показати кількість записів\n  \
           avgd lookup <url|запит> [--source ID] [--json] [--refresh] [--data-dir DIR]\n      \
             виконати пошук у консолі\n  \
           avgd seed-db --snapshot <xml> --out <registry.db>\n      \
             зібрати компактну seed-базу реєстру зі знімка НАЗК\n  \
           avgd restore-backup <файл.db> [--data-dir DIR]\n      \
             відновити реєстр із резервної копії (поточна БД зберігається як pre-restore-*.db)\n  \
           avgd --version | --help\n\n\
         Тека даних: поруч із avgd.exe за наявності маркера avgd.portable (підтека data),\n\
         інакше %APPDATA%\\avgd. Змінні: AVGD_DATA_DIR, AVGD_PORT, AVGD_NO_OPEN=1, AVGD_LOG=debug,\n\
         AVGD_UPDATE_URL (перевизначити URL маніфесту оновлень), AVGD_SEED_PATH (шлях до seed-бази).",
        env!("CARGO_PKG_VERSION")
    );
}

// ---------------------------------------------------------------------------
// Data directory

fn resolve_data_dir(override_dir: Option<String>) -> (PathBuf, bool) {
    if let Some(d) = override_dir.filter(|s| !s.trim().is_empty()) {
        return (PathBuf::from(d), false);
    }
    if let Ok(d) = std::env::var("AVGD_DATA_DIR") {
        if !d.trim().is_empty() {
            return (PathBuf::from(d), false);
        }
    }
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf()));
    if let Some(dir) = &exe_dir {
        if dir.join("avgd.portable").exists() {
            return (dir.join("data"), true);
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.trim().is_empty() {
            return (PathBuf::from(appdata).join("avgd"), false);
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        if !home.trim().is_empty() {
            return (PathBuf::from(home).join(".avgd"), false);
        }
    }
    (PathBuf::from("avgd-data"), true)
}

// ---------------------------------------------------------------------------
// serve

fn flag_value(args: &[String], name: &str) -> Option<String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == name {
            return args.get(i + 1).cloned();
        }
        if let Some(rest) = args[i].strip_prefix(&format!("{name}=")) {
            return Some(rest.to_string());
        }
        i += 1;
    }
    None
}

fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

async fn serve_cmd(args: &[String]) -> i32 {
    let no_open = has_flag(args, "--no-open") || std::env::var("AVGD_NO_OPEN").map(|v| v == "1").unwrap_or(false);
    let no_exit = has_flag(args, "--no-exit") || std::env::var("AVGD_NO_EXIT").map(|v| v == "1").unwrap_or(false);
    let port_arg = flag_value(args, "--port").or_else(|| std::env::var("AVGD_PORT").ok());
    let start_port: u16 = port_arg.and_then(|p| p.parse().ok()).unwrap_or(DEFAULT_PORT);
    let (data_dir, portable) = resolve_data_dir(flag_value(args, "--data-dir"));
    logging::init(&data_dir);
    logging::install_panic_hook(data_dir.clone());
    logging::info(format!(
        "Запуск AvgD {} (serve), тека даних: {}, портативно: {}",
        env!("CARGO_PKG_VERSION"),
        data_dir.display(),
        portable
    ));

    let state = match AppState::new(data_dir.clone(), portable, builtin::BUILTIN, no_exit) {
        Ok(s) => Arc::new(s),
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    state.last_ping.store(now_ms(), Ordering::Relaxed);
    tokio::spawn(registry::sync::scheduler_loop(state.clone()));

    let mut listener_opt: Option<TcpListener> = None;
    let mut last_err = String::new();
    for offset in 0..PORT_TRIES {
        let Some(port) = start_port.checked_add(offset) else { break };
        match TcpListener::bind(("127.0.0.1", port)).await {
            Ok(l) => {
                listener_opt = Some(l);
                break;
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    let Some(listener) = listener_opt else {
        eprintln!(
            "Не вдалося відкрити локальний порт (перевірено {start_port}..{}): {last_err}",
            start_port.saturating_add(PORT_TRIES - 1)
        );
        return 1;
    };
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(start_port);
    let url = format!("http://127.0.0.1:{port}/");

    // Heartbeat watchdog: the page pings every few seconds; when all tabs are
    // closed (or the process was left behind) the server exits by itself.
    if !no_exit {
        let st = state.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(5)).await;
                if st.no_exit {
                    continue;
                }
                let last = st.last_ping.load(Ordering::Relaxed);
                if last > 0 && now_ms().saturating_sub(last) > 95_000 {
                    std::process::exit(0);
                }
            }
        });
    }

    let app = api::router(state.clone());
    {
        let reg = state.registry.read().unwrap();
        println!("AvgD {} — {url}", env!("CARGO_PKG_VERSION"));
        println!("Джерел: {} (вбудованих: {}), тека даних: {}", reg.defs.len(), builtin::BUILTIN.len(), data_dir.display());
        for e in &reg.errors {
            eprintln!("Увага: {e}");
        }
        let _ = std::io::stdout().flush();
    }
    if !no_open {
        open_browser(&url);
    }

    if let Err(e) = axum::serve(listener, app).await {
        eprintln!("Помилка сервера: {e}");
        return 1;
    }
    0
}

fn open_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

// ---------------------------------------------------------------------------
// seed-db: build a compact seed registry from an NACP snapshot XML file

fn seed_db_cmd(args: &[String]) -> i32 {
    let Some(snapshot) = flag_value(args, "--snapshot").or_else(|| args.iter().find(|a| !a.starts_with("--")).cloned()) else {
        eprintln!("Використання: avgd seed-db --snapshot <Shortpep.xml> --out <registry.db>");
        return 2;
    };
    let Some(out) = flag_value(args, "--out") else {
        eprintln!("Вкажіть --out <registry.db>");
        return 2;
    };
    let started = now_ms() as i64;
    match registry::snapshot::build_seed_db(Path::new(&snapshot), Path::new(&out), started) {
        Ok(s) => {
            let bytes = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
            println!(
                "seed-db: {} (осіб {}, позицій {}, активних {}, {} байт)",
                out, s.rows, s.positions, s.active_positions, bytes
            );
            0
        }
        Err(e) => {
            eprintln!("Помилка seed-db: {e}");
            1
        }
    }
}

// ---------------------------------------------------------------------------
// restore-backup: replace the live registry with a backup copy

fn restore_backup_cmd(args: &[String]) -> i32 {
    let Some(src_arg) = args.iter().find(|a| !a.starts_with("--")).cloned() else {
        eprintln!("Використання: avgd restore-backup <файл.db> [--data-dir DIR]");
        return 2;
    };
    let src = PathBuf::from(&src_arg);
    if !src.exists() {
        eprintln!("Файл резервної копії не знайдено: {}", src.display());
        return 1;
    }
    let (data_dir, _) = resolve_data_dir(flag_value(args, "--data-dir"));
    let reg_dir = data_dir.join("registry");
    let backups = reg_dir.join("backups");
    if let Err(e) = std::fs::create_dir_all(&backups) {
        eprintln!("Не вдалося створити теку резервних копій: {e}");
        return 1;
    }
    // Validate the backup before touching the live database.
    match rusqlite::Connection::open_with_flags(&src, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY) {
        Ok(c) => {
            let check: Result<String, _> = c.query_row("PRAGMA quick_check", [], |r| r.get(0));
            if check.as_deref() != Ok("ok") {
                eprintln!("Файл не є цілісною базою SQLite: {}", src.display());
                return 1;
            }
            let has_persons: i64 = c
                .query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='persons'", [], |r| r.get(0))
                .unwrap_or(0);
            if has_persons == 0 {
                eprintln!("У файлі немає таблиці persons — це не база реєстру AvgD");
                return 1;
            }
        }
        Err(e) => {
            eprintln!("Не вдалося відкрити резервну копію: {e}");
            return 1;
        }
    }
    let live = reg_dir.join("registry.db");
    if live.exists() {
        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S-%3f");
        let safety = backups.join(format!("pre-restore-{stamp}.db"));
        if let Err(e) = std::fs::copy(&live, &safety) {
            eprintln!("Не вдалося зберегти поточну базу перед відновленням: {e}");
            return 1;
        }
        println!("Поточну базу збережено: {}", safety.display());
    }
    for suffix in ["registry.db-wal", "registry.db-shm"] {
        let _ = std::fs::remove_file(reg_dir.join(suffix));
    }
    let tmp = reg_dir.join("registry.db.restore-tmp");
    if let Err(e) = std::fs::copy(&src, &tmp).and_then(|_| std::fs::rename(&tmp, &live)) {
        eprintln!("Не вдалося відновити базу: {e}");
        return 1;
    }
    println!("Реєстр відновлено з {} → {}", src.display(), live.display());
    0
}

// ---------------------------------------------------------------------------
// probe

async fn probe_cmd(args: &[String]) -> i32 {
    let Some(raw) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("Використання: avgd probe <url>");
        return 2;
    };
    let url = match normalize_url(raw) {
        Ok(u) => u.to_string(),
        Err(e) => {
            eprintln!("Некоректний URL: {e}");
            return 2;
        }
    };
    let fetcher = Fetcher::new();
    match fetcher.probe(&url).await {
        Ok(info) => {
            let title = fetcher.cached(&url).and_then(|p| quick_title(&p.text));
            let mut v = serde_json::to_value(&info).unwrap_or_default();
            if let serde_json::Value::Object(ref mut m) = v {
                m.insert("title".into(), serde_json::json!(title));
            }
            println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
            0
        }
        Err(e) => {
            eprintln!("{} [{}]{}", e.message, e.code, e.detail.map(|d| format!(" — {d}")).unwrap_or_default());
            1
        }
    }
}

// ---------------------------------------------------------------------------
// test-source

async fn test_source_cmd(args: &[String]) -> i32 {
    let positional: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let Some(path) = positional.first() else {
        eprintln!("Використання: avgd test-source <файл.toml> [url]");
        return 2;
    };
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Не вдалося прочитати {path}: {e}");
            return 1;
        }
    };
    let def = match parse_def(&text) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Помилка джерела: {e}");
            return 1;
        }
    };
    let url = match positional.get(1) {
        Some(u) if looks_like_url(u) => match normalize_url(u) {
            Ok(u) => u.to_string(),
            Err(e) => {
                eprintln!("Некоректний URL: {e}");
                return 2;
            }
        },
        Some(q) => match &def.search_url {
            Some(t) => build_search_url(t, q),
            None => {
                eprintln!("«{q}» не схоже на URL, а джерело не має search_url");
                return 2;
            }
        },
        None => match &def.url {
            Some(u) => u.clone(),
            None => {
                eprintln!("Вкажіть URL: avgd test-source <файл.toml> <url>");
                return 2;
            }
        },
    };
    let refresh = !has_flag(args, "--cache");
    let fetcher = Fetcher::new();
    let started = now_ms();
    match extract_with_source(&def, &fetcher, &url, Path::new("."), refresh, None).await {
        Ok(out) => {
            let total = out.rows.len();
            println!("Джерело: {} — {} [{}]", def.id, def.name, def.kind);
            println!("URL: {} (сторінок: {}, за {} мс)", out.final_url, out.pages, now_ms().saturating_sub(started));
            println!("Рядків: {total}");
            for c in &out.columns {
                let filled = out.rows.iter().filter(|r| r.cells.get(&c.key).map(|v| !v.trim().is_empty()).unwrap_or(false)).count();
                println!("  {:16} {:26} {filled}/{total}", c.key, c.label);
            }
            for w in &out.warnings {
                println!("! {}: {}", w.code, w.message);
            }
            println!("--- перші 20 рядків ---");
            for r in out.rows.iter().take(20) {
                let line: Vec<String> = def
                    .fields
                    .iter()
                    .map(|f| format!("{}={}", f.key, r.cells.get(&f.key).cloned().unwrap_or_default()))
                    .collect();
                println!("{}", line.join(" | "));
            }
            if total == 0 {
                eprintln!("Рядків немає — перевірте селектори");
                1
            } else {
                0
            }
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

// ---------------------------------------------------------------------------
// lookup

fn print_result(res: &ExtractionResult, as_json: bool) -> std::io::Result<()> {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    if as_json {
        let s = serde_json::to_string_pretty(res).unwrap_or_default();
        out.write_all(s.as_bytes())?;
        out.write_all(b"\n")?;
        return Ok(());
    }
    let labels: Vec<String> = res.columns.iter().map(|c| c.label.clone()).collect();
    let rows: Vec<Vec<String>> = res
        .rows
        .iter()
        .map(|r| res.columns.iter().map(|c| r.cells.get(&c.key).cloned().unwrap_or_default()).collect())
        .collect();
    let bytes = avgd_export::to_txt(&avgd_export::Table { labels: &labels, rows: &rows });
    out.write_all(&bytes)?;
    for w in &res.warnings {
        eprintln!("! {}", w.message);
    }
    Ok(())
}

async fn lookup_cmd(args: &[String]) -> i32 {
    let positional: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let Some(input) = positional.first() else {
        eprintln!("Використання: avgd lookup <url|запит> [--source ID] [--json] [--refresh]");
        return 2;
    };
    let source_id = flag_value(args, "--source");
    let as_json = has_flag(args, "--json");
    let refresh = has_flag(args, "--refresh");
    let (data_dir, portable) = resolve_data_dir(flag_value(args, "--data-dir"));
    let state = match AppState::new(data_dir, portable, builtin::BUILTIN, true) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    let started = now_ms();

    let (resolved, def_opt) = {
        let reg = state.registry.read().unwrap();
        let resolved = match resolve(&reg, input, source_id.as_deref()) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        };
        let def = match &resolved {
            Resolved::Url { matched: Some(m), .. } => reg.get(&m.source_id).cloned(),
            Resolved::Query { candidates } if candidates.len() == 1 => reg.get(&candidates[0].source_id).cloned(),
            _ => None,
        };
        (resolved, def)
    };

    let result: Result<ExtractionResult, avgd_core::AppError> = match resolved {
        Resolved::Url { url, matched: Some(_) } => match def_opt {
            Some(def) => extract_with_source(&def, &state.fetcher, &url, &state.data_dir, refresh, None)
                .await
                .map(|out| outcome_to_result("single", &def, input, out, started)),
            None => Err(avgd_core::AppError::new("source_not_found", "Джерело не знайдено")),
        },
        Resolved::Url { url, matched: None } => extract_generic(&state.fetcher, &url, refresh).await,
        Resolved::Query { candidates } => {
            if candidates.is_empty() {
                Err(avgd_core::AppError::new(
                    "no_search_source",
                    "Жодне джерело не підтримує пошук за запитом. Введіть URL сторінки.",
                ))
            } else if candidates.len() > 1 {
                let mut msg = String::from("Кілька джерел підтримують пошук — вкажіть --source:");
                for c in &candidates {
                    msg.push_str(&format!("\n  {} — {} ({})", c.source_id, c.name, c.target_url));
                }
                Err(avgd_core::AppError::new("choose_source", msg))
            } else {
                let cand = &candidates[0];
                match def_opt {
                    Some(def) => extract_with_source(&def, &state.fetcher, &cand.target_url, &state.data_dir, refresh, None)
                        .await
                        .map(|out| outcome_to_result("single", &def, input, out, started)),
                    None => Err(avgd_core::AppError::new("source_not_found", "Джерело не знайдено")),
                }
            }
        }
        Resolved::Empty => Err(avgd_core::AppError::invalid_input("Порожній запит")),
    };

    match result {
        Ok(res) => {
            if let Err(e) = print_result(&res, as_json) {
                eprintln!("Не вдалося вивести результат: {e}");
                return 1;
            }
            0
        }
        Err(e) => {
            eprintln!("{}", e.message);
            if let Some(d) = e.detail {
                eprintln!("{d}");
            }
            1
        }
    }
}
