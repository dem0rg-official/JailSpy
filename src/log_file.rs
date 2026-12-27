use chrono::Local;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

struct LogSink {
    persistent: Option<File>,
    latest: Option<File>,
}

static LOGGER: OnceLock<Mutex<LogSink>> = OnceLock::new();

pub fn init(persistent_path: PathBuf, latest_path: PathBuf) {
    let _ = LOGGER.get_or_init(|| {
        if let Some(parent) = persistent_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let persistent = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&persistent_path)
            .ok();
        let latest = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&latest_path)
            .ok();
        Mutex::new(LogSink { persistent, latest })
    });
}

pub fn write(level: &str, scope: &str, msg: &str) {
    let Some(lock) = LOGGER.get() else {
        return;
    };
    let ts = Local::now().format("%Y-%m-%d %H:%M:%S");
    let line = format!("{ts} {level} [{scope}] {msg}\n");
    if let Ok(mut sink) = lock.lock() {
        if let Some(f) = sink.persistent.as_mut() {
            let _ = f.write_all(line.as_bytes());
            let _ = f.flush();
        }
        if let Some(f) = sink.latest.as_mut() {
            let _ = f.write_all(line.as_bytes());
            let _ = f.flush();
        }
    }
}

pub fn info(scope: &str, msg: impl AsRef<str>) {
    write("INFO", scope, msg.as_ref());
}

pub fn warn(scope: &str, msg: impl AsRef<str>) {
    write("WARNING", scope, msg.as_ref());
}

#[allow(dead_code)]
pub fn error(scope: &str, msg: impl AsRef<str>) {
    write("ERROR", scope, msg.as_ref());
}
