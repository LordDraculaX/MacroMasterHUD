// Prevents an extra console window on Windows builds; harmless on Linux.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    macro_hud::build_app()
        .run(tauri::generate_context!())
        .expect("error while running Macro Master HUD");
}
