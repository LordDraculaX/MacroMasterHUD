//! Tauri application layer: bridges the lightweight web UI to `macro-schema`
//! and `macro-engine` without putting any GUI toolkit code in the engine.

pub mod commands;

use commands::AppState;
use tauri::{generate_handler, Builder, Wry};

pub fn build_app() -> Builder<Wry> {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(AppState::new())
        .invoke_handler(generate_handler![
            commands::app_info,
            commands::backend_diagnostics,
            commands::snapshot,
            commands::update_settings,
            commands::set_mode,
            commands::start_recording,
            commands::stop_recording,
            commands::start_playback,
            commands::toggle_pause,
            commands::stop_action,
            commands::save_macro,
            commands::list_history,
            commands::rename_macro,
            commands::delete_macro,
            commands::toggle_target,
            commands::start_clicker,
            commands::reset_settings,
            commands::validate_macro_text,
            commands::load_macro_file,
            commands::pick_macro_file,
            commands::quit_app,
        ])
}
