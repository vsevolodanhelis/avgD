//! Desktop window mode (`avgd.exe` with no arguments, or `avgd gui`).
//!
//! Starts the local server and opens the UI in a native WebView2 window.
//! Closing the window exits the process together with its server. Launching
//! again while an instance from the same data directory is alive brings that
//! window to the front instead of starting a second copy. If WebView2 cannot
//! be initialised we silently fall back to the default browser (and keep the
//! server alive while the page sends its heartbeat).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::WindowBuilder;
use wry::{NewWindowResponse, PermissionKind, PermissionResponse, WebContext, WebViewBuilder};

use crate::state::AppState;
use crate::{api, builtin, logging, open_browser};
use avgd_core::util::now_ms;

const INSTANCE_FILE: &str = "instance.json";
const DEFAULT_HEARTBEAT_TIMEOUT_MS: u64 = 95_000;

pub struct GuiOpts {
    pub data_dir: PathBuf,
    pub portable: bool,
    pub start_port: u16,
}

fn instance_path(data_dir: &Path) -> PathBuf {
    data_dir.join(INSTANCE_FILE)
}

fn read_instance(data_dir: &Path) -> Option<(u16, u32)> {
    let text = std::fs::read_to_string(instance_path(data_dir)).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let port = v.get("port").and_then(|p| p.as_u64()).and_then(|p| u16::try_from(p).ok())?;
    let pid = v.get("pid").and_then(|p| p.as_u64()).and_then(|p| u32::try_from(p).ok()).unwrap_or(0);
    Some((port, pid))
}

fn read_instance_port(data_dir: &Path) -> Option<u16> {
    read_instance(data_dir).map(|(port, _)| port)
}

fn write_instance(data_dir: &Path, port: u16) {
    let _ = std::fs::create_dir_all(data_dir);
    let v = serde_json::json!({ "port": port, "pid": std::process::id() });
    let _ = std::fs::write(instance_path(data_dir), v.to_string());
}

fn remove_instance(data_dir: &Path, port: u16) {
    if read_instance_port(data_dir) == Some(port) {
        let _ = std::fs::remove_file(instance_path(data_dir));
    }
}

/// Minimal HTTP check that a running AvgD server answers on 127.0.0.1:port.
fn ping_health(port: u16) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_millis(350)) else {
        return false;
    };
    let _ = s.set_read_timeout(Some(Duration::from_millis(700)));
    let _ = s.set_write_timeout(Some(Duration::from_millis(700)));
    let req = format!("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    if s.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let mut buf = [0u8; 1024];
    let mut total: Vec<u8> = Vec::new();
    loop {
        match s.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                total.extend_from_slice(&buf[..n]);
                if total.len() >= 4096 {
                    break;
                }
                // The health payload is tiny; stop as soon as we can see its start.
                if total.windows(11).any(|w| w == b"\"name\":\"AvgD\"") {
                    break;
                }
            }
        }
    }
    let text = String::from_utf8_lossy(&total);
    text.starts_with("HTTP/1.1 200") && text.contains("\"name\":\"AvgD\"")
}

/// Brings the window of an already running instance (by process id) back to
/// the foreground. Returns `false` if that process has no visible window.
#[cfg(windows)]
fn focus_existing_window(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
        SetForegroundWindow, ShowWindow, SwitchToThisWindow, SW_RESTORE, SW_SHOW,
    };

    struct Search {
        pid: u32,
        found: HWND,
    }

    unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> i32 {
        let search = &mut *(lparam as *mut Search);
        let mut owner = 0u32;
        GetWindowThreadProcessId(hwnd, &mut owner);
        // tao also owns a visible helper window ("Tao Thread Event Target")
        // without a title; the real frame is the visible titled one.
        if owner == search.pid && IsWindowVisible(hwnd) != 0 && GetWindowTextLengthW(hwnd) > 0 {
            search.found = hwnd;
            return 0; // stop enumeration
        }
        1
    }

    let mut search = Search { pid, found: std::ptr::null_mut() };
    unsafe {
        EnumWindows(Some(visit), &mut search as *mut Search as LPARAM);
        if search.found.is_null() {
            return false;
        }
        if IsIconic(search.found) != 0 {
            ShowWindow(search.found, SW_RESTORE);
        } else {
            ShowWindow(search.found, SW_SHOW);
        }
        // SetForegroundWindow alone is often refused for a window owned by
        // another process; SwitchToThisWindow reliably raises it instead.
        BringWindowToTop(search.found);
        SwitchToThisWindow(search.found, 1);
        SetForegroundWindow(search.found);
    }
    true
}

