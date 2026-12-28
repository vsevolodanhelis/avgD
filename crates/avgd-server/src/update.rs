//! Built-in update check, downloader and detached update helper.
//!
//! The release pipeline publishes `latest.json` and the installers/portable
//! archive to the public `avgD-releases` GitHub repository. The app checks
//! `releases/latest/download/latest.json`, shows a banner when a newer version
//! is available, downloads the matching asset, verifies its SHA-256 and then
//! hands over to a detached helper process (`avgd apply-update ...`) which
//! waits for this process to exit, installs the update and restarts the app.

use crate::logging;
use crate::state::AppState;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const DEFAULT_UPDATE_URL: &str =
    "https://github.com/vsevolodanhelis/avgD-releases/releases/latest/download/latest.json";
pub const INSTALL_DIR_NAME: &str = "AvgD";

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateAsset {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct UpdateAssets {
    #[serde(default)]
    pub setup: Option<UpdateAsset>,
    #[serde(default)]
    pub msi: Option<UpdateAsset>,
    #[serde(default)]
    pub portable: Option<UpdateAsset>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct LatestManifest {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub published_at: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub html_url: String,
    #[serde(default)]
    pub assets: UpdateAssets,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct UpdateStatus {
    /// idle | checking | available | uptodate | downloading | downloaded | applying | error
    pub state: String,
    pub current: String,
    pub latest: String,
    pub notes: String,
    pub published_at: String,
    pub html_url: String,
    /// inno | msi | portable
    pub install_mode: String,
    /// setup | msi | portable
    pub asset_kind: String,
    pub asset_name: String,
    pub asset_size: u64,
    pub asset_url: String,
    pub asset_sha256: String,
    pub downloaded: u64,
    pub progress: f64,
    pub error: String,
    pub checked_at: i64,
    pub staged_path: String,
}

pub struct UpdateManager {
    status: Mutex<UpdateStatus>,
    manifest: Mutex<Option<LatestManifest>>,
    busy: AtomicBool,
}

impl Default for UpdateManager {
    fn default() -> Self {
        Self::new()
    }
}

impl UpdateManager {
    pub fn new() -> Self {
        let install_mode = detect_install_mode();
        let asset_kind = asset_kind_for(&install_mode).to_string();
        UpdateManager {
            status: Mutex::new(UpdateStatus {
                state: "idle".into(),
                current: env!("CARGO_PKG_VERSION").into(),
                install_mode,
                asset_kind,
                ..Default::default()
            }),
            manifest: Mutex::new(None),
            busy: AtomicBool::new(false),
        }
    }

    pub fn status(&self) -> UpdateStatus {
        self.status.lock().unwrap().clone()
    }

    pub fn manifest_url() -> String {
        std::env::var("AVGD_UPDATE_URL")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DEFAULT_UPDATE_URL.to_string())
    }

    /// Fetches `latest.json` and updates the status. Network errors are
    /// returned in `status.error` (never fatal).
    pub async fn check(&self) -> UpdateStatus {
        if self.busy.swap(true, Ordering::SeqCst) {
            return self.status();
        }
        let result = self.check_inner().await;
        self.busy.store(false, Ordering::SeqCst);
        result
    }

    async fn check_inner(&self) -> UpdateStatus {
        let mode = detect_install_mode();
        let kind = asset_kind_for(&mode).to_string();
        {
            let mut st = self.status.lock().unwrap();
            st.state = "checking".into();
            st.error.clear();
            st.install_mode = mode;
            st.asset_kind = kind.clone();
            st.current = env!("CARGO_PKG_VERSION").into();
        }
        let url = Self::manifest_url();
        let fetched = async {
            let client = reqwest::Client::builder()
                .timeout(Duration::from_secs(15))
                .user_agent(format!("AvgD/{}", env!("CARGO_PKG_VERSION")))
                .build()
                .map_err(|e| e.to_string())?;
            let resp = client.get(&url).send().await.map_err(|e| e.to_string())?;
            if !resp.status().is_success() {
                return Err(format!("HTTP {}", resp.status().as_u16()));
            }
            let text = resp.text().await.map_err(|e| e.to_string())?;
            parse_manifest(&text)
        }
        .await;
        match fetched {
            Ok(m) => {
                let available = version_gt(&m.version, env!("CARGO_PKG_VERSION"));
                let asset = pick_asset(&m, &kind).cloned();
                let mut st = self.status.lock().unwrap();
                st.current = env!("CARGO_PKG_VERSION").into();
                st.latest = m.version.clone();
                st.notes = m.notes.clone();
                st.published_at = m.published_at.clone();
                st.html_url = m.html_url.clone();
                st.checked_at = avgd_core::util::now_ms() as i64;
                st.state = if available { "available".into() } else { "uptodate".into() };
                st.error.clear();
                st.downloaded = 0;
                st.progress = 0.0;
                st.staged_path.clear();
                if let Some(a) = asset {
                    st.asset_name = a.name;
                    st.asset_size = a.size;
                    st.asset_url = a.url;
                    st.asset_sha256 = a.sha256;
                } else {
                    st.asset_name.clear();
                    st.asset_size = 0;
                    st.asset_url.clear();
                    st.asset_sha256.clear();
                }
                *self.manifest.lock().unwrap() = Some(m);
                logging::info(format!("Перевірка оновлень: встановлено {}, доступно {}, стан {}", st.current, st.latest, st.state));
                st.clone()
            }
            Err(e) => {
                let mut st = self.status.lock().unwrap();
                st.error = e.clone();
                if st.state == "checking" {
                    st.state = if st.latest.is_empty() { "idle".into() } else { st.state.clone() };
                }
                logging::warn(format!("Не вдалося перевірити оновлення: {e}"));
                st.clone()
            }
        }
    }

    /// Downloads the selected asset into `<data>/updates/<version>/` and
    /// verifies its SHA-256. Returns an error string on any failure.
    pub async fn download(&self, data_dir: &Path) -> Result<UpdateStatus, String> {
        if self.busy.swap(true, Ordering::SeqCst) {
            return Err("Завантаження вже виконується".into());
        }
        let res = self.download_inner(data_dir).await;
        self.busy.store(false, Ordering::SeqCst);
        res
    }

    async fn download_inner(&self, data_dir: &Path) -> Result<UpdateStatus, String> {
        let (url, sha, size, name, version) = {
            let st = self.status.lock().unwrap();
            (st.asset_url.clone(), st.asset_sha256.clone(), st.asset_size, st.asset_name.clone(), st.latest.clone())
        };
        if url.is_empty() || name.is_empty() {
            return Err("Немає даних про доступне оновлення".into());
        }
        validate_update_url(&url, std::env::var("AVGD_UPDATE_URL").ok().is_some())?;
        if name.contains("..") || name.contains('/') || name.contains('\\') {
            return Err("Некоректне ім'я файлу оновлення".into());
        }
        let dir = data_dir.join("updates").join(sanitize_version(&version));
        std::fs::create_dir_all(&dir).map_err(|e| format!("Не вдалося створити теку оновлень: {e}"))?;
        let final_path = dir.join(&name);
        let part_path = dir.join(format!("{name}.part"));
        {
            let mut st = self.status.lock().unwrap();
            st.state = "downloading".into();
            st.downloaded = 0;
            st.progress = 0.0;
            st.error.clear();
        }
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(900))
            .user_agent(format!("AvgD/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| e.to_string())?;
        let fail = |msg: String| -> String {
            let mut st = self.status.lock().unwrap();
            st.state = "available".into();
            st.error = msg.clone();
            let _ = std::fs::remove_file(&part_path);
            logging::warn(format!("Помилка завантаження оновлення: {msg}"));
            msg
        };
        let resp = match client.get(&url).send().await {
            Ok(r) => r,
            Err(e) => return Err(fail(format!("Не вдалося завантажити оновлення: {e}"))),
        };
        if !resp.status().is_success() {
            return Err(fail(format!("Сервер оновлень повернув HTTP {}", resp.status().as_u16())));
        }
        let mut file = match File::create(&part_path) {
            Ok(f) => f,
            Err(e) => return Err(fail(format!("Не вдалося створити файл оновлення: {e}"))),
        };
        let mut hasher = Sha256::new();
        let mut downloaded: u64 = 0;
        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = match chunk {
                Ok(c) => c,
                Err(e) => return Err(fail(format!("Помилка завантаження: {e}"))),
            };
            if let Err(e) = file.write_all(&chunk) {
                return Err(fail(format!("Не вдалося записати файл оновлення: {e}")));
            }
            hasher.update(&chunk);
            downloaded += chunk.len() as u64;
            let mut st = self.status.lock().unwrap();
            st.downloaded = downloaded;
            st.progress = if size > 0 { (downloaded as f64 / size as f64).min(1.0) } else { 0.0 };
        }
        drop(file);
        let got = hex(&hasher.finalize());
        let expected = sha.trim().to_lowercase();
        if expected.is_empty() || got != expected {
            let msg = if expected.is_empty() {
                "У маніфесті оновлення немає SHA-256 — завантаження відхилено".to_string()
            } else {
                format!("Контрольна сума оновлення не збігається (очікувалось {expected}, отримано {got})")
            };
            return Err(fail(msg));
        }
        if let Err(e) = std::fs::rename(&part_path, &final_path) {
            return Err(fail(format!("Не вдалося зберегти файл оновлення: {e}")));
        }
        let mut st = self.status.lock().unwrap();
        st.state = "downloaded".into();
        st.downloaded = downloaded;
        st.progress = 1.0;
        st.staged_path = final_path.display().to_string();
        st.error.clear();
        logging::info(format!("Оновлення {version} завантажено: {} ({downloaded} байт, SHA-256 підтверджено)", final_path.display()));
        Ok(st.clone())
    }
}

/// Spawns the detached update helper and exits this process after the HTTP
/// response has been flushed. The helper waits for our PID, installs the
/// update and restarts the app.
pub fn spawn_apply(st: &Arc<AppState>) -> Result<(), String> {
    let status = st.update.status();
    if status.state != "downloaded" || status.staged_path.is_empty() {
        return Err("Спочатку завантажте оновлення".into());
    }
    let staged = PathBuf::from(&status.staged_path);
    if !staged.exists() {
        return Err("Завантажений файл оновлення не знайдено".into());
    }
    let updates_dir = st.data_dir.join("updates");
    std::fs::create_dir_all(&updates_dir).map_err(|e| format!("Не вдалося створити теку оновлень: {e}"))?;
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let helper = updates_dir.join(format!("avgd-updater-{}.exe", std::process::id()));
    let _ = std::fs::remove_file(&helper);
    std::fs::copy(&current, &helper).map_err(|e| format!("Не вдалося підготувати помічник оновлення: {e}"))?;
    // The helper is a copy of avgd.exe in another folder, so it needs the
    // WebView2 loader DLL beside it to start (it is linked at load time).
    if let Some(dir) = current.parent() {
        let dll = dir.join("WebView2Loader.dll");
        if dll.exists() {
            let _ = std::fs::copy(&dll, updates_dir.join("WebView2Loader.dll"));
        }
    }
    let install_dir = current.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
    let restart_exe = if status.asset_kind == "portable" {
        current.clone()
    } else {
        installer_dir().join("avgd.exe")
    };
    let mut cmd = std::process::Command::new(&helper);
    cmd.arg("apply-update")
        .arg("--wait-pid")
        .arg(std::process::id().to_string())
        .arg("--file")
        .arg(&staged)
        .arg("--asset-kind")
        .arg(&status.asset_kind)
        .arg("--install-dir")
        .arg(&install_dir)
        .arg("--data-dir")
        .arg(&st.data_dir)
        .arg("--restart-exe")
        .arg(&restart_exe)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP
        cmd.creation_flags(0x0000_0008 | 0x0000_0200);
    }
    cmd.spawn().map_err(|e| format!("Не вдалося запустити помічник оновлення: {e}"))?;
    {
        let mut s = st.update.status.lock().unwrap();
        s.state = "applying".into();
    }
    logging::info(format!(
        "Запуск оновлення {} (тип {}), перезапуск після виходу",
        status.latest, status.asset_kind
    ));
    let st2 = st.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(900));
        st2.db.checkpoint();
        logging::info("Вихід для встановлення оновлення");
        std::process::exit(0);
    });
    Ok(())
}

