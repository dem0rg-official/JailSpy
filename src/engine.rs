use crate::api;
use crate::i18n::{self, Lang};
use crate::log_file;
use crate::models::{
    latest_for_marker, normalize_muffin_feed, AppConfig, JoinFilters, Robbery, SessionTelemetry,
    Toast, ToastKind, AUTO_RETRY_SECONDS, CLIENT_CHECK_SECONDS, EARLY_EXIT_SECONDS,
    MUFFIN_POLL_SECONDS,
};
use crate::platform::{self, ClientHandle};
use crate::theme::ThemeId;
use chrono::Utc;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct AutoSnapshot {
    pub enabled: bool,
    pub marker: String,
    pub running: bool,
    pub current_job: String,
    pub phase: String,
    pub last_error: String,
    pub launches: u32,
    pub elapsed_secs: u64,
    pub remaining_secs: f64,
    pub total_wait_secs: f64,
}

#[derive(Debug, Clone)]
pub struct UiSnapshot {
    pub setup_required: bool,
    pub lang: Lang,
    pub theme: ThemeId,
    pub m3_expressive: bool,
    pub frosted_glass: bool,
    pub connected: bool,
    pub refreshing: bool,
    pub last_error: Option<String>,
    pub client_running: bool,
    pub telemetry: SessionTelemetry,
    pub pity_enabled: bool,
    pub pity_delay: f64,
    pub filters: JoinFilters,
    pub auto: AutoSnapshot,
    pub rows: Vec<Robbery>,
    pub toast: Option<Toast>,
}

struct SharedState {
    config_path: PathBuf,
    token_path: PathBuf,
    setup_complete: bool,
    config: AppConfig,
    token: String,

    feed: Vec<Robbery>,
    frame_seq: u64,
    connected: bool,
    refreshing: bool,
    last_error: Option<String>,
    last_updated_unix: Option<i64>,

    client_running: bool,
    telemetry: SessionTelemetry,
    filters: JoinFilters,

    auto_enabled: bool,
    auto_marker: String,
    auto_process: Option<ClientHandle>,
    auto_current_job: String,
    auto_last_job: String,
    auto_phase: String,
    auto_last_error: String,
    auto_retry_at: Option<Instant>,
    auto_started_at: Option<Instant>,
    auto_launches: u32,

    toast: Option<Toast>,
    toast_seq: u64,

    repaint_ctx: Option<egui::Context>,
}

impl SharedState {
    fn lang(&self) -> Lang {
        Lang::from_code(&self.config.language)
    }

    fn emit_toast(&mut self, kind: ToastKind, msg: String) {
        self.toast_seq += 1;
        self.toast = Some(Toast {
            id: self.toast_seq,
            kind,
            message: msg,
        });
    }

    fn request_repaint(&self) {
        if let Some(ctx) = &self.repaint_ctx {
            ctx.request_repaint();
        }
    }

    fn stop_auto_locked(&mut self) {
        if let Some(mut proc) = self.auto_process.take() {
            proc.terminate();
        }
        self.auto_enabled = false;
        self.auto_current_job.clear();
        self.auto_phase = "off".to_string();
        self.auto_retry_at = None;
        self.auto_started_at = None;
    }

    fn snapshot(&self) -> UiSnapshot {
        let now = Instant::now();
        let running = self.auto_process.is_some();
        let elapsed_secs = if running {
            self.auto_started_at
                .map(|s| now.saturating_duration_since(s).as_secs())
                .unwrap_or(0)
        } else {
            0
        };
        let remaining_secs = if !running {
            self.auto_retry_at
                .map(|r| r.saturating_duration_since(now).as_secs_f64())
                .unwrap_or(0.0)
        } else {
            0.0
        };
        let total_wait_secs =
            if self.auto_phase == "process_done" && self.config.pity_cooldown_enabled {
                self.config.pity_delay.max(1.0)
            } else {
                AUTO_RETRY_SECONDS
            };

        let lang = self.lang();
        UiSnapshot {
            setup_required: !self.setup_complete || self.token.is_empty(),
            lang,
            theme: ThemeId::from_code(&self.config.theme),
            m3_expressive: self.config.m3_expressive,
            frosted_glass: self.config.frosted_glass,
            connected: self.connected,
            refreshing: self.refreshing,
            last_error: self
                .last_error
                .as_deref()
                .map(|e| i18n::translate_err(lang, e)),
            client_running: self.client_running,
            telemetry: self.telemetry.clone(),
            pity_enabled: self.config.pity_cooldown_enabled,
            pity_delay: self.config.pity_delay,
            filters: self.filters.clone(),
            auto: AutoSnapshot {
                enabled: self.auto_enabled,
                marker: self.auto_marker.clone(),
                running,
                current_job: self.auto_current_job.clone(),
                phase: self.auto_phase.clone(),
                last_error: if self.auto_last_error.is_empty() {
                    String::new()
                } else {
                    i18n::translate_err(lang, &self.auto_last_error)
                },
                launches: self.auto_launches,
                elapsed_secs,
                remaining_secs,
                total_wait_secs,
            },
            rows: self.feed.clone(),
            toast: self.toast.clone(),
        }
    }
}