#[cfg(not(windows))]
fn focus_existing_window(_pid: u32) -> bool {
    false
}

/// Entry point for the window mode. Never returns while the window is open.
pub fn run(opts: GuiOpts) -> i32 {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
        let id: Vec<u16> = "AvgD.Registry".encode_utf16().chain(std::iter::once(0)).collect();
        let _ = SetCurrentProcessExplicitAppUserModelID(id.as_ptr());
    }
    // 1) An instance from the same data directory is already running: bring
    //    its window to the front instead of starting a second copy. (Two
    //    WebView2 windows cannot share one profile directory at the same time.)
    if let Some((port, pid)) = read_instance(&opts.data_dir) {
        if ping_health(port) {
            if pid != 0 {
                // The window may still be appearing right after the first launch.
                for _ in 0..12 {
                    if focus_existing_window(pid) {
                        return 0;
                    }
                    std::thread::sleep(Duration::from_millis(150));
                }
            }
            // No window to focus (e.g. the first instance fell back to the
            // browser): just open the same running server in the browser.
            open_browser(&format!("http://127.0.0.1:{port}/"));
            return 0;
        }
    }

    // 2) Start our own server in this process.
    let rt = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("Не вдалося запустити середовище виконання: {e}");
            return 1;
        }
    };
    let state = match AppState::new(opts.data_dir.clone(), opts.portable, builtin::BUILTIN, true) {
        Ok(s) => Arc::new(s),
        Err(e) => {
            logging::error(format!("Не вдалося запустити застосунок: {e}"));
            logging::show_error_dialog("AvgD — помилка запуску", &logging::startup_error_text(&opts.data_dir, &e));
            return 1;
        }
    };
    state.last_ping.store(now_ms(), Ordering::Relaxed);
    rt.spawn(crate::registry::sync::scheduler_loop(state.clone()));
    let listener = match rt.block_on(bind_listener(opts.start_port)) {
        Ok(l) => l,
        Err(e) => {
            logging::error(format!("Не вдалося відкрити локальний порт: {e}"));
            logging::show_error_dialog("AvgD — помилка запуску", &e);
            return 1;
        }
    };
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(opts.start_port);
    logging::info(format!("Локальний сервер: http://127.0.0.1:{port}/"));
    let st_srv = state.clone();
    rt.spawn(async move {
        let app = api::router(st_srv);
        if let Err(e) = axum::serve(listener, app).await {
            eprintln!("Помилка сервера: {e}");
        }
    });
    write_instance(&opts.data_dir, port);
    let url = format!("http://127.0.0.1:{port}/");
    let code = show_window_or_browser(&url, port, &opts, state);
    remove_instance(&opts.data_dir, port);
    code
}

async fn bind_listener(start_port: u16) -> Result<tokio::net::TcpListener, String> {
    let mut last_err = String::new();
    for offset in 0..crate::PORT_TRIES {
        let Some(port) = start_port.checked_add(offset) else { break };
        match tokio::net::TcpListener::bind(("127.0.0.1", port)).await {
            Ok(l) => return Ok(l),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(format!(
        "Не вдалося відкрити локальний порт (перевірено {start_port}..{}): {last_err}",
        start_port.saturating_add(crate::PORT_TRIES - 1)
    ))
}

/// Opens the native window; on failure falls back to the default browser and
/// keeps the in-process server alive while the page sends its heartbeat.
fn show_window_or_browser(url: &str, port: u16, opts: &GuiOpts, state: Arc<AppState>) -> i32 {
    match open_window(url, &opts.data_dir, port, true, state.clone()) {
        Ok(()) => 0,
        Err(e) => {
            logging::warn(format!("Не вдалося відкрити вікно WebView2 ({e}); відкриваю інтерфейс у браузері."));
            eprintln!("Не вдалося відкрити вікно WebView2 ({e}); відкриваю інтерфейс у браузері.");
            open_browser(url);
            let st = state;
            // Same auto-exit rule as `serve`: stop once the page stops pinging.
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(5));
                let last = st.last_ping.load(Ordering::Relaxed);
                if last > 0 && now_ms().saturating_sub(last) > DEFAULT_HEARTBEAT_TIMEOUT_MS {
                    std::process::exit(0);
                }
            });
            loop {
                std::thread::sleep(Duration::from_secs(3600));
            }
        }
    }
}

