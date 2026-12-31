//! Tauri commands exposed to the web UI.

use macro_engine::config;
use macro_engine::hotkeys::InputMonitor;
use macro_engine::lock::InstanceLock;
use macro_engine::runtime::Runtime;
use std::sync::OnceLock;
use macro_engine::state::{ClickOrder, LoopMode, Mode, Snapshot, Target};
use macro_schema::{load_macro, parse_macro_json, validate};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{command, State};

static ACTIVE_RUNTIME: OnceLock<Runtime> = OnceLock::new();

/// Called from the panic hook to release any held keys/buttons before aborting.
pub fn emergency_release() {
    if let Some(rt) = ACTIVE_RUNTIME.get() {
        rt.emergency_release();
    }
}

pub struct AppState {
    pub runtime: Runtime,
    monitor: Mutex<Option<InputMonitor>>,
    _lock: Option<InstanceLock>,
}

impl AppState {
    /// Returns `Err` if another instance is already running.
    pub fn new() -> Result<Self, String> {
        let runtime = Runtime::new();
        let _lock = Some(InstanceLock::acquire().map_err(|e| e.to_string())?);
        let _ = ACTIVE_RUNTIME.set(runtime.clone());
        let monitor = InputMonitor::start(runtime.clone()).ok();
        Ok(Self {
            runtime,
            monitor: Mutex::new(monitor),
            _lock,
        })
    }

    pub fn refresh_monitor(&self) {
        if let Ok(guard) = self.monitor.lock() {
            if let Some(monitor) = guard.as_ref() {
                monitor.refresh();
            }
        }
    }

    pub fn monitor_backend(&self) -> &'static str {
        self.monitor
            .lock()
            .ok()
            .and_then(|guard| guard.as_ref().map(|m| m.backend_name()))
            .unwrap_or("none")
    }
}

impl Drop for AppState {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.monitor.lock() {
            if let Some(mut monitor) = guard.take() {
                monitor.stop();
            }
        }
        self.runtime.emergency_release();
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: &'static str,
    pub session_type: String,
    pub backend: String,
    pub capture_backend: String,
    pub config_dir: String,
}

#[command]
pub fn app_info(state: State<'_, AppState>) -> AppInfo {
    let session_type = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into());
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        session_type,
        backend: macro_engine::backend::backend_status(),
        capture_backend: state.monitor_backend().to_owned(),
        config_dir: config::config_dir().to_string_lossy().into_owned(),
    }
}

#[command]
pub fn backend_diagnostics() -> macro_engine::backend::Capabilities {
    macro_engine::backend::capabilities()
}

#[command]
pub fn snapshot(state: State<'_, AppState>) -> Snapshot {
    state.runtime.snapshot()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    pub record_key: String,
    pub playback_key: String,
    pub abort_key: String,
    pub start_key: String,
    pub stop_key: String,
    pub theme: String,
    pub duration: i64,
    pub loop_mode: String,
    pub loop_count: usize,
    pub speed: f64,
    pub record_mouse_movement: bool,
    pub record_clicks_scrolls: bool,
    pub record_keyboard: bool,
    pub cps: u32,
    pub turbo: bool,
    pub clicker_duration: i64,
    pub click_order: String,
    pub hotkeys_enabled: bool,
}

fn parse_loop_mode(value: &str) -> LoopMode {
    match value {
        "count" => LoopMode::Count,
        "onePass" | "onepass" => LoopMode::OnePass,
        _ => LoopMode::Infinite,
    }
}

fn parse_click_order(value: &str) -> ClickOrder {
    match value {
        "inSequence" | "sequence" => ClickOrder::InSequence,
        _ => ClickOrder::Simultaneous,
    }
}

#[command]
pub fn update_settings(state: State<'_, AppState>, patch: SettingsPatch) -> Result<Snapshot, String> {
    let mut settings = state.runtime.snapshot().settings;
    settings.record_key = patch.record_key;
    settings.playback_key = patch.playback_key;
    settings.abort_key = patch.abort_key;
    settings.start_key = patch.start_key;
    settings.stop_key = patch.stop_key;
    settings.theme = patch.theme;
    settings.duration = patch.duration.max(0);
    settings.loop_mode = parse_loop_mode(&patch.loop_mode);
    settings.loop_count = patch.loop_count.clamp(1, 99_999);
    settings.speed = patch.speed.clamp(0.2, 3.0);
    settings.record_mouse_movement = patch.record_mouse_movement;
    settings.record_clicks_scrolls = patch.record_clicks_scrolls;
    settings.record_keyboard = patch.record_keyboard;
    settings.cps = patch.cps.clamp(1, 100);
    settings.turbo = patch.turbo;
    settings.clicker_duration = patch.clicker_duration.max(0);
    settings.click_order = parse_click_order(&patch.click_order);
    settings.hotkeys_enabled = patch.hotkeys_enabled;
    state.runtime.update_settings(settings).map_err(|e| e.to_string())?;
    state.refresh_monitor();
    Ok(state.runtime.snapshot())
}

