//! Tauri application layer: bridges the lightweight web UI to `macro-schema`
//! and `macro-engine` without putting any GUI toolkit code in the engine.

pub mod commands;

use commands::AppState;
use tauri::{generate_handler, Builder, Emitter, Manager, Wry};

pub fn build_app() -> Builder<Wry> {
    // Always release held keys/buttons even on a panic.
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        commands::emergency_release();
        previous_hook(info);
    }));

    let state = AppState::new().unwrap_or_else(|err| {
        eprintln!("Macro Master HUD could not start: {err}");
        std::process::exit(1);
    });

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(state)
        .setup(|app| {
            let handle = app.handle().clone();
            let runtime = handle.state::<AppState>().runtime.clone();
            runtime.on_change(move || {
                let snap = handle.state::<AppState>().runtime.snapshot();
                let _ = handle.emit("state-changed", snap);
            });
            Ok(())
        })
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
