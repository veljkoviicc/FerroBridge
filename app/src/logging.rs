//! Structured logging to %LOCALAPPDATA%\FerroBridge\logs\app-YYYYMMDD.log + in-memory ring.

use std::collections::VecDeque;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

const RING_MAX: usize = 600;

static RING: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();

fn ring() -> &'static Mutex<VecDeque<String>> {
    RING.get_or_init(|| Mutex::new(VecDeque::new()))
}

pub fn log(level: &str, component: &str, message: &str) {
    let ts = timestamp();
    let line = format!("{ts} {level:<5} {component:<10} {message}");
    if let Ok(mut r) = ring().lock() {
        if r.len() >= RING_MAX {
            r.pop_front();
        }
        r.push_back(line.clone());
    }
    let path = crate::paths::logs_dir().join(format!("app-{}.log", date_compact()));
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

pub fn info(component: &str, message: &str) {
    log("INFO", component, message);
}

#[allow(dead_code)]
pub fn warn(component: &str, message: &str) {
    log("WARN", component, message);
}

pub fn error(component: &str, message: &str) {
    log("ERROR", component, message);
}

pub fn snapshot() -> Vec<String> {
    ring()
        .lock()
        .map(|r| r.iter().cloned().collect())
        .unwrap_or_default()
}

fn date_compact() -> String {
    let (y, m, d, _, _, _) = local_time();
    format!("{y:04}{m:02}{d:02}")
}

fn timestamp() -> String {
    let (y, m, d, hh, mm, ss) = local_time();
    format!("{y:04}-{m:02}-{d:02} {hh:02}:{mm:02}:{ss:02}")
}

/// Local time via GetLocalTime (Win32).
fn local_time() -> (u16, u16, u16, u16, u16, u16) {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(t: *mut SystemTime);
    }
    unsafe {
        let mut t: SystemTime = std::mem::zeroed();
        GetLocalTime(&mut t);
        (t.year, t.month, t.day, t.hour, t.minute, t.second)
    }
}
