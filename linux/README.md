# Macro Master HUD — Linux companion

A lightweight Linux-side companion for the Windows [Macro Master HUD](../README.md), written in Rust with a Tauri v2 GUI. It reads the exact macro JSON written by `MacroMasterHUD.ps1`, validates it against the same rules, and replays it through X11 XTEST.

The Windows WPF app remains the primary client; this workspace does not modify it.

## Layout

```
linux/
  Cargo.toml                  # Tauri app + Rust workspace
  src/commands.rs             # Tauri commands (validate, load, play, stop)
  ui/                         # Vanilla HTML/CSS/JS frontend (no bundler, no npm dependencies)
  crates/macro-schema/        # Macro JSON types + validator matching Import-MacroRecord
  crates/macro-engine/        # Timed playback scheduler + X11 XTEST backend
  tauri.conf.json
```

## Requirements (Linux)

- Rust toolchain (`rustc`, `cargo`) and `pkg-config`
- WebKitGTK / Tauri v2 system libraries:
  ```bash
  sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
                   librsvg2-dev libsoup-3.0-dev libssl-dev build-essential
  ```
  (`libayatana-appindicator3-dev` is only needed if the tray-icon feature is enabled later.)
- For playback: an X11 display (`DISPLAY` set). On Wayland sessions, XWayland may work for XTEST input, but native Wayland synthetic input and global hotkeys are not supported yet.

## Build and run

```bash
cd linux
cargo test --workspace          # headless validation + scheduler tests
cargo build --release           # release binary at linux/target/release/macro-hud
./target/release/macro-hud      # launch the Tauri GUI
```

## Macro format compatibility

Rust reads and writes the same PascalCase JSON as Windows:

```json
{
  "Name": "Demo",
  "Duration": 3,
  "Events": [
    { "At": 0, "Kind": 7, "Code": 0, "Down": true, "X": 320, "Y": 240 },
    { "At": 50, "Kind": 100, "Code": 65, "Down": true },
    { "At": 2000, "Kind": 8, "Code": 0, "Down": true }
  ]
}
```

`Kind`: 1–5 mouse buttons, 6 wheel delta, 7 pointer move (`X`, `Y`), 8 end marker, 100 keyboard virtual key (`Code` 1–255). `At` is milliseconds. Optional `SchemaVersion` is ignored by Windows 1.0.

## Roadmap

- [x] Shared macro schema + validator (Windows-compatible JSON)
- [x] Tauri GUI with file browser, validator, and X11 playback
- [ ] Global hotkeys (X11 passive grabs) and clicker mode
- [ ] Macro recording on Linux + save/load library
- [ ] uinput / Wayland backend and tray icon
