//! Tauri application layer: bridges the lightweight web UI to `macro-schema`
//! and `macro-engine` without putting any GUI toolkit code in the engine.

pub mod commands;

use commands::PlaybackState;
use tauri::{generate_handler, Builder, Wry};

pub fn build_app() -> Builder<Wry> {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(PlaybackState::default())
        .invoke_handler(generate_handler![
            commands::app_info,
            commands::validate_macro_text,
            commands::load_macro_file,
            commands::start_playback,
            commands::stop_playback,
            commands::playback_status
        ])
}