/// Generates the 64×64 RGBA window icon (same design as `resources/avgd.ico`).
fn app_icon() -> Option<tao::window::Icon> {
    fn seg_dist(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
        let (vx, vy) = (bx - ax, by - ay);
        let (wx, wy) = (px - ax, py - ay);
        let l2 = vx * vx + vy * vy;
        let t = if l2 > 0.0 { ((wx * vx + wy * vy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        ((px - (ax + t * vx)).powi(2) + (py - (ay + t * vy)).powi(2)).sqrt()
    }
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let mut acc = [0u32; 4];
            for sy in 0..2 {
                for sx in 0..2 {
                    let fx = (x as f32 + (sx as f32 + 0.5) / 2.0) / size as f32;
                    let fy = (y as f32 + (sy as f32 + 0.5) / 2.0) / size as f32;
                    let r = 0.22f32;
                    let dx = ((fx - 0.5).abs() - (0.5 - r)).max(0.0);
                    let dy = ((fy - 0.5).abs() - (0.5 - r)).max(0.0);
                    let c: [u8; 4] = if (dx * dx + dy * dy).sqrt() > r {
                        [0, 0, 0, 0]
                    } else {
                        let th = 0.085f32;
                        let inside = seg_dist(fx, fy, 0.27, 0.80, 0.50, 0.19) <= th
                            || seg_dist(fx, fy, 0.50, 0.19, 0.73, 0.80) <= th
                            || seg_dist(fx, fy, 0.37, 0.62, 0.63, 0.62) <= th * 0.75;
                        if inside {
                            [255, 255, 255, 255]
                        } else {
                            let t = fy.clamp(0.0, 1.0);
                            let lerp = |a: u8, b: u8| -> u8 { (a as f32 + (b as f32 - a as f32) * t).round() as u8 };
                            [lerp(0x3b, 0x1f), lerp(0x74, 0x42), lerp(0xa8, 0x63), 255]
                        }
                    };
                    for i in 0..4 {
                        acc[i] += c[i] as u32;
                    }
                }
            }
            let o = (y * size + x) * 4;
            for i in 0..4 {
                rgba[o + i] = (acc[i] / 4) as u8;
            }
        }
    }
    tao::window::Icon::from_rgba(rgba, size as u32, size as u32).ok()
}

fn open_window(url: &str, data_dir: &Path, port: u16, owns_server: bool, state: Arc<AppState>) -> Result<(), String> {
    let event_loop = EventLoop::new();
    let mut wb = WindowBuilder::new()
        .with_title("Реєстр публічних осіб")
        .with_inner_size(LogicalSize::new(1280.0, 860.0))
        .with_min_inner_size(LogicalSize::new(760.0, 520.0));
    if let Some(icon) = app_icon() {
        wb = wb.with_window_icon(Some(icon));
    }
    let window = wb.build(&event_loop).map_err(|e| e.to_string())?;

    let profile_dir = data_dir.join("webview");
    std::fs::create_dir_all(&profile_dir).map_err(|e| e.to_string())?;
    let mut context = WebContext::new(Some(profile_dir));

    let local_origin = url.trim_end_matches('/').to_string();
    let nav_origin = local_origin.clone();

    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(url)
        .with_devtools(cfg!(debug_assertions))
        .with_clipboard(true)
        .with_permission_handler(|kind| match kind {
            PermissionKind::ClipboardRead => PermissionResponse::Allow,
            _ => PermissionResponse::Default,
        })
        .with_navigation_handler(move |target| {
            // Keep the window on the local UI; send external http(s) links to
            // the system browser and block every other scheme.
            if target.starts_with(&nav_origin) || target.starts_with("about:") {
                true
            } else {
                if target.starts_with("http://") || target.starts_with("https://") {
                    open_browser(&target);
                }
                false
            }
        })
        .with_new_window_req_handler(|target, _features| {
            if target.starts_with("http://") || target.starts_with("https://") {
                open_browser(&target);
            }
            NewWindowResponse::Deny
        });

    let _webview = match builder.build(&window) {
        Ok(w) => w,
        Err(e) => {
            // The event loop never runs in the fallback path, so hide the
            // empty frame here instead of leaving a blank window on screen.
            window.set_visible(false);
            return Err(e.to_string());
        }
    };

    let data_dir = data_dir.to_path_buf();
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            // The event loop never returns, so release the instance marker here.
            if owns_server {
                remove_instance(&data_dir, port);
            }
            state.db.checkpoint();
            logging::info("Вікно закрито, реєстр зафіксовано (wal_checkpoint)");
            *control_flow = ControlFlow::Exit;
        }
    });
}
