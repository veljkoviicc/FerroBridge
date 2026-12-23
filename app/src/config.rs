//! Settings + cvar profile handling (backups, apply, restore).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub game_dir: String,
    pub sde_exe: String,
    pub server_port: u16,
    pub server_identity: String,
    pub server_hostname: String,
    pub server_seed: u32,
    pub server_world_size: u32,
    pub server_max_players: u32,
    pub server_level: String,
    pub server_wait_sec: u64,
    pub keep_server: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            game_dir: String::new(),
            sde_exe: String::new(),
            server_port: 28015,
            server_identity: "ferrobridge".into(),
            server_hostname: "FerroBridge".into(),
            server_seed: 12345,
            server_world_size: 1000,
            server_max_players: 8,
            server_level: "Procedural Map".into(),
            server_wait_sec: 180,
            keep_server: false,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let p = crate::paths::settings_path();
        std::fs::read_to_string(p)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let p = crate::paths::settings_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(p, json);
        }
    }
}

/// One reversible cvar override.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CvarChange {
    pub key: String,
    pub from: Option<String>,
    pub to: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CvarValueType {
    Bool,
    Int,
}

#[derive(Debug, Clone)]
pub struct CvarDef {
    pub key: &'static str,
    pub ty: CvarValueType,
    pub default_view: &'static str,
    pub title: &'static str,
    pub note: &'static str,
}

/// Candidate in-engine levers (no visual quality reduction; measured A/B pending for several).
pub fn cvar_defs() -> Vec<CvarDef> {
    vec![
        CvarDef {
            key: "shadowcaching.enabled",
            ty: CvarValueType::Bool,
            default_view: "Stock value: False (baseline)",
            title: "Shadow caching",
            note: "Caches static shadow maps instead of re-rendering them every frame. No visual change expected; A/B measurement pending.",
        },
        CvarDef {
            key: "culling.toggle",
            ty: CvarValueType::Bool,
            default_view: "Stock value: False (baseline)",
            title: "Culling system",
            note: "Enables visibility culling. Should reduce draw work; verify no visible pop-in. A/B measurement pending.",
        },
        CvarDef {
            key: "indirect_instancing.enabled",
            ty: CvarValueType::Bool,
            default_view: "Stock value: False (baseline)",
            title: "Indirect instancing",
            note: "GPU-driven instancing path. A/B measurement pending.",
        },
        CvarDef {
            key: "graphics.reflexmode",
            ty: CvarValueType::Int,
            default_view: "Stock value: 1 (baseline)",
            title: "NVIDIA Reflex mode",
            note: "0 = off, 1 = on. Latency feature, not a quality setting. A/B measurement pending.",
        },
    ]
}

pub fn client_cfg_path(game_dir: &std::path::Path) -> PathBuf {
    game_dir.join("cfg").join("client.cfg")
}