/// `%LOCALAPPDATA%\Programs\AvgD` — where both installers place the app.
pub fn installer_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    base.join("Programs").join(INSTALL_DIR_NAME)
}

/// Detects how this copy of AvgD was installed: `inno`, `msi` or `portable`.
pub fn detect_install_mode() -> String {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("avgd.portable").exists() {
                return "portable".into();
            }
            if let Ok(text) = std::fs::read_to_string(dir.join("install.json")) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                    if let Some(m) = v.get("mode").and_then(|m| m.as_str()) {
                        if m == "inno" || m == "msi" {
                            return m.to_string();
                        }
                    }
                }
            }
        }
    }
    "portable".into()
}

pub fn asset_kind_for(mode: &str) -> &'static str {
    match mode {
        "inno" => "setup",
        "msi" => "msi",
        _ => "portable",
    }
}

pub fn sanitize_version(v: &str) -> String {
    let s: String = v.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' }).collect();
    if s.is_empty() { "update".into() } else { s }
}

pub fn parse_manifest(text: &str) -> Result<LatestManifest, String> {
    let m: LatestManifest = serde_json::from_str(text).map_err(|e| format!("Некоректний маніфест оновлення: {e}"))?;
    if m.version.trim().is_empty() {
        return Err("У маніфесті оновлення не вказано версію".into());
    }
    Ok(m)
}

