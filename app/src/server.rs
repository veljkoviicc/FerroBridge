//! Local Ferrite dedicated server manager (Phase 4 procedure, reimplemented natively).

use std::fs::File;
use std::net::UdpSocket;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::config::Settings;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, PartialEq)]
pub enum ServerPhase {
    Stopped,
    Starting,
    Running,
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct ServerStatus {
    pub phase: ServerPhase,
    pub pid: Option<u32>,
    pub started_at: Option<Instant>,
    pub log_path: String,
    pub port: u16,
    pub stage: String,
}

impl Default for ServerStatus {
    fn default() -> Self {
        Self {
            phase: ServerPhase::Stopped,
            pid: None,
            started_at: None,
            log_path: String::new(),
            port: 28015,
            stage: String::new(),
        }
    }
}

#[derive(Clone)]
pub struct ServerManager {
    status: Arc<Mutex<ServerStatus>>,
    child: Arc<Mutex<Option<(Child, Option<crate::win32::Job>)>>>,
}

impl ServerManager {
    pub fn new() -> Self {
        Self {
            status: Arc::new(Mutex::new(ServerStatus::default())),
            child: Arc::new(Mutex::new(None)),
        }
    }

    pub fn status(&self) -> ServerStatus {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn is_active(&self) -> bool {
        matches!(self.status().phase, ServerPhase::Starting | ServerPhase::Running)
    }

    pub fn start(&self, game_dir: &std::path::Path, s: &Settings) -> Result<(), String> {
        let mut st = self.status.lock().map_err(|_| "state lock poisoned".to_string())?;
        if matches!(st.phase, ServerPhase::Starting | ServerPhase::Running) {
            return Err("server is already running or starting".into());
        }
        let exe = game_dir.join("server").join("RustDedicated.exe");
        if !exe.is_file() {
            return Err(format!("RustDedicated.exe not found at {}", exe.display()));
        }

        // UDP port conflict check (bind test). A running local server holds the port.
        if let Err(e) = UdpSocket::bind(("0.0.0.0", s.server_port)) {
            return Err(format!(
                "UDP port {} is already in use ({e}). Stop the other server or change the port.",
                s.server_port
            ));
        }

        let base = crate::paths::server_dir();
        let work = base.join("work");
        let userdata = base.join("userdata");
        let log = base.join("server.log");
        let _ = std::fs::create_dir_all(&work);
        let _ = std::fs::create_dir_all(&userdata);
        if log.exists() {
            let _ = std::fs::remove_file(&log);
        }
        let out = File::create(base.join("server-out.txt")).map_err(|e| format!("server-out.txt: {e}"))?;
        let err = File::create(base.join("server-err.txt")).map_err(|e| format!("server-err.txt: {e}"))?;

        let args: Vec<String> = vec![
            "--no-online-backends".into(),
            "--user-data".into(),
            userdata.to_string_lossy().to_string(),
            "--content-folder".into(),
            game_dir.to_string_lossy().to_string(),
            "--log".into(),
            log.to_string_lossy().to_string(),
            "--log-level".into(),
            "info".into(),
            "-batchmode".into(),
            "-nosteam".into(),
            "-insecure".into(),
            "+server.port".into(),
            s.server_port.to_string(),
            "+server.identity".into(),
            s.server_identity.clone(),
            "+server.hostname".into(),
            s.server_hostname.clone(),
            "+server.seed".into(),
            s.server_seed.to_string(),
            "+server.worldsize".into(),
            s.server_world_size.to_string(),
            "+server.maxplayers".into(),
            s.server_max_players.to_string(),
            "+server.saveinterval".into(),
            "120".into(),
            "+server.level".into(),
            s.server_level.clone(),
        ];

        let child = Command::new(&exe)
            .args(&args)
            .current_dir(&work)
            .env("FERRITE_RUSTBOOT_OFFLINE", "1")
            .stdout(Stdio::from(out))
            .stderr(Stdio::from(err))
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("failed to start server: {e}"))?;
        let job = crate::win32::Job::kill_on_close();
        if let Some(j) = &job {
            if !j.assign(child.as_raw_handle() as *mut std::ffi::c_void) {
                crate::logging::warn("server", "could not assign server process to job object");
            }
        }

        st.phase = ServerPhase::Starting;
        st.pid = Some(child.id());
        st.started_at = Some(Instant::now());
        st.log_path = log.to_string_lossy().to_string();
        st.port = s.server_port;
        st.stage = "process started".into();
        crate::logging::info("server", &format!("started RustDedicated pid={} port={}", child.id(), s.server_port));
        if let Ok(mut c) = self.child.lock() {
            *c = Some((child, job));
        }
        drop(st);

        let status = self.status.clone();
        let child_slot = self.child.clone();
        let wait_sec = s.server_wait_sec.max(10);
        let log_path = log.clone();
        std::thread::spawn(move || {
            let t0 = Instant::now();
            let mut tail = String::new();
            loop {
                std::thread::sleep(Duration::from_millis(500));
                let mut exited: Option<String> = None;
                if let Ok(mut guard) = child_slot.lock() {
                    if let Some((c, _job)) = guard.as_mut() {
                        if let Ok(Some(code)) = c.try_wait() {
                            exited = Some(format!("server process exited early (code {code})"));
                        }
                    }
                }
                if let Ok(text) = std::fs::read_to_string(&log_path) {
                    let lines: Vec<&str> = text.lines().collect();
                    let start = lines.len().saturating_sub(8);
                    tail = lines[start..].join("\n");
                    if text.contains("Server startup complete") {
                        if let Ok(mut st) = status.lock() {
                            st.phase = ServerPhase::Running;
                            st.stage = "Server startup complete".into();
                        }
                        crate::logging::info("server", &format!("ready in {:.1} s", t0.elapsed().as_secs_f32()));
                        break;
                    }
                }
                if let Some(reason) = exited {
                    if let Ok(mut st) = status.lock() {
                        st.phase = ServerPhase::Failed(format!("{reason}\n{tail}"));
                        st.pid = None;
                    }
                    crate::logging::error("server", &reason);
                    break;
                }
                if t0.elapsed().as_secs() as u64 > wait_sec {
                    if let Ok(mut st) = status.lock() {
                        st.phase = ServerPhase::Failed(format!(
                            "server did not reach 'Server startup complete' in {wait_sec} s\n{tail}"
                        ));
                    }
                    crate::logging::error("server", "startup timeout");
                    let _ = stop_child(&child_slot);
                    break;
                }
                if let Ok(mut st) = status.lock() {
                    st.stage = format!("waiting for readiness ({:.0} s)", t0.elapsed().as_secs_f32());
                }
            }
        });
        Ok(())
    }