pub fn read_cvar(cfg_text: &str, key: &str) -> Option<String> {
    for line in cfg_text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix(key) {
            if rest.starts_with(char::is_whitespace) {
                let v = rest.trim();
                if !v.is_empty() {
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

pub fn set_cvar(cfg_text: &str, key: &str, value: &str) -> String {
    let eol = if cfg_text.contains("\r\n") { "\r\n" } else { "\n" };
    let trailing = cfg_text.ends_with('\n');
    let mut out = String::new();
    let mut found = false;
    for line in cfg_text.lines() {
        let t = line.trim_start();
        let rest = t.strip_prefix(key).filter(|r| r.starts_with(char::is_whitespace));
        if let Some(rest) = rest.filter(|_| !found) {
            let old = rest.trim();
            let formatted = if old.starts_with('"') && !(value.starts_with('"') && value.ends_with('"')) {
                format!("{key} \"{value}\"")
            } else {
                format!("{key} {value}")
            };
            out.push_str(&formatted);
            found = true;
        } else {
            out.push_str(line);
        }
        out.push_str(eol);
    }
    if !found {
        out.push_str(&format!("{key} {value}{eol}"));
    } else if !trailing {
        let n = out.len() - eol.len();
        out.truncate(n);
    }
    out
}

pub fn diff_cvars(old: &str, new: &str) -> Vec<(String, String, String)> {
    let mut keys: Vec<String> = Vec::new();
    for line in old.lines().chain(new.lines()) {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with("//") {
            continue;
        }
        if let Some(k) = t.split_whitespace().next() {
            if !keys.iter().any(|x| x == k) {
                keys.push(k.to_string());
            }
        }
    }
    let mut out = Vec::new();
    for k in keys {
        let a = read_cvar(old, &k).unwrap_or_default();
        let b = read_cvar(new, &k).unwrap_or_default();
        if a != b {
            out.push((k, a, b));
        }
    }
    out
}

/// Backup current client.cfg into %LOCALAPPDATA%\FerroBridge\backups.
pub fn backup_client_cfg(game_dir: &std::path::Path) -> Result<PathBuf, String> {
    let cfg = client_cfg_path(game_dir);
    let text = std::fs::read_to_string(&cfg).map_err(|e| format!("cannot read {}: {e}", cfg.display()))?;
    let stamp = chrono_stamp();
    let dest = crate::paths::backups_dir().join(format!("client.cfg.{stamp}"));
    std::fs::write(&dest, &text).map_err(|e| format!("cannot write backup {}: {e}", dest.display()))?;
    crate::logging::info("config", &format!("backup {} -> {}", cfg.display(), dest.display()));
    Ok(dest)
}

pub fn apply_cvars(game_dir: &std::path::Path, changes: &[CvarChange]) -> Result<(PathBuf, String), String> {
    let cfg = client_cfg_path(game_dir);
    let old = std::fs::read_to_string(&cfg).map_err(|e| format!("cannot read {}: {e}", cfg.display()))?;
    let backup = backup_client_cfg(game_dir)?;
    let mut new = old.clone();
    for c in changes {
        new = set_cvar(&new, &c.key, &c.to);
    }
    let diff = diff_cvars(&old, &new);
    std::fs::write(&cfg, &new).map_err(|e| format!("cannot write {}: {e}", cfg.display()))?;
    let mut msg = String::new();
    for (k, a, b) in &diff {
        msg.push_str(&format!("{k}: '{a}' -> '{b}'\n"));
    }
    crate::logging::info("config", &format!("applied {} cvar change(s) (backup {})", diff.len(), backup.display()));
    Ok((backup, msg))
}

pub fn restore_backup(game_dir: &std::path::Path, backup: &std::path::Path) -> Result<(), String> {
    let text = std::fs::read_to_string(backup).map_err(|e| format!("cannot read backup: {e}"))?;
    let cfg = client_cfg_path(game_dir);
    std::fs::write(&cfg, text).map_err(|e| format!("cannot write {}: {e}", cfg.display()))?;
    crate::logging::info("config", &format!("restored {} from {}", cfg.display(), backup.display()));
    Ok(())
}

pub fn list_backups() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(crate::paths::backups_dir())
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.file_name().to_string_lossy().starts_with("client.cfg."))
                .map(|e| e.path())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v.reverse();
    v
}

fn chrono_stamp() -> String {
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
        format!(
            "{:04}{:02}{:02}-{:02}{:02}{:02}",
            t.year, t.month, t.day, t.hour, t.minute, t.second
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cvar_roundtrip() {
        let cfg = "graphics.af 16\nshadowcaching.enabled False\nfps.limit 240\n";
        let out = set_cvar(cfg, "shadowcaching.enabled", "True");
        assert_eq!(read_cvar(&out, "shadowcaching.enabled").as_deref(), Some("True"));
        assert_eq!(read_cvar(&out, "graphics.af").as_deref(), Some("16"));
        let out2 = set_cvar(&out, "culling.toggle", "True");
        assert_eq!(read_cvar(&out2, "culling.toggle").as_deref(), Some("True"));
        let d = diff_cvars(cfg, &out);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].0, "shadowcaching.enabled");
    }

    #[test]
    fn prefix_keys_not_confused() {
        let cfg = "culling.env True\nculling.toggle False\n";
        let out = set_cvar(cfg, "culling.toggle", "True");
        assert_eq!(read_cvar(&out, "culling.env").as_deref(), Some("True"));
        assert_eq!(read_cvar(&out, "culling.toggle").as_deref(), Some("True"));
    }

    #[test]
    fn crlf_and_quoting_preserved() {
        let cfg = "a.b 1\r\nshadowcaching.enabled \"False\"\r\nc.d 2\r\n";
        let out = set_cvar(cfg, "shadowcaching.enabled", "True");
        assert_eq!(out, "a.b 1\r\nshadowcaching.enabled \"True\"\r\nc.d 2\r\n");
        assert!(!out.replace("\r\n", "").contains('\n'));
        let lf = "shadowcaching.enabled False\nx 1\n";
        assert_eq!(set_cvar(lf, "shadowcaching.enabled", "True"), "shadowcaching.enabled True\nx 1\n");
    }
}