pub fn pick_asset<'a>(m: &'a LatestManifest, kind: &str) -> Option<&'a UpdateAsset> {
    let a = match kind {
        "setup" => m.assets.setup.as_ref(),
        "msi" => m.assets.msi.as_ref(),
        _ => m.assets.portable.as_ref(),
    }?;
    if a.url.trim().is_empty() || a.name.trim().is_empty() {
        return None;
    }
    Some(a)
}

/// Compares dotted numeric versions (`1.10.0` > `1.9.3`); a leading `v` and
/// pre-release suffixes are ignored for ordering purposes.
pub fn version_gt(a: &str, b: &str) -> bool {
    fn parts(v: &str) -> Vec<u64> {
        let v = v.trim().trim_start_matches(['v', 'V']);
        let core = v.split(['-', '+']).next().unwrap_or(v);
        core.split('.').map(|p| p.trim().parse::<u64>().unwrap_or(0)).collect()
    }
    let (pa, pb) = (parts(a), parts(b));
    let n = pa.len().max(pb.len());
    for i in 0..n {
        let x = pa.get(i).copied().unwrap_or(0);
        let y = pb.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

fn validate_update_url(url: &str, allow_local: bool) -> Result<(), String> {
    let u = url.trim();
    if u.starts_with("https://") {
        return Ok(());
    }
    if allow_local && (u.starts_with("http://127.0.0.1:") || u.starts_with("http://localhost:")) {
        return Ok(());
    }
    Err(format!("Заборонене посилання на оновлення: {u}"))
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Lowercase hex SHA-256 of a byte slice (also used for verification in tests).
#[allow(dead_code)]
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex(&h.finalize())
}

// ---------------------------------------------------------------------------
// Detached helper: `avgd apply-update --wait-pid N --file ... --asset-kind ...`

fn flag(args: &[String], name: &str) -> Option<String> {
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

fn wait_for_pid_exit(pid: u32, timeout: Duration) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject};
        const SYNCHRONIZE: u32 = 0x0010_0000;
        let start = std::time::Instant::now();
        loop {
            let exited = unsafe {
                let h = OpenProcess(SYNCHRONIZE, 0, pid);
                if h.is_null() {
                    true
                } else {
                    let r = WaitForSingleObject(h, 500);
                    CloseHandle(h);
                    r == 0
                }
            };
            if exited || start.elapsed() > timeout {
                break;
            }
        }
    }
    #[cfg(not(windows))]
    {
        let start = std::time::Instant::now();
        while start.elapsed() < timeout && Path::new(&format!("/proc/{pid}")).exists() {
            std::thread::sleep(Duration::from_millis(200));
        }
    }
}