#[command]
pub fn set_mode(state: State<'_, AppState>, mode: String) -> Result<Snapshot, String> {
    let mode = match mode.as_str() {
        "clicker" => Mode::Clicker,
        _ => Mode::Macro,
    };
    state.runtime.set_mode(mode).map_err(|e| e.to_string())?;
    state.refresh_monitor();
    Ok(state.runtime.snapshot())
}

#[command]
pub fn start_recording(state: State<'_, AppState>) -> Result<Snapshot, String> {
    state.runtime.start_recording().map_err(|e| e.to_string())?;
    state.refresh_monitor();
    Ok(state.runtime.snapshot())
}

#[command]
pub fn stop_recording(state: State<'_, AppState>) -> Result<Snapshot, String> {
    state.runtime.stop_recording().map_err(|e| e.to_string())?;
    state.refresh_monitor();
    Ok(state.runtime.snapshot())
}

#[command]
pub fn start_playback(state: State<'_, AppState>, path: Option<String>) -> Result<Snapshot, String> {
    state.runtime.start_playback(path).map_err(|e| e.to_string())?;
    Ok(state.runtime.snapshot())
}

#[command]
pub fn toggle_pause(state: State<'_, AppState>) -> Result<Snapshot, String> {
    state.runtime.toggle_pause().map_err(|e| e.to_string())?;
    Ok(state.runtime.snapshot())
}

#[command]
pub fn stop_action(state: State<'_, AppState>) -> Result<Snapshot, String> {
    state.runtime.stop();
    Ok(state.runtime.snapshot())
}

#[command]
pub fn save_macro(state: State<'_, AppState>, name: String) -> Result<String, String> {
    let path = state.runtime.save_current_macro(&name).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

#[command]
pub fn list_history(state: State<'_, AppState>) -> Vec<macro_engine::state::HistoryEntry> {
    state.runtime.refresh_history();
    state.runtime.snapshot().history
}

#[command]
pub fn rename_macro(state: State<'_, AppState>, path: String, name: String) -> Result<(), String> {
    state.runtime.rename_macro(&path, &name).map_err(|e| e.to_string())
}

#[command]
pub fn delete_macro(state: State<'_, AppState>, path: String) -> Result<(), String> {
    state.runtime.delete_macro(&path).map_err(|e| e.to_string())
}

#[command]
pub fn toggle_target(state: State<'_, AppState>, target_type: String, value: u16) -> Result<Snapshot, String> {
    let target = match target_type.as_str() {
        "mouse" => Target::Mouse(value),
        _ => Target::Key(value as u8),
    };
    state.runtime.toggle_target(target).map_err(|e| e.to_string())?;
    Ok(state.runtime.snapshot())
}

#[command]
pub fn start_clicker(state: State<'_, AppState>) -> Result<Snapshot, String> {
    state.runtime.start_clicker().map_err(|e| e.to_string())?;
    Ok(state.runtime.snapshot())
}

#[command]
pub fn reset_settings(state: State<'_, AppState>) -> Result<Snapshot, String> {
    state.runtime.reset().map_err(|e| e.to_string())?;
    state.refresh_monitor();
    Ok(state.runtime.snapshot())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationReportDto {
    pub name: String,
    pub event_count: usize,
    pub input_count: usize,
    pub last_event_at: i64,
    pub has_end_marker: bool,
    pub warnings: Vec<String>,
}

#[command]
pub fn validate_macro_text(text: String) -> Result<ValidationReportDto, String> {
    let file = parse_macro_json(&text).map_err(|e| e.to_string())?;
    let report = validate(&file).map_err(|e| e.to_string())?;
    Ok(ValidationReportDto {
        name: file.name,
        event_count: report.event_count,
        input_count: report.input_count,
        last_event_at: report.last_event_at,
        has_end_marker: report.has_end_marker,
        warnings: report.warnings,
    })
}

#[command]
pub fn load_macro_file(path: String) -> Result<macro_schema::MacroFile, String> {
    load_macro(&path).map_err(|e| e.to_string())
}

#[command]
pub fn pick_macro_file(app: tauri::AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().add_filter("Macro JSON", &["json"]).pick_file(move |file| {
        let _ = tx.send(file.map(|f| f.to_string()));
    });
    rx.recv().map_err(|e| e.to_string())
}

#[command]
pub fn quit_app(app: tauri::AppHandle, state: State<'_, AppState>) {
    state.runtime.stop();
    app.exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modes() {
        assert_eq!(parse_loop_mode("count"), LoopMode::Count);
        assert_eq!(parse_click_order("inSequence"), ClickOrder::InSequence);
    }
}