    pub fn stop(&self) -> Result<(), String> {
        let ok = stop_child(&self.child);
        if let Ok(mut st) = self.status.lock() {
            st.phase = ServerPhase::Stopped;
            st.pid = None;
            st.started_at = None;
            st.stage = String::new();
        }
        crate::logging::info("server", "stop requested");
        ok
    }

    pub fn log_tail(&self, max_lines: usize) -> Vec<String> {
        let p = self.status().log_path;
        if p.is_empty() {
            return Vec::new();
        }
        read_tail(std::path::Path::new(&p), max_lines)
    }
}

fn stop_child(slot: &Arc<Mutex<Option<(Child, Option<crate::win32::Job>)>>>) -> Result<(), String> {
    if let Ok(mut guard) = slot.lock() {
        if let Some((mut c, job)) = guard.take() {
            if let Some(j) = &job {
                j.terminate();
            }
            let _ = c.kill();
            let _ = c.wait();
        }
    }
    Ok(())
}

pub fn read_tail(path: &std::path::Path, max_lines: usize) -> Vec<String> {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            let lines: Vec<&str> = text.lines().collect();
            let start = lines.len().saturating_sub(max_lines);
            lines[start..].iter().map(|s| s.to_string()).collect()
        }
        Err(_) => Vec::new(),
    }
}
