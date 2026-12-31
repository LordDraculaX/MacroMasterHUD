# Macro Master HUD — Linux companion (Rust + Tauri)

This folder is the Linux-side companion to the Windows PowerShell/WPF app in the repo root. It does **not** modify the Windows app.

It now matches the Windows feature model (same macro JSON contract, same mode/timer/hotkey concepts) with a Linux-native, low-overhead Rust implementation.

## What it does

- **Macro Recorder tab**
  - Timer ring + `HH:MM:SS` elapsed / duration (or no limit)
  - Record / Play-Stop / Pause / Force Stop
  - Loop infinite / loop count, speed `0.2x..3.0x`
  - Capture toggles: mouse movement, clicks/scrolls, keyboard
  - Save current recording to `~/.config/MacroMasterHUD/Macros/` (Windows-compatible JSON)
  - History list with Run / Rename / Delete
  - Custom hotkeys (Record / Playback / Abort) + Pause (`F9`)
  - Virtual keyboard + mouse visualizer (highlights active/held input)
- **Auto Clicker tab**
  - Start/Stop, CPS 1–100, Turbo (1 ms)
  - Duration timer or unlimited
  - Custom start/stop hotkeys
  - Simultaneous or In-Sequence target order
  - Multi-key + mouse targets (left/right/middle/scroll/M4/M5)
- **Persistence**
  - Settings saved to `~/.config/MacroMasterHUD/settings.json`
  - Diagnostics appended to `~/.config/MacroMasterHUD/diagnostics.log`

## Stack

- **Rust** for the engine and state machine
- **Tauri v2** for a native WebView window (no Electron, no bundled Chromium)
- **Vanilla HTML/CSS/JS** for the UI (no Node bundler required)
- **x11rb + XTEST** for playback/click injection on X11

## Linux support / caveats

- **X11 / XWayland:** supported for global hotkeys and input injection (this is the target for feature parity).
- **Native Wayland:** global key grabs and synthetic input are restricted by design. On a Wayland session with XWayland (`DISPLAY` present) this can still work for X11/XWayland apps; native Wayland apps may require a future uinput/portal backend. The app reports the detected session/backend in the footer.
- Recording/visualization uses X11 key grabs + pointer polling (no root needed). It is best-effort and intended for X11/XWayland sessions.

## System dependencies (Arch)

```bash
sudo pacman -S --needed webkit2gtk-4.1 gtk3 libayatana-appindicator librsvg
```

You also need Rust (`rustup`) and X11 libraries (normally present).

## Run (dev)

```bash
cd linux
cargo run
```

## Build

```bash
cd linux
cargo build --release
# binary: target/release/macro-hud
```

## Tests

```bash
cd linux
cargo test --workspace
```

## Macro JSON format (cross-platform)

The Linux app reads/writes the same schema as Windows:

```json
{
  "Name": "Demo",
  "Duration": 12,
  "Events": [
    {"At": 0, "Kind": 100, "Code": 65, "Down": true},
    {"At": 120, "Kind": 100, "Code": 65, "Down": false},
    {"At": 1200, "Kind": 8, "Code": 0, "Down": true}
  ]
}
```

Event kinds: `1..5` mouse buttons, `6` wheel, `7` move (`X`,`Y`), `8` end marker, `100` keyboard (`Code` = Windows VK).

## Notes

- The old `devUrl` localhost issue is fixed: debug builds load the static UI directly from `linux/ui/`.
- No Windows files were changed.