fn apply_portable_zip(zip_path: &Path, install_dir: &Path, data_dir: &Path, log: &mut dyn FnMut(&str)) -> Result<(), String> {
    let file = File::open(zip_path).map_err(|e| format!("Не вдалося відкрити архів оновлення: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("Не вдалося прочитати архів оновлення: {e}"))?;
    let extract_dir = data_dir.join("updates").join(format!("extract-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&extract_dir);
    std::fs::create_dir_all(&extract_dir).map_err(|e| e.to_string())?;
    let wanted = ["avgd.exe", "WebView2Loader.dll", "seed/registry.db"];
    let mut found_exe = false;
    for name in wanted {
        let Ok(mut entry) = archive.by_name(name) else { continue };
        let dst = extract_dir.join(name);
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut out = File::create(&dst).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        if name == "avgd.exe" {
            found_exe = true;
        }
    }
    if !found_exe {
        let _ = std::fs::remove_dir_all(&extract_dir);
        return Err("В архіві оновлення немає avgd.exe".into());
    }
    let cur_exe = install_dir.join("avgd.exe");
    let old_exe = install_dir.join("avgd.exe.old");
    let _ = std::fs::remove_file(&old_exe);
    if cur_exe.exists() {
        let _ = std::fs::copy(&cur_exe, &old_exe);
    }
    for name in wanted {
        let src = extract_dir.join(name);
        if !src.exists() {
            continue;
        }
        let dst = install_dir.join(name);
        if let Some(parent) = dst.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut last_err = String::new();
        let mut ok = false;
        for _ in 0..24 {
            match std::fs::copy(&src, &dst) {
                Ok(_) => {
                    ok = true;
                    break;
                }
                Err(e) => {
                    last_err = e.to_string();
                    std::thread::sleep(Duration::from_millis(250));
                }
            }
        }
        if !ok {
            return Err(format!("Не вдалося замінити {name}: {last_err}"));
        }
        log(&format!("Замінено {name}"));
    }
    let _ = std::fs::remove_dir_all(&extract_dir);
    Ok(())
}

fn run_installer(file: &Path, args: &[&str], log: &mut dyn FnMut(&str)) -> Result<(), String> {
    let status = std::process::Command::new(file).args(args).status().map_err(|e| format!("Не вдалося запустити інсталятор: {e}"))?;
    log(&format!("Інсталятор завершився з кодом {}", status.code().unwrap_or(-1)));
    if status.success() || status.code() == Some(3010) {
        Ok(())
    } else {
        Err(format!("Інсталятор завершився з кодом {}", status.code().unwrap_or(-1)))
    }
}

/// Entry point for the detached helper (`avgd apply-update ...`).
pub fn apply_update_cmd(args: &[String]) -> i32 {
    let wait_pid = flag(args, "--wait-pid").and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let file = PathBuf::from(flag(args, "--file").unwrap_or_default());
    let asset_kind = flag(args, "--asset-kind").unwrap_or_else(|| "portable".into());
    let install_dir = PathBuf::from(flag(args, "--install-dir").unwrap_or_default());
    let data_dir = PathBuf::from(flag(args, "--data-dir").unwrap_or_default());
    let restart_exe = PathBuf::from(flag(args, "--restart-exe").unwrap_or_default());
    let log_path = data_dir.join("logs").join("update.log");
    let mut log = |msg: &str| {
        let line = format!("{} {msg}\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
        if let Some(p) = log_path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log_path) {
            let _ = f.write_all(line.as_bytes());
        }
    };
    log(&format!(
        "Старт оновлення: файл {}, тип {}, тека {}",
        file.display(),
        asset_kind,
        install_dir.display()
    ));
    if wait_pid != 0 {
        wait_for_pid_exit(wait_pid, Duration::from_secs(120));
        log("Застосунок завершив роботу");
    }
    std::thread::sleep(Duration::from_millis(500));
    let result = match asset_kind.as_str() {
        "portable" => apply_portable_zip(&file, &install_dir, &data_dir, &mut log),
        "setup" => run_installer(
            &file,
            &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS", "/FORCECLOSEAPPLICATIONS"],
            &mut log,
        ),
        "msi" => {
            let status = std::process::Command::new("msiexec.exe")
                .arg("/i")
                .arg(&file)
                .args(["/qn", "/norestart"])
                .status();
            match status {
                Ok(s) if s.success() || s.code() == Some(3010) => {
                    log(&format!("msiexec завершився з кодом {}", s.code().unwrap_or(-1)));
                    Ok(())
                }
                Ok(s) => Err(format!("msiexec завершився з кодом {}", s.code().unwrap_or(-1))),
                Err(e) => Err(format!("Не вдалося запустити msiexec: {e}")),
            }
        }
        other => Err(format!("Невідомий тип оновлення: {other}")),
    };
    match result {
        Ok(()) => {
            log("Оновлення встановлено успішно");
            if restart_exe.exists() {
                match std::process::Command::new(&restart_exe).spawn() {
                    Ok(_) => log(&format!("Перезапуск {}", restart_exe.display())),
                    Err(e) => log(&format!("Не вдалося перезапустити застосунок: {e}")),
                }
            } else {
                log(&format!("Виконуваний файл для перезапуску не знайдено: {}", restart_exe.display()));
            }
            0
        }
        Err(e) => {
            log(&format!("ПОМИЛКА: {e}"));
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comparison() {
        assert!(version_gt("1.0.1", "1.0.0"));
        assert!(version_gt("1.10.0", "1.9.9"));
        assert!(version_gt("v2.0.0", "1.99.99"));
        assert!(!version_gt("1.0.0", "1.0.0"));
        assert!(!version_gt("1.0.0", "1.0.1"));
        assert!(!version_gt("1.0.0", "1.0.0-beta"));
        assert!(version_gt("1.0.1-beta", "1.0.0"));
    }

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    #[test]
    fn manifest_parsing_and_asset_pick() {
        let text = r#"{
            "schema": 1,
            "version": "1.2.0",
            "tag": "v1.2.0",
            "published_at": "2026-12-28T18:00:00Z",
            "notes": "Нове у 1.2.0",
            "html_url": "https://github.com/vsevolodanhelis/avgD-releases/releases/tag/v1.2.0",
            "assets": {
                "setup": {"name": "AvgD-1.2.0-setup.exe", "url": "https://github.com/x/AvgD-1.2.0-setup.exe", "sha256": "AA", "size": 10},
                "msi": {"name": "AvgD-1.2.0.msi", "url": "https://github.com/x/AvgD-1.2.0.msi", "sha256": "bb", "size": 11},
                "portable": {"name": "AvgD-1.2.0-portable.zip", "url": "https://github.com/x/AvgD-1.2.0-portable.zip", "sha256": "cc", "size": 12}
            }
        }"#;
        let m = parse_manifest(text).unwrap();
        assert_eq!(m.version, "1.2.0");
        assert_eq!(pick_asset(&m, "setup").unwrap().name, "AvgD-1.2.0-setup.exe");
        assert_eq!(pick_asset(&m, "msi").unwrap().size, 11);
        assert_eq!(pick_asset(&m, "portable").unwrap().sha256, "cc");
        assert!(pick_asset(&m, "other").is_some());
        assert!(parse_manifest("{}").is_err(), "version is required");
        assert!(parse_manifest("not json").is_err());
    }

    #[test]
    fn update_url_validation() {
        assert!(validate_update_url("https://github.com/a/b/releases/latest/download/latest.json", false).is_ok());
        assert!(validate_update_url("http://127.0.0.1:8000/latest.json", false).is_err());
        assert!(validate_update_url("http://127.0.0.1:8000/latest.json", true).is_ok());
        assert!(validate_update_url("file:///C:/latest.json", true).is_err());
        assert!(validate_update_url("https://example.com/x", false).is_ok());
    }

    #[test]
    fn install_mode_and_sanitize() {
        assert_eq!(asset_kind_for("inno"), "setup");
        assert_eq!(asset_kind_for("msi"), "msi");
        assert_eq!(asset_kind_for("portable"), "portable");
        assert_eq!(sanitize_version("1.2.3"), "1.2.3");
        assert_eq!(sanitize_version("../../evil"), ".._.._evil");
        assert_eq!(sanitize_version(""), "update");
    }
}
