use crate::log_file;
use crate::models::{AppConfig, APP_VERSION};
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant};

pub const WINDOWS_START_GRACE_SECONDS: f64 = 55.0;
pub const WINDOWS_MISSING_GRACE_SECONDS: f64 = 6.0;
pub const WINDOWS_POLL_INTERVAL_SECONDS: f64 = 2.0;

pub fn app_dirs() -> (PathBuf, PathBuf) {
    #[cfg(windows)]
    {
        let base = env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(|| env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("AppData").join("Roaming")))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("JailSpy");
        (base.clone(), base)
    }
    #[cfg(not(windows))]
    {
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let data = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local").join("share"))
            .join("jailspy");
        let cfg = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"))
            .join("jailspy");
        (data, cfg)
    }
}

pub fn latest_log_path() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("latest.log")))
        .unwrap_or_else(|| PathBuf::from("latest.log"))
}

pub fn write_private(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create dir failed: {e}"))?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, content.as_bytes()).map_err(|e| format!("write failed: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    }
    fs::rename(&tmp, path).map_err(|e| format!("replace failed: {e}"))?;
    Ok(())
}

pub fn read_token(path: &Path) -> String {
    fs::read_to_string(path)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

pub fn load_config(path: &Path) -> Option<AppConfig> {
    let text = fs::read_to_string(path).ok()?;
    let cfg: AppConfig = serde_json::from_str(&text).ok()?;
    if cfg.setup_complete {
        Some(cfg)
    } else {
        None
    }
}

pub fn save_config(cfg: &AppConfig, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create config dir failed: {e}"))?;
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| format!("serialize failed: {e}"))?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, json.as_bytes()).map_err(|e| format!("write config failed: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("replace config failed: {e}"))?;
    Ok(())
}

// ===================================================================== Linux

#[cfg(unix)]
mod os_impl {
    use super::*;
    use std::process::{Command, Stdio};

    const LINUX_CLIENT_NAMES: &[&str] = &["sober", "robloxplayerbeta", "robloxplayer", "roblox"];

    pub fn list_roblox_processes() -> Vec<(u32, String)> {
        let own = std::process::id();
        let mut out = Vec::new();
        let Ok(entries) = fs::read_dir("/proc") else {
            return out;
        };
        for entry in entries.flatten() {
            let fname = entry.file_name();
            let Some(pid) = fname.to_str().and_then(|s| s.parse::<u32>().ok()) else {
                continue;
            };
            if pid == own {
                continue;
            }
            if let Ok(comm) = fs::read_to_string(entry.path().join("comm")) {
                let name = comm.trim();
                let low = name.to_lowercase();
                if LINUX_CLIENT_NAMES.iter().any(|n| *n == low) {
                    out.push((pid, name.to_string()));
                }
            }
        }
        out
    }

    pub fn list_active_roblox_processes() -> Option<Vec<(u32, String)>> {
        Some(list_roblox_processes())
    }

    pub fn close_roblox_clients() -> usize {
        let procs = list_roblox_processes();
        for (pid, _) in &procs {
            unsafe {
                libc::kill(*pid as libc::pid_t, libc::SIGTERM);
            }
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline && !list_roblox_processes().is_empty() {
            std::thread::sleep(Duration::from_millis(100));
        }
        for (pid, _) in list_roblox_processes() {
            unsafe {
                libc::kill(pid as libc::pid_t, libc::SIGKILL);
            }
        }
        procs.len()
    }

    fn sober_available() -> bool {
        Command::new("flatpak")
            .args(["info", "org.vinegarhq.Sober"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    pub fn launch_client(uri: &str, require_sober: bool) -> Result<ClientHandle, String> {
        let (prog, args): (&str, Vec<&str>) = if sober_available() {
            ("flatpak", vec!["run", "org.vinegarhq.Sober", uri])
        } else if require_sober {
            return Err("sober_missing".to_string());
        } else {
            ("xdg-open", vec![uri])
        };

        close_roblox_clients();
        let child = Command::new(prog)
            .args(&args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| {
                if require_sober {
                    "sober_missing".to_string()
                } else {
                    "no_opener".to_string()
                }
            })?;
        Ok(ClientHandle::Child(child))
    }

    pub fn snapshot_windows_state() -> String {
        String::new()
    }

    pub fn diagnose() -> Vec<String> {
        let procs = list_roblox_processes();
        let proc_str = if procs.is_empty() {
            "none".to_string()
        } else {
            procs
                .iter()
                .map(|(pid, n)| format!("{n} ({pid})"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        vec![
            format!("JailSpy {APP_VERSION} (native Rust)"),
            format!("platform: linux ({}), sober_available: {}", env::consts::ARCH, sober_available()),
            format!("running processes: {proc_str}"),
        ]
    }
}

// =================================================================== Windows

#[cfg(windows)]
mod os_impl {
    use super::*;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CLASSES_ROOT, HKEY_CURRENT_USER,
        KEY_READ, REG_EXPAND_SZ, REG_SZ,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
        IsWindowVisible, SW_SHOWNORMAL,
    };

    const WINDOWS_CLIENT_NAMES: &[&str] = &["robloxplayerbeta.exe"];
    const DIAG_HINTS: &[&str] = &["roblox", "bloxstrap", "fishstrap", "voidstrap"];

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    fn from_wide_nul(buf: &[u16]) -> String {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len])
    }

    fn enumerate_processes<F: Fn(&str) -> bool>(predicate: F) -> Vec<(u32, String)> {
        let own = std::process::id();
        let mut rows = Vec::new();
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE || snap.is_null() {
                return rows;
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    let pid = entry.th32ProcessID;
                    if pid != own {
                        let name = from_wide_nul(&entry.szExeFile);
                        let low = name.to_lowercase();
                        if predicate(&low) {
                            rows.push((pid, name));
                        }
                    }
                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
        rows
    }

    pub fn list_roblox_processes() -> Vec<(u32, String)> {
        enumerate_processes(|low| WINDOWS_CLIENT_NAMES.iter().any(|n| *n == low))
    }

    fn visible_titled_pids() -> HashSet<u32> {
        unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
            if IsWindowVisible(hwnd) == 0 {
                return 1;
            }
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 {
                return 1;
            }
            let mut buf = vec![0u16; (len as usize) + 1];
            GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            let title = from_wide_nul(&buf).trim().to_lowercase();
            if !title.is_empty() && title != "msctfime ui" && title != "default ime" {
                let mut pid: u32 = 0;
                GetWindowThreadProcessId(hwnd, &mut pid);
                if pid != 0 {
                    let set = &mut *(lparam as *mut HashSet<u32>);
                    set.insert(pid);
                }
            }
            1
        }

        let mut pids: HashSet<u32> = HashSet::new();
        unsafe {
            EnumWindows(Some(callback), (&mut pids as *mut HashSet<u32>) as LPARAM);
        }
        pids
    }

    pub fn list_active_roblox_processes() -> Option<Vec<(u32, String)>> {
        let procs = list_roblox_processes();
        if procs.is_empty() {
            return Some(procs);
        }
        let visible = visible_titled_pids();
        Some(
            procs
                .into_iter()
                .filter(|(pid, _)| visible.contains(pid))
                .collect(),
        )
    }

    pub fn close_roblox_clients() -> usize {
        let procs = list_roblox_processes();
        if !procs.is_empty() {
            log_file::info("platform", format!("close_roblox_clients(win): killing {:?}", procs));
        }
        for (pid, _) in &procs {
            unsafe {
                let h = OpenProcess(PROCESS_TERMINATE, 0, *pid);
                if !h.is_null() {
                    TerminateProcess(h, 1);
                    CloseHandle(h);
                }
            }
        }
        if !procs.is_empty() {
            let deadline = Instant::now() + Duration::from_secs(2);
            while Instant::now() < deadline && !list_roblox_processes().is_empty() {
                std::thread::sleep(Duration::from_millis(100));
            }
        }
        procs.len()
    }

    pub fn launch_client(uri: &str, _require_sober: bool) -> Result<ClientHandle, String> {
        close_roblox_clients();
        let lingering: HashSet<u32> = list_roblox_processes().into_iter().map(|(p, _)| p).collect();
        let uri_w = to_wide(uri);
        let rc = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                std::ptr::null(),
                uri_w.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            ) as isize
        };
        if rc <= 32 {
            log_file::error("platform", format!("ShellExecuteW failed rc={rc}"));
            return Err("no_roblox_handler".to_string());
        }
        log_file::info(
            "platform",
            format!("launch_client(win): launched uri lingering={:?}", lingering),
        );
        Ok(ClientHandle::WindowsWatcher(WindowsClientWatcher::new(
            lingering,
            true,
        )))
    }

    fn read_registry_handler(scheme: &str) -> Option<String> {
        let subkeys: [(HKEY, String); 2] = [
            (
                HKEY_CURRENT_USER,
                format!(r"Software\Classes\{scheme}\shell\open\command"),
            ),
            (HKEY_CLASSES_ROOT, format!(r"{scheme}\shell\open\command")),
        ];
        for (hive, subkey) in subkeys {
            let sub_w = to_wide(&subkey);
            let mut key: HKEY = std::ptr::null_mut();
            let status = unsafe { RegOpenKeyExW(hive, sub_w.as_ptr(), 0, KEY_READ, &mut key) };
            if status != 0 {
                continue;
            }
            let mut kind: u32 = 0;
            let mut size: u32 = 0;
            let q1 = unsafe {
                RegQueryValueExW(key, std::ptr::null(), std::ptr::null_mut(), &mut kind, std::ptr::null_mut(), &mut size)
            };
            if q1 == 0 && (kind == REG_SZ || kind == REG_EXPAND_SZ) && size > 0 {
                let mut buf = vec![0u16; (size as usize / 2) + 1];
                let mut sz = size;
                let q2 = unsafe {
                    RegQueryValueExW(
                        key,
                        std::ptr::null(),
                        std::ptr::null_mut(),
                        &mut kind,
                        buf.as_mut_ptr() as *mut u8,
                        &mut sz,
                    )
                };
                unsafe { RegCloseKey(key) };
                if q2 == 0 {
                    return Some(from_wide_nul(&buf));
                }
            } else {
                unsafe { RegCloseKey(key) };
            }
        }
        None
    }

    pub fn snapshot_windows_state() -> String {
        let all = enumerate_processes(|low| DIAG_HINTS.iter().any(|h| low.contains(h)));
        let visible = visible_titled_pids();
        if all.is_empty() {
            return "procs=[none]".to_string();
        }
        let items: Vec<String> = all
            .into_iter()
            .map(|(pid, name)| format!("{name}({pid},vis={})", visible.contains(&pid) as u8))
            .collect();
        format!("procs=[{}]", items.join(", "))
    }

    pub fn diagnose() -> Vec<String> {
        let mut lines = vec![
            format!("JailSpy {APP_VERSION} (native Rust)"),
            format!("platform: windows ({})", env::consts::ARCH),
        ];
        for scheme in ["roblox", "roblox-player"] {
            let cmd = read_registry_handler(scheme);
            lines.push(format!("{scheme}://  ->  {}", cmd.as_deref().unwrap_or("not registered")));
        }
        lines.push(snapshot_windows_state());
        lines
    }
}

pub use os_impl::{
    close_roblox_clients, diagnose, launch_client, list_active_roblox_processes,
    snapshot_windows_state,
};

pub fn roblox_client_running() -> bool {
    list_active_roblox_processes()
        .map(|v| !v.is_empty())
        .unwrap_or(false)
}

pub struct WindowsClientWatcher {
    ignore_pids: HashSet<u32>,
    cleanup_on_exit: bool,
    started: Instant,
    last_check: Option<Instant>,
    seen: bool,
    missing_since: Option<Instant>,
    returncode: Option<i32>,
}

impl WindowsClientWatcher {
    #[allow(dead_code)]
    pub fn new(ignore_pids: HashSet<u32>, cleanup_on_exit: bool) -> Self {
        Self {
            ignore_pids,
            cleanup_on_exit,
            started: Instant::now(),
            last_check: None,
            seen: false,
            missing_since: None,
            returncode: None,
        }
    }

    pub fn poll(&mut self) -> Option<i32> {
        if let Some(rc) = self.returncode {
            return Some(rc);
        }
        let now = Instant::now();
        if let Some(prev) = self.last_check {
            if now.duration_since(prev).as_secs_f64() < WINDOWS_POLL_INTERVAL_SECONDS {
                return None;
            }
        }
        self.last_check = Some(now);

        let procs = list_active_roblox_processes()?;
        let has_active = procs.iter().any(|(pid, _)| !self.ignore_pids.contains(pid));
        if has_active {
            if !self.seen {
                log_file::info("watcher", "Roblox active window detected");
            }
            self.seen = true;
            self.missing_since = None;
            return None;
        }
        if self.seen {
            let since = *self.missing_since.get_or_insert(now);
            if now.duration_since(since).as_secs_f64() < WINDOWS_MISSING_GRACE_SECONDS {
                return None;
            }
            log_file::info("watcher", "Roblox window closed (grace elapsed); cleaning up");
            if self.cleanup_on_exit {
                close_roblox_clients();
            }
            self.returncode = Some(0);
        } else if now.duration_since(self.started).as_secs_f64() > WINDOWS_START_GRACE_SECONDS {
            log_file::warn("watcher", "Roblox never appeared within start grace");
            self.returncode = Some(1);
        }
        self.returncode
    }

    pub fn terminate(&mut self) {
        close_roblox_clients();
        if self.returncode.is_none() {
            self.returncode = Some(0);
        }
    }
}

pub enum ClientHandle {
    #[allow(dead_code)]
    Child(Child),
    #[allow(dead_code)]
    WindowsWatcher(WindowsClientWatcher),
}

impl ClientHandle {
    pub fn poll(&mut self) -> Option<i32> {
        match self {
            ClientHandle::Child(c) => match c.try_wait() {
                Ok(Some(status)) => Some(status.code().unwrap_or(0)),
                Ok(None) => None,
                Err(_) => Some(1),
            },
            ClientHandle::WindowsWatcher(w) => w.poll(),
        }
    }

    pub fn terminate(&mut self) {
        match self {
            ClientHandle::Child(c) => {
                let _ = c.kill();
                let _ = c.wait();
            }
            ClientHandle::WindowsWatcher(w) => w.terminate(),
        }
    }
}
