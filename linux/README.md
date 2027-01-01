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
- **evdev + uinput** for global capture and injection on Wayland/X11, with **x11rb + XTEST** and X11 grabs as fallbacks
- **`libc::poll`** and **`flock`** for low-overhead device polling and single-instance safety

## Linux support / caveats

- **Input injection backend:** prefers **uinput** (`/dev/uinput`) when accessible — works on both Wayland and X11 (keys/buttons/wheel/absolute pointer). If uinput is not accessible it falls back to **X11 XTEST**.
- **Input capture backend:** prefers **evdev** (`/dev/input/event*`) when readable — works on Wayland and X11 with real kernel events and no X11 grabs. If evdev is not readable it falls back to X11 grabs + pointer polling.
- **Permissions (one-time, recommended for Wayland):**
  ```bash
  sudo usermod -aG input $USER
  # then log out and log back in
  ```
  Security note: the `input` group can read input devices; only do this on a trusted personal machine. On many systemd/logind desktops `/dev/uinput` is already granted to the active seat user via uaccess, while `/dev/input/event*` still needs the `input` group.
- **X11 / XWayland:** fully supported, including the no-permission fallback path.
- **Native Wayland:** evdev capture + uinput injection work once the `input` group permission is active. Without it, injection may still work via uaccess but capture falls back to X11/XWayland.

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

## More documentation

- [Root README](../README.md) — cross-platform overview and quick start
- [Architecture](../docs/ARCHITECTURE.md) — shared macro JSON contract and backend design
- [Security policy](../SECURITY.md) — permissions, threat model, vulnerability reporting
- [Contributing](../CONTRIBUTING.md) — workflow and quality bar
