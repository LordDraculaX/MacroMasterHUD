//! XDG config, settings, macro library, and diagnostics persistence.
//!
//! Mirrors Windows `%APPDATA%\MacroMasterHUD` under `~/.config/MacroMasterHUD`.

use crate::state::{HistoryEntry, Settings};
use macro_schema::{load_macro, validate, MacroFile};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("macro error: {0}")]
    Macro(#[from] macro_schema::LoadError),
    #[error("macro validation failed: {0}")]
    Validation(#[from] macro_schema::ValidationError),
    #[error("macro not found")]
    NotFound,
}

pub fn config_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("MacroMasterHUD")
}

pub fn macros_dir() -> PathBuf {
    config_dir().join("Macros")
}

pub fn settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

pub fn diagnostics_path() -> PathBuf {
    config_dir().join("diagnostics.log")
}

pub fn write_json_atomic(path: &Path, value: &impl serde::Serialize) -> Result<(), ConfigError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(value)?;
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let temp = path.with_extension(format!("tmp-{nonce}"));
    fs::write(&temp, json.as_bytes())?;
    fs::rename(&temp, path)?;
    Ok(())
}

pub fn load_settings() -> Settings {
    match fs::read_to_string(settings_path()) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => Settings::default(),
    }
}

pub fn save_settings(settings: &Settings) -> Result<(), ConfigError> {
    write_json_atomic(&settings_path(), settings)
}

pub fn log_diagnostic(message: &str) {
    let line = format!(
        "{} {}\n",
        chrono_stamp(),
        message
    );
    if let Some(parent) = diagnostics_path().parent() {
        let _ = fs::create_dir_all(parent);
    }
    use std::io::Write;
    if let Ok(mut file) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(diagnostics_path())
    {
        let _ = file.write_all(line.as_bytes());
    }
}

pub fn chrono_stamp() -> String {
    // Small local timestamp without extra date crates.
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = secs / 86400;
    let rem = secs % 86400;
    let (hour, min, sec) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // Civil date from days since epoch (Howard Hinnant's algorithm).
    let z = days as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02} {hour:02}:{min:02}:{sec:02}")
}

/// Collision-resistant filename in the same style as `New-MacroFilePath`.
pub fn new_macro_path() -> PathBuf {
    let now = chrono_stamp().replace(['-', ':'], "");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let suffix = format!("{:06x}", nanos & 0xfff_fff);
    macros_dir().join(format!("Macro_{now}_{suffix}.json"))
}

pub fn save_macro(file: &MacroFile) -> Result<PathBuf, ConfigError> {
    validate(file)?;
    let path = new_macro_path();
    write_json_atomic(&path, file)?;
    Ok(path)
}

pub fn list_macros() -> Vec<HistoryEntry> {
    let mut entries = Vec::new();
    let dir = macros_dir();
    let Ok(read_dir) = fs::read_dir(&dir) else {
        return entries;
    };
    for item in read_dir.flatten() {
        let path = item.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Ok(file) = load_macro(&path) {
            let input_count = file.events.iter().filter(|e| e.kind.is_input()).count();
            entries.push(HistoryEntry {
                name: file.name,
                path: path.to_string_lossy().into_owned(),
                duration: file.duration,
                input_count,
            });
        }
    }
    entries.sort_by(|a, b| b.path.cmp(&a.path));
    entries
}

pub fn rename_macro(path: &str, new_name: &str) -> Result<(), ConfigError> {
    let new_name = new_name.trim();
    if new_name.is_empty() {
        return Err(ConfigError::NotFound);
    }
    let mut file = load_macro(path)?;
    file.name = new_name.to_owned();
    write_json_atomic(Path::new(path), &file)?;
    Ok(())
}

pub fn delete_macro(path: &str) -> Result<(), ConfigError> {
    let target = Path::new(path);
    if target.parent() != Some(macros_dir().as_path()) {
        return Err(ConfigError::NotFound);
    }
    fs::remove_file(target)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use macro_schema::{EventKind, MacroEvent};

    #[test]
    fn timestamp_is_well_formed() {
        assert!(chrono_stamp().len() >= 19);
        assert!(chrono_stamp().starts_with("20"));
    }

    #[test]
    fn new_macro_path_uses_macro_prefix() {
        let name = new_macro_path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        assert!(name.starts_with("Macro_"));
        assert!(name.ends_with(".json"));
    }

    #[test]
    fn json_atomic_round_trip() {
        let dir = std::env::temp_dir().join("mmh-config-test");
        let path = dir.join("settings.json");
        let settings = Settings::default();
        write_json_atomic(&path, &settings).unwrap();
        let loaded: Settings = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(loaded, settings);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rename_rejects_empty() {
        assert!(rename_macro("/tmp/x.json", "   ").is_err());
    }

    #[test]
    fn macro_file_has_inputs() {
        let file = MacroFile {
            name: "x".into(),
            duration: 0,
            events: vec![MacroEvent::input(0, EventKind::MouseLeft, 0, true)],
            schema_version: None,
        };
        assert_eq!(file.events.iter().filter(|e| e.kind.is_input()).count(), 1);
    }
}
