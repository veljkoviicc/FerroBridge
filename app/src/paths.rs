//! Filesystem discovery: app data dir, RustStaging, Steam libraries, Intel SDE.

use std::path::{Path, PathBuf};

pub fn app_data_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    let dir = PathBuf::from(base).join("FerroBridge");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn logs_dir() -> PathBuf {
    let dir = app_data_dir().join("logs");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn backups_dir() -> PathBuf {
    let dir = app_data_dir().join("backups");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn server_dir() -> PathBuf {
    let dir = app_data_dir().join("server");
    let _ = std::fs::create_dir_all(dir.join("work")).ok();
    let _ = std::fs::create_dir_all(dir.join("userdata")).ok();
    dir
}

pub fn settings_path() -> PathBuf {
    app_data_dir().join("settings.json")
}

#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct RustInstall {
    pub game_dir: Option<PathBuf>,
    pub client_exe: Option<PathBuf>,
    pub server_exe: Option<PathBuf>,
    pub client_present: bool,
    pub server_present: bool,
}

pub fn validate_install(game_dir: &Path) -> RustInstall {
    let client = game_dir.join("RustClient.exe");
    let server = game_dir.join("server").join("RustDedicated.exe");
    RustInstall {
        game_dir: Some(game_dir.to_path_buf()),
        client_present: client.is_file(),
        server_present: server.is_file(),
        client_exe: client.is_file().then_some(client),
        server_exe: server.is_file().then_some(server),
    }
}

/// Discover RustStaging installations: explicit override, Steam library folders, common paths.
pub fn discover_rust_installations(override_dir: Option<&str>) -> Vec<RustInstall> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(d) = override_dir {
        if !d.trim().is_empty() {
            roots.push(PathBuf::from(d));
        }
    }
    for lib in steam_libraries() {
        roots.push(lib.join("steamapps").join("common").join("RustStaging"));
    }
    for guess in [
        r"C:\Program Files (x86)\Steam\steamapps\common\RustStaging",
        r"C:\Program Files\Steam\steamapps\common\RustStaging",
        r"D:\SteamLibrary\steamapps\common\RustStaging",
        r"E:\SteamLibrary\steamapps\common\RustStaging",
        r"F:\SteamLibrary\steamapps\common\RustStaging",
        r"I:\SteamLibrary\steamapps\common\RustStaging",
    ] {
        roots.push(PathBuf::from(guess));
    }
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for r in roots {
        let key = r.to_string_lossy().to_lowercase();
        if seen.insert(key) && r.exists() {
            let v = validate_install(&r);
            if v.client_present || v.server_present {
                out.push(v);
            }
        }
    }
    out
}

/// Parse Steam libraryfolders.vdf files for library root paths.
fn steam_libraries() -> Vec<PathBuf> {
    let mut vdfs: Vec<PathBuf> = Vec::new();
    for base in [
        std::env::var("ProgramFiles(x86)").unwrap_or_default() + r"\Steam",
        std::env::var("ProgramFiles").unwrap_or_default() + r"\Steam",
    ] {
        let p = PathBuf::from(base).join("steamapps").join("libraryfolders.vdf");
        if p.is_file() {
            vdfs.push(p);
        }
    }
    let mut libs = Vec::new();
    for vdf in vdfs {
        if let Ok(text) = std::fs::read_to_string(&vdf) {
            for line in text.lines() {
                let t = line.trim();
                if let Some(rest) = t.strip_prefix("\"path\"") {
                    let mut parts = rest.split('"').filter(|s| !s.trim().is_empty());
                    if let Some(p) = parts.next() {
                        if p.len() > 1 {
                            libs.push(PathBuf::from(p.replace("\\\\", "\\")));
                        }
                    }
                }
            }
        }
    }
    libs
}

/// Intel SDE discovery mirrors FerroBridge.ps1 (never downloaded or bundled by the app).
pub fn discover_sde(override_exe: Option<&str>) -> Option<PathBuf> {
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Some(s) = override_exe {
        if !s.trim().is_empty() {
            cands.push(PathBuf::from(s));
        }
    }
    for var in ["FERROBRIDGE_SDE", "SDE_EXE"] {
        if let Ok(v) = std::env::var(var) {
            if !v.trim().is_empty() {
                cands.push(PathBuf::from(v));
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if let Ok(rd) = std::fs::read_dir(dir) {
                for e in rd.flatten() {
                    let n = e.file_name().to_string_lossy().to_lowercase();
                    if n.starts_with("sde") && e.path().is_dir() {
                        let p = e.path().join("sde.exe");
                        if p.is_file() {
                            cands.push(p);
                        }
                    }
                }
                let p = dir.join("sde.exe");
                if p.is_file() {
                    cands.push(p);
                }
            }
        }
    }
    for p in [
        r"C:\sde\sde.exe",
        r"I:\sde\sde.exe",
        r"C:\Users\Public\sde\sde.exe",
    ] {
        cands.push(PathBuf::from(p));
    }
    // dev layout: repo/compat-research/sde-external-*/sde.exe and %TEMP%\compat-research (research machines)
    let mut search_roots: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        let mut cur = exe.parent().map(|p| p.to_path_buf());
        for _ in 0..6 {
            if let Some(d) = cur {
                search_roots.push(d.join("compat-research"));
                cur = d.parent().map(|p| p.to_path_buf());
            }
        }
    }
    if let Ok(tmp) = std::env::var("TEMP") {
        search_roots.push(PathBuf::from(&tmp).join("compat-research"));
        search_roots.push(PathBuf::from(&tmp).join("opencode").join("compat-research"));
    }
    for sr in search_roots {
        if let Ok(rd) = std::fs::read_dir(&sr) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_lowercase();
                if n.starts_with("sde") && e.path().is_dir() {
                    let p = e.path().join("sde.exe");
                    if p.is_file() {
                        cands.push(p);
                    }
                }
            }
        }
    }
    if let Ok(path) = std::env::var("PATH") {
        for dir in path.split(';') {
            if dir.trim().is_empty() {
                continue;
            }
            let p = PathBuf::from(dir).join("sde.exe");
            if p.is_file() {
                cands.push(p);
            }
        }
    }
    cands.into_iter().find(|p| p.is_file())
}

/// Newest client log in `<game>/local/logs`.
pub fn newest_client_log(game_dir: &Path) -> Option<PathBuf> {
    let dir = game_dir.join("local").join("logs");
    let rd = std::fs::read_dir(dir).ok()?;
    rd.flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            n.starts_with("client-") && n.ends_with(".log")
        })
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
        .map(|e| e.path())
}