#[derive(Clone)]
pub struct JailSpyEngine {
    inner: Arc<Mutex<SharedState>>,
    stop_flag: Arc<AtomicBool>,
    refresh_now: Arc<AtomicBool>,
}

impl JailSpyEngine {
    pub fn new(config_path: PathBuf, token_path: PathBuf) -> Self {
        let existing = platform::load_config(&config_path);
        let setup_complete = existing.is_some();
        let config = existing.unwrap_or_default();
        let token = platform::read_token(&token_path);

        let state = SharedState {
            config_path,
            token_path,
            setup_complete,
            config,
            token,
            feed: Vec::new(),
            frame_seq: 0,
            connected: false,
            refreshing: false,
            last_error: None,
            last_updated_unix: None,
            client_running: false,
            telemetry: SessionTelemetry::default(),
            filters: JoinFilters::default(),
            auto_enabled: false,
            auto_marker: String::new(),
            auto_process: None,
            auto_current_job: String::new(),
            auto_last_job: String::new(),
            auto_phase: "off".to_string(),
            auto_last_error: String::new(),
            auto_retry_at: None,
            auto_started_at: None,
            auto_launches: 0,
            toast: None,
            toast_seq: 0,
            repaint_ctx: None,
        };

        Self {
            inner: Arc::new(Mutex::new(state)),
            stop_flag: Arc::new(AtomicBool::new(false)),
            refresh_now: Arc::new(AtomicBool::new(true)),
        }
    }

    pub fn attach_egui_ctx(&self, ctx: egui::Context) {
        if let Ok(mut s) = self.inner.lock() {
            s.repaint_ctx = Some(ctx);
        }
    }

