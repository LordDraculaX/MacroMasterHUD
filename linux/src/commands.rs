//! Tauri commands exposed to the web UI.

use macro_engine::{replay, x11::X11Sink, PlaybackPlan};
use macro_schema::{load_macro, parse_macro_json, validate, MacroFile};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::command;

#[derive(Debug, Default)]
pub struct PlaybackState {
    cancel: Arc<AtomicBool>,
    active: Arc<AtomicBool>,
    status: Arc<Mutex<String>>,
}

impl PlaybackState {
    fn set_status(&self, status: impl Into<String>) {
        *self.status.lock().unwrap_or_else(|err| err.into_inner()) = status.into();
    }

    fn get_status(&self) -> String {
        self.status
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .clone()
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MacroInfo {
    pub name: String,
    pub duration: i64,
    pub event_count: usize,
    pub input_count: usize,
    pub last_event_at: i64,
    pub has_end_marker: bool,
    pub warnings: Vec<String>,
}

impl MacroInfo {
    fn from_file(file: &MacroFile) -> Result<Self, String> {
        let report = validate(file).map_err(|err| err.to_string())?;
        Ok(Self {
            name: file.name.clone(),
            duration: file.duration,
            event_count: report.event_count,
            input_count: report.input_count,
            last_event_at: report.last_event_at,
            has_end_marker: report.has_end_marker,
            warnings: report.warnings,
        })
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: &'static str,
    pub session_type: String,
    pub backend: String,
}

#[command]
pub fn app_info() -> AppInfo {
    let session_type = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into());
    let backend = if std::env::var_os("DISPLAY").is_some() {
        "X11 XTEST (x11rb)".to_owned()
    } else {
        "No X11 DISPLAY — X11 backend unavailable (Wayland support planned)".to_owned()
    };
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        session_type,
        backend,
    }
}

#[command]
pub fn validate_macro_text(text: String) -> Result<MacroInfo, String> {
    let file = parse_macro_json(&text).map_err(|err| err.to_string())?;
    MacroInfo::from_file(&file)
}

#[command]
pub fn load_macro_file(path: String) -> Result<MacroInfo, String> {
    let file = load_macro(&path).map_err(|err| err.to_string())?;
    MacroInfo::from_file(&file)
}

#[command]
pub fn playback_status(state: tauri::State<'_, PlaybackState>) -> String {
    state.get_status()
}

#[command]
pub fn stop_playback(state: tauri::State<'_, PlaybackState>) {
    state.cancel.store(true, Ordering::Relaxed);
}

#[command]
pub fn start_playback(path: String, state: tauri::State<'_, PlaybackState>) -> Result<(), String> {
    if state.active.swap(true, Ordering::AcqRel) {
        return Err("Playback is already running".into());
    }
    state.cancel.store(false, Ordering::Release);
    state.set_status("Loading macro...");

    let cancel = Arc::clone(&state.cancel);
    let active = Arc::clone(&state.active);
    let status = Arc::clone(&state.status);

    tauri::async_runtime::spawn_blocking(move || {
        let set_status = |msg: &str| {
            *status.lock().unwrap_or_else(|err| err.into_inner()) = msg.to_owned();
        };
        let finish = || active.store(false, Ordering::Release);

        let file = match load_macro(&path) {
            Ok(file) => file,
            Err(err) => {
                set_status(&format!("Load failed: {err}"));
                finish();
                return;
            }
        };
        let plan = match PlaybackPlan::from_macro(&file) {
            Ok(plan) => plan,
            Err(err) => {
                set_status(&format!("Invalid macro: {err}"));
                finish();
                return;
            }
        };
        let mut sink = match X11Sink::connect() {
            Ok(sink) => sink,
            Err(err) => {
                set_status(&format!("X11 backend unavailable: {err}"));
                finish();
                return;
            }
        };

        set_status(&format!("Playing: {}", plan.name));
        match replay(&plan, &mut sink, &cancel) {
            Ok(()) => set_status("Playback finished"),
            Err(macro_engine::EngineError::Cancelled) => set_status("Playback stopped"),
            Err(err) => set_status(&format!("Playback error: {err}")),
        }
        finish();
    });

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macro_info_reports_windows_sample() {
        let json = r#"{"Name":"Demo","Duration":2,"Events":[
            {"At":0,"Kind":100,"Code":65,"Down":true},
            {"At":100,"Kind":100,"Code":65,"Down":false},
            {"At":2000,"Kind":8,"Code":0,"Down":true}
        ]}"#;
        let info = validate_macro_text(json.to_owned()).unwrap();
        assert_eq!(info.name, "Demo");
        assert_eq!(info.input_count, 2);
        assert_eq!(info.event_count, 3);
        assert!(info.has_end_marker);
    }
}
