//! Local file logging (rotating `logs/avgd.log`), crash log on panic and a
//! native error dialog for startup failures.
//!
//! Everything stays on the user's machine: no telemetry, no network calls.
//! Log lines contain ids, counts and paths only — never registry payloads.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024;
const LOG_FILE: &str = "avgd.log";
const OLD_LOG_FILE: &str = "avgd.old.log";

struct Logger {
    dir: PathBuf,
    file: Option<std::fs::File>,
}

static LOGGER: Mutex<Option<Logger>> = Mutex::new(None);

pub fn log_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("logs")
}

pub fn log_file(data_dir: &Path) -> PathBuf {
    log_dir(data_dir).join(LOG_FILE)
}

/// Points the logger at `<data_dir>/logs` and creates the directory.
pub fn init(data_dir: &Path) {
    let dir = log_dir(data_dir);
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut g) = LOGGER.lock() {
        *g = Some(Logger { dir, file: None });
    }
}

#[allow(dead_code)]
fn debug_enabled() -> bool {
    std::env::var("AVGD_LOG").map(|v| v.eq_ignore_ascii_case("debug")).unwrap_or(false)
}

fn write_line(level: &str, msg: &str) {
    let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
    let line = format!("{ts} [{level}] {msg}\n");
    let Ok(mut g) = LOGGER.lock() else { return };
    let Some(logger) = g.as_mut() else {
        return;
    };
    let path = logger.dir.join(LOG_FILE);
    if let Ok(m) = std::fs::metadata(&path) {
        if m.len() >= MAX_LOG_BYTES {
            let old = logger.dir.join(OLD_LOG_FILE);
            let _ = std::fs::remove_file(&old);
            let _ = std::fs::rename(&path, &old);
            logger.file = None;
        }
    }
    if logger.file.is_none() {
        logger.file = OpenOptions::new().create(true).append(true).open(&path).ok();
    }
    if let Some(f) = logger.file.as_mut() {
        let _ = f.write_all(line.as_bytes());
        let _ = f.flush();
    }
}

pub fn info(msg: impl AsRef<str>) {
    write_line("INFO", msg.as_ref());
}

pub fn warn(msg: impl AsRef<str>) {
    write_line("WARN", msg.as_ref());
}

pub fn error(msg: impl AsRef<str>) {
    write_line("ERROR", msg.as_ref());
}

#[allow(dead_code)]
pub fn debug(msg: impl AsRef<str>) {
    if debug_enabled() {
        write_line("DEBUG", msg.as_ref());
    }
}

/// Writes `logs/crash-<stamp>.txt` (with a backtrace) if the process panics.
pub fn install_panic_hook(data_dir: PathBuf) {
    std::panic::set_hook(Box::new(move |info| {
        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
        let text = format!(
            "AvgD {} panic\n{info}\n\nBacktrace:\n{}\n",
            env!("CARGO_PKG_VERSION"),
            std::backtrace::Backtrace::force_capture()
        );
        let dir = log_dir(&data_dir);
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join(format!("crash-{stamp}.txt")), &text);
        write_line("ERROR", &format!("PANIC: {info}"));
        eprintln!("{text}");
    }));
}

/// Native message box for fatal startup errors in the GUI build (where stderr
/// is not visible). On other platforms falls back to stderr.
pub fn show_error_dialog(title: &str, text: &str) {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let t: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        let m: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            MessageBoxW(std::ptr::null_mut(), m.as_ptr(), t.as_ptr(), MB_OK | MB_ICONERROR);
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        eprintln!("{title}: {text}");
    }
}

/// Builds the text for the startup error dialog (includes the log path).
pub fn startup_error_text(data_dir: &Path, msg: &str) -> String {
    format!(
        "{msg}\n\nТека даних: {}\nЖурнал: {}\n\nПеревірте вільне місце на диску та права доступу. \
         Резервні копії реєстру лежать у теці registry\\backups.",
        data_dir.display(),
        log_file(data_dir).display()
    )
}