    pub fn start(&self) {
        self.spawn_feed_loop();
        self.spawn_client_loop();
        self.spawn_auto_loop();
    }

    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Ok(mut s) = self.inner.lock() {
            s.stop_auto_locked();
        }
    }

    pub fn snapshot(&self) -> UiSnapshot {
        self.inner.lock().unwrap().snapshot()
    }

    pub fn trigger_refresh(&self) {
        self.refresh_now.store(true, Ordering::SeqCst);
    }

    pub fn complete_setup(&self, lang: Lang, token_input: &str) -> Result<(), String> {
        let cleaned = token_input.trim().trim_matches(|c| c == '"' || c == '\'');
        let mut s = self.inner.lock().unwrap();
        if !cleaned.is_empty() {
            if cleaned.chars().any(|c| c.is_whitespace()) {
                return Err(i18n::strings(lang).auth_invalid.to_string());
            }
            platform::write_private(&s.token_path, cleaned)?;
            s.token = cleaned.to_string();
        } else if s.token.is_empty() {
            return Err(i18n::strings(lang).auth_invalid.to_string());
        }
        s.config.setup_complete = true;
        s.config.language = lang.code().to_string();
        s.setup_complete = true;
        s.last_error = None;
        let cfg = s.config.clone();
        let path = s.config_path.clone();
        platform::save_config(&cfg, &path)?;
        s.request_repaint();
        drop(s);
        self.trigger_refresh();
        Ok(())
    }

    pub fn set_language(&self, lang: Lang) {
        if let Ok(mut s) = self.inner.lock() {
            s.config.language = lang.code().to_string();
            let cfg = s.config.clone();
            let path = s.config_path.clone();
            let _ = platform::save_config(&cfg, &path);
            s.request_repaint();
        }
    }

    pub fn set_theme(&self, theme: ThemeId) {
        if let Ok(mut s) = self.inner.lock() {
            s.config.theme = theme.code().to_string();
            let cfg = s.config.clone();
            let path = s.config_path.clone();
            let _ = platform::save_config(&cfg, &path);
            s.request_repaint();
        }
    }

    pub fn set_ui_experiments(&self, m3_expressive: bool, frosted_glass: bool) {
        if let Ok(mut s) = self.inner.lock() {
            s.config.m3_expressive = m3_expressive;
            s.config.frosted_glass = frosted_glass;
            let cfg = s.config.clone();
            let path = s.config_path.clone();
            let _ = platform::save_config(&cfg, &path);
            s.request_repaint();
        }
    }

    pub fn set_pity(&self, enabled: Option<bool>, delay: Option<f64>) {
        if let Ok(mut s) = self.inner.lock() {
            if let Some(en) = enabled {
                s.config.pity_cooldown_enabled = en;
            }
            if let Some(d) = delay {
                s.config.pity_delay = d.clamp(0.0, 3600.0);
            }
            let cfg = s.config.clone();
            let path = s.config_path.clone();
            let _ = platform::save_config(&cfg, &path);
            s.request_repaint();
        }
    }

    pub fn save_settings(
        &self,
        lang: Lang,
        theme: ThemeId,
        m3_expressive: bool,
        frosted_glass: bool,
        delay: f64,
        new_token: &str,
    ) -> Result<(), String> {
        let cleaned = new_token.trim().trim_matches(|c| c == '"' || c == '\'');
        let mut token_changed = false;
        {
            let mut s = self.inner.lock().unwrap();
            if !cleaned.is_empty() {
                if cleaned.chars().any(|c| c.is_whitespace()) {
                    return Err(i18n::strings(lang).auth_invalid.to_string());
                }
                platform::write_private(&s.token_path, cleaned)?;
                s.token = cleaned.to_string();
                s.last_error = None;
                token_changed = true;
            }
            s.config.language = lang.code().to_string();
            s.config.theme = theme.code().to_string();
            s.config.m3_expressive = m3_expressive;
            s.config.frosted_glass = frosted_glass;
            s.config.pity_delay = delay.clamp(0.0, 3600.0);
            s.config.setup_complete = true;
            s.setup_complete = true;
            let cfg = s.config.clone();
            let path = s.config_path.clone();
            platform::save_config(&cfg, &path)?;
            let saved_msg = i18n::strings(lang).settings_saved.to_string();
            s.emit_toast(ToastKind::Success, saved_msg);
            s.request_repaint();
        }
        if token_changed {
            self.trigger_refresh();
        }
        Ok(())
    }

    pub fn update_filters(&self, f: impl FnOnce(&mut JoinFilters)) {
        if let Ok(mut s) = self.inner.lock() {
            f(&mut s.filters);
            s.request_repaint();
        }
    }

    pub fn start_auto(&self, marker: String) {
        if marker.trim().is_empty() {
            return;
        }
        if let Ok(mut s) = self.inner.lock() {
            if s.auto_enabled && s.auto_marker == marker {
                return;
            }
            if s.auto_enabled {
                s.stop_auto_locked();
            }
            let lang = s.lang();
            s.auto_enabled = true;
            s.auto_marker = marker.clone();
            s.auto_last_job.clear();
            s.auto_phase = "refreshing".to_string();
            s.auto_last_error.clear();
            s.auto_retry_at = None;
            let msg = format!("{} {marker}", i18n::strings(lang).auto_enabled_prefix);
            s.emit_toast(ToastKind::Info, msg);
            s.request_repaint();
        }
    }

    pub fn stop_auto(&self) {
        if let Ok(mut s) = self.inner.lock() {
            let was = s.auto_enabled;
            let lang = s.lang();
            s.stop_auto_locked();
            if was {
                s.emit_toast(ToastKind::Info, i18n::strings(lang).auto_disabled.to_string());
            }
            s.request_repaint();
        }
    }

    pub fn manual_join_async(&self, row: Robbery) {
        let engine = self.clone();
        thread::spawn(move || {
            let (token, lang) = {
                let s = engine.inner.lock().unwrap();
                (s.token.clone(), s.lang())
            };
            let res = api::resolve_join_uri(&row, &token).and_then(|opt| {
                let uri = opt.ok_or_else(|| "no_server_id".to_string())?;
                platform::launch_client(&uri, false)?;
                Ok(())
            });
            let mut s = engine.inner.lock().unwrap();
            match res {
                Ok(()) => {
                    s.telemetry.launches += 1;
                    s.telemetry.last_launch_unix = Some(Utc::now().timestamp());
                    let msg = format!("{} {}", i18n::strings(lang).launch_sent_prefix, row.name);
                    s.emit_toast(ToastKind::Success, msg);
                    log_file::info(
                        "engine",
                        format!("manual: launched name={} job={}", row.name, row.job_id),
                    );
                }
                Err(err) => {
                    let msg = i18n::translate_err(lang, &err);
                    s.emit_toast(ToastKind::Error, msg);
                }
            }
            s.request_repaint();
        });
    }

    pub fn push_toast(&self, kind: ToastKind, msg: String) {
        if let Ok(mut s) = self.inner.lock() {
            s.emit_toast(kind, msg);
            s.request_repaint();
        }
    }

    fn fetch_once(&self) -> bool {
        let token = {
            let mut s = self.inner.lock().unwrap();
            if s.token.is_empty() {
                s.connected = false;
                return false;
            }
            s.refreshing = true;
            s.request_repaint();
            s.token.clone()
        };

        let result = api::muffin_request(&token, None);
        let mut s = self.inner.lock().unwrap();
        s.refreshing = false;
        let ok = match result {
            Ok(data) => {
                let rows = normalize_muffin_feed(&data);
                let count = rows.len();
                s.feed = rows;
                s.connected = true;
                s.last_error = None;
                s.frame_seq += 1;
                s.last_updated_unix = Some(Utc::now().timestamp());
                log_file::info("engine", format!("muffinhook feed updated: {count} active"));
                true
            }
            Err(err) => {
                s.connected = false;
                s.last_error = Some(err.clone());
                log_file::warn("engine", format!("muffinhook fetch failed: {err}"));
                false
            }
        };
        s.request_repaint();
        ok
    }

    fn spawn_feed_loop(&self) {
        let engine = self.clone();
        thread::spawn(move || {
            let mut next_poll = Instant::now();
            while !engine.stop_flag.load(Ordering::Relaxed) {
                let force = engine.refresh_now.swap(false, Ordering::SeqCst);
                if force || Instant::now() >= next_poll {
                    let has_token = !engine.inner.lock().unwrap().token.is_empty();
                    if has_token {
                        engine.fetch_once();
                    }
                    next_poll = Instant::now() + Duration::from_secs(MUFFIN_POLL_SECONDS);
                }
                thread::sleep(Duration::from_millis(150));
            }
        });
    }

    fn spawn_client_loop(&self) {
        let engine = self.clone();
        thread::spawn(move || {
            while !engine.stop_flag.load(Ordering::Relaxed) {
                let running = platform::roblox_client_running();
                {
                    let mut s = engine.inner.lock().unwrap();
                    if s.client_running != running {
                        log_file::info(
                            "engine",
                            format!(
                                "client_running changed: {} -> {} {}",
                                s.client_running,
                                running,
                                platform::snapshot_windows_state()
                            ),
                        );
                        s.client_running = running;
                        s.request_repaint();
                    }
                }
                for _ in 0..(CLIENT_CHECK_SECONDS * 5) {
                    if engine.stop_flag.load(Ordering::Relaxed) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(200));
                }
            }
        });
    }

    fn spawn_auto_loop(&self) {
        let engine = self.clone();
        thread::spawn(move || {
            let mut last_ui_tick = Instant::now();
            while !engine.stop_flag.load(Ordering::Relaxed) {
                let (enabled, has_proc, retry_at) = {
                    let mut s = engine.inner.lock().unwrap();
                    if !s.auto_enabled {
                        (false, false, None)
                    } else if let Some(proc) = s.auto_process.as_mut() {
                        if let Some(code) = proc.poll() {
                            let elapsed = s
                                .auto_started_at
                                .map(|st| st.elapsed().as_secs_f64())
                                .unwrap_or(0.0);
                            log_file::info(
                                "engine",
                                format!("auto: process exited code={code} elapsed={elapsed:.1}s"),
                            );
                            s.auto_process = None;
                            s.auto_started_at = None;
                            let delay = if elapsed < EARLY_EXIT_SECONDS {
                                s.auto_phase = "early_exit".to_string();
                                AUTO_RETRY_SECONDS
                            } else {
                                s.auto_phase = "process_done".to_string();
                                if s.config.pity_cooldown_enabled {
                                    s.config.pity_delay
                                } else {
                                    AUTO_RETRY_SECONDS
                                }
                            };
                            s.auto_retry_at = Some(Instant::now() + Duration::from_secs_f64(delay));
                            s.request_repaint();
                            (true, false, s.auto_retry_at)
                        } else {
                            (true, true, None)
                        }
                    } else {
                        (true, false, s.auto_retry_at)
                    }
                };

                if !enabled {
                    thread::sleep(Duration::from_millis(250));
                    continue;
                }

                if has_proc {
                    if last_ui_tick.elapsed() >= Duration::from_secs(1) {
                        last_ui_tick = Instant::now();
                        engine.inner.lock().unwrap().request_repaint();
                    }
                    thread::sleep(Duration::from_millis(300));
                    continue;
                }

                if let Some(target) = retry_at {
                    if Instant::now() < target {
                        if last_ui_tick.elapsed() >= Duration::from_secs(1) {
                            last_ui_tick = Instant::now();
                            engine.inner.lock().unwrap().request_repaint();
                        }
                        thread::sleep(Duration::from_millis(250));
                        continue;
                    }
                }

                // Refresh feed before picking next candidate
                let (prev_seq, marker, filters, last_job, token) = {
                    let mut s = engine.inner.lock().unwrap();
                    if !s.auto_enabled {
                        continue;
                    }
                    s.auto_phase = "refreshing".to_string();
                    s.request_repaint();
                    (
                        s.frame_seq,
                        s.auto_marker.clone(),
                        s.filters.clone(),
                        s.auto_last_job.clone(),
                        s.token.clone(),
                    )
                };

                engine.fetch_once();

                let candidate = {
                    let mut s = engine.inner.lock().unwrap();
                    if !s.auto_enabled {
                        continue;
                    }
                    let picked = if s.frame_seq != prev_seq {
                        latest_for_marker(&s.feed, &marker, &filters, &last_job).cloned()
                    } else {
                        None
                    };
                    match picked {
                        None => {
                            s.auto_phase = "no_candidate".to_string();
                            s.auto_retry_at = Some(
                                Instant::now() + Duration::from_secs_f64(AUTO_RETRY_SECONDS),
                            );
                            s.request_repaint();
                            None
                        }
                        Some(row) if !row.joinable() => {
                            s.auto_phase = "no_server_id".to_string();
                            s.auto_retry_at = Some(
                                Instant::now() + Duration::from_secs_f64(AUTO_RETRY_SECONDS),
                            );
                            s.request_repaint();
                            None
                        }
                        Some(row) => Some(row),
                    }
                };

                let Some(row) = candidate else {
                    continue;
                };

                let launch_res = api::resolve_join_uri(&row, &token).and_then(|opt| {
                    let uri = opt.ok_or_else(|| "no_server_id".to_string())?;
                    platform::launch_client(&uri, true)
                });

                let mut s = engine.inner.lock().unwrap();
                match launch_res {
                    Ok(mut handle) => {
                        if !s.auto_enabled {
                            handle.terminate();
                            continue;
                        }
                        s.auto_process = Some(handle);
                        s.auto_current_job = row.job_id.clone();
                        s.auto_last_job = row.job_id.clone();
                        s.auto_started_at = Some(Instant::now());
                        s.auto_launches += 1;
                        s.telemetry.launches += 1;
                        s.telemetry.last_launch_unix = Some(Utc::now().timestamp());
                        s.auto_phase = "waiting_process".to_string();
                        s.auto_last_error.clear();
                        s.auto_retry_at = None;
                        log_file::info(
                            "engine",
                            format!(
                                "auto: launched marker={} job={} launch=#{}",
                                marker, row.job_id, s.auto_launches
                            ),
                        );
                    }
                    Err(err) => {
                        s.auto_last_error = err;
                        s.auto_phase = "error".to_string();
                        s.auto_retry_at =
                            Some(Instant::now() + Duration::from_secs_f64(AUTO_RETRY_SECONDS));
                    }
                }
                s.request_repaint();
            }
        });
    }
}
