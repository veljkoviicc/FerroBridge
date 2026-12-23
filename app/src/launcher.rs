//! Research-mode client launcher: runs RustClient.exe under Intel SDE (offline, localhost only).

use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq)]
pub enum ClientPhase {
    Stopped,
    Booting,
    Menu,
    Exited(String),
    #[allow(dead_code)]
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct ClientStatus {
    pub phase: ClientPhase,
    pub pid: Option<u32>,
    pub stage: String,
    pub log_path: String,
    pub started_at: Option<Instant>,
    pub menu_at: Option<Instant>,
}

impl Default for ClientStatus {
    fn default() -> Self {
        Self {
            phase: ClientPhase::Stopped,
            pid: None,
            stage: String::new(),
            log_path: String::new(),
            started_at: None,
            menu_at: None,
        }
    }
}

#[derive(Clone)]
pub struct ClientLauncher {
    status: Arc<Mutex<ClientStatus>>,
    child: Arc<Mutex<Option<(Child, Option<crate::win32::Job>)>>>,
}

impl ClientLauncher {
    pub fn new() -> Self {
        Self {
            status: Arc::new(Mutex::new(ClientStatus::default())),
            child: Arc::new(Mutex::new(None)),
        }
    }

    pub fn status(&self) -> ClientStatus {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn is_active(&self) -> bool {
        matches!(self.status().phase, ClientPhase::Booting | ClientPhase::Menu)
    }

    pub fn start(&self, game_dir: &Path, sde: &Path, port: u16) -> Result<(), String> {
        let mut st = self.status.lock().map_err(|_| "state lock poisoned".to_string())?;
        if matches!(st.phase, ClientPhase::Booting | ClientPhase::Menu) {
            return Err("client is already running".into());
        }
        if let Some(p) = crate::win32::eac_running() {
            return Err(format!(
                "Easy Anti-Cheat process is running ({p}). Close it first - FerroBridge never starts EAC."
            ));
        }
        let client = game_dir.join("RustClient.exe");
        if !client.is_file() {
            return Err(format!("RustClient.exe not found at {}", client.display()));
        }
        if !sde.is_file() {
            return Err(format!("sde.exe not found at {}", sde.display()));
        }

        let log_dir = game_dir.join("local").join("logs");
        let before: HashSet<String> = std::fs::read_dir(&log_dir)
            .map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect())
            .unwrap_or_default();

        let out = File::create(crate::paths::app_data_dir().join("client-sde-out.txt")).ok();
        let err = File::create(crate::paths::app_data_dir().join("client-sde-err.txt")).ok();
        let mut cmd = Command::new(sde);
        cmd.args(["-hsw", "-sync_avx512_state", "0", "-chip_check_disable", "1", "--"])
            .arg(&client)
            .current_dir(game_dir)
            .env("VK_LOADER_LAYERS_DISABLE", "VK_LAYER_MEDAL_CAPTURE_V2")
            .stdin(Stdio::null());
        if let Some(o) = out {
            cmd.stdout(Stdio::from(o));
        } else {
            cmd.stdout(Stdio::null());
        }
        if let Some(e) = err {
            cmd.stderr(Stdio::from(e));
        } else {
            cmd.stderr(Stdio::null());
        }
        let child = cmd.spawn().map_err(|e| format!("failed to start SDE: {e}"))?;
        let job = crate::win32::Job::kill_on_close();
        if let Some(j) = &job {
            if !j.assign(child.as_raw_handle() as *mut std::ffi::c_void) {
                crate::logging::warn("launcher", "could not assign SDE process to job object");
            }
        }

        st.phase = ClientPhase::Booting;
        st.pid = Some(child.id());
        st.stage = "launched under Intel SDE".into();
        st.log_path = String::new();
        st.started_at = Some(Instant::now());
        st.menu_at = None;
        crate::logging::info(
            "launcher",
            &format!(
                "started: sde={} client={} port={} pid={}",
                sde.display(),
                client.display(),
                port,
                child.id()
            ),
        );
        if let Ok(mut c) = self.child.lock() {
            *c = Some((child, job));
        }
        drop(st);

        let status = self.status.clone();
        let slot = self.child.clone();
        let game = game_dir.to_path_buf();
        std::thread::spawn(move || {
            let mut log_file: Option<PathBuf> = None;
            let mut pos: u64 = 0;
            let mut last_stage = String::new();
            loop {
                std::thread::sleep(Duration::from_millis(1000));
                if log_file.is_none() {
                    if let Ok(rd) = std::fs::read_dir(game.join("local").join("logs")) {
                        let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
                        for e in rd.flatten() {
                            let name = e.file_name().to_string_lossy().to_string();
                            if name.starts_with("client-") && name.ends_with(".log") && !before.contains(&name) {
                                if let Ok(md) = e.metadata() {
                                    if let Ok(mt) = md.modified() {
                                        if best.as_ref().map(|(t, _)| mt > *t).unwrap_or(true) {
                                            best = Some((mt, e.path()));
                                        }
                                    }
                                }
                            }
                        }
                        if let Some((_, p)) = best {
                            crate::logging::info("launcher", &format!("client log: {}", p.display()));
                            if let Ok(mut st) = status.lock() {
                                st.log_path = p.to_string_lossy().to_string();
                            }
                            log_file = Some(p);
                        }
                    }
                }
                if let Some(lf) = &log_file {
                    if let Ok(mut f) = std::fs::File::open(lf) {
                        let _ = f.seek(SeekFrom::Start(pos));
                        let mut chunk = String::new();
                        if f.read_to_string(&mut chunk).is_ok() {
                            pos += chunk.len() as u64;
                            for line in chunk.lines() {
                                if let Some(idx) = line.find("[Bootstrap] ") {
                                    let rest = &line[idx + 12..];
                                    if rest.trim() == "Done" || rest.starts_with("Done") {
                                        let mut st = match status.lock() {
                                            Ok(s) => s,
                                            Err(_) => break,
                                        };
                                        if st.phase == ClientPhase::Booting {
                                            st.phase = ClientPhase::Menu;
                                            st.stage = "MAIN MENU REACHED".into();
                                            st.menu_at = Some(Instant::now());
                                            crate::logging::info("launcher", "main menu reached");
                                        }
                                    } else if !rest.contains("done in") && !rest.contains("DONE") {
                                        let stage = rest.trim().to_string();
                                        if stage != last_stage {
                                            last_stage = stage.clone();
                                            if let Ok(mut st) = status.lock() {
                                                st.stage = stage;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let mut exit_code: Option<String> = None;
                if let Ok(mut guard) = slot.lock() {
                    if let Some((c, _job)) = guard.as_mut() {
                        match c.try_wait() {
                            Ok(Some(code)) => exit_code = Some(format!("client exited (code {code})")),
                            Ok(None) => {}
                            Err(e) => exit_code = Some(format!("wait failed: {e}")),
                        }
                        if exit_code.is_some() {
                            *guard = None;
                        }
                    }
                }
                if let Some(msg) = exit_code {
                    if let Ok(mut st) = status.lock() {
                        // allow re-launch
                        st.phase = ClientPhase::Exited(msg.clone());
                        st.stage = msg.clone();
                        st.pid = None;
                    }
                    crate::logging::info("launcher", &msg);
                    break;
                }
            }
        });
        Ok(())
    }

    pub fn stop(&self) -> Result<(), String> {
        if let Ok(mut guard) = self.child.lock() {
            if let Some((mut c, job)) = guard.take() {
                if let Some(j) = &job {
                    j.terminate();
                }
                let _ = c.kill();
                let _ = c.wait();
            }
        }
        if let Ok(mut st) = self.status.lock() {
            st.phase = ClientPhase::Stopped;
            st.pid = None;
            st.stage.clear();
        }
        crate::logging::info("launcher", "stop requested");
        Ok(())
    }
}

/// Parse the newest new client log for a given stage marker (helper for tests / diagnostics).
#[allow(dead_code)]
pub fn contains_menu_marker(log_text: &str) -> bool {
    log_text.lines().any(|l| l.contains("[Bootstrap] Done"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_marker_detected() {
        let log = "[Info] [Bootstrap] Startup\n[Info] [Bootstrap] Done\n";
        assert!(contains_menu_marker(log));
        assert!(!contains_menu_marker("[Info] [Bootstrap] Startup\n"));
    }
}
