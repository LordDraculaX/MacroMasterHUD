# Architecture

Macro Master HUD has two independent native implementations that share one data contract. Neither implementation calls into the other, and Linux development never modifies the Windows app.

## Shared macro JSON contract

Macros are plain JSON files with PascalCase fields:

```json
{
  "Name": "Demo",
  "Duration": 12,
  "Events": [
    {"At": 0, "Kind": 100, "Code": 65, "Down": true},
    {"At": 120, "Kind": 100, "Code": 65, "Down": false},
    {"At": 1200, "Kind": 7, "Code": 0, "Down": true, "X": 400, "Y": 300},
    {"At": 1200, "Kind": 8, "Code": 0, "Down": false}
  ]
}
```

| Field | Meaning |
| --- | --- |
| `At` | Milliseconds since recording start |
| `Kind` | `1..5` mouse buttons, `6` wheel, `7` move, `8` end marker, `100` keyboard |
| `Code` | Windows virtual key (for `Kind = 100`), wheel delta sign (wheel), or `0` |
| `Down` | Press vs release |
| `X`, `Y` | Screen-pixel pointer position for `Kind = 7` |

`linux/crates/macro-schema` validates this contract (including the 1,000,000-event ceiling) and reads/writes the same layout as `Import-MacroRecord` / `Export-MacroRecord` in `windows/MacroMasterHUD.ps1`. Windows ignores unknown fields; Linux also tolerates camelCase and legacy Windows-style setting keys.

## Windows implementation (`windows/`)

- `windows/MacroMasterHUD.ps1` — single-file PowerShell 5.1 + WPF application: UI XAML, state machine, Win32 `SendInput` / pointer APIs, global hotkey handling, settings and macro storage.
- `windows/MacroMasterHUD.exe` — portable x64 wrapper generated with PS2EXE (see `windows/PS2EXE-LICENSE.txt`).
- Launchers in `windows/` resolve the script/executable via `%~dp0` / `$PSScriptRoot`; `windows/SHA256SUMS.txt` is verified from that directory.

## Linux implementation (`linux/`)

Low-RAM Rust workspace with a Tauri v2 shell and vanilla HTML/CSS/JS UI (no Node bundler, no bundled Chromium):

- **`macro-schema`** — platform-neutral macro JSON types, parser, validator.
- **`macro-engine`** — all application logic, independent of the GUI:
  - `runtime.rs` — state machine for Macro Recorder / Auto Clicker, precise in-memory replay timestamps, timer/loop/speed, held-input release on stop/panic, `on_change` listeners.
  - `state.rs` — settings (camelCase JSON with legacy Windows aliases), hotkey combo parsing (`CTRL+ALT+F6`), snapshots.
  - `config.rs` — settings, macro history, and diagnostics under `~/.config/MacroMasterHUD/`.
  - `backend.rs` — `AnySink` selection and capability detection (`uinput_writable`, `evdev_devices`, `x11_display`, `in_input_group`).
  - `evdev.rs` — **capture** via `/dev/input/event*` + `libc::poll`: keys, buttons, wheel, relative/absolute motion, kernel-event timestamps, exact hotkey matching.
  - `uinput.rs` — **injection** via `/dev/uinput`: virtual keyboard/mouse with `EV_KEY`, `EV_REL` wheel, `EV_ABS` X/Y (`0..65535`), screen-pixel ↔ absolute scaling.
  - `hotkeys.rs` — `InputMonitor` dispatcher (evdev first, X11 fallback) and X11 grabs/pointer-poll monitor.
  - `x11.rs` — X11 XTEST injection sink plus screen/pointer queries and VK→keysym mapping.
  - `lock.rs` — single-instance `flock` so two windows never fight over global input.
- **`src/`** — Tauri v2 commands, `AppState`, panic hook for emergency input release, `state-changed` event emission.
- **`ui/`** — static HTML/CSS/JS mirroring the Windows control layout; normalizes camelCase/legacy settings and renders defensively.

### Backend selection

| Role | Preferred | Fallback |
| --- | --- | --- |
| Capture / hotkeys | `evdev` (`/dev/input/event*`, Wayland + X11, real timestamps) | X11 grabs + pointer polling (X11/XWayland) |
| Injection | `uinput` (`/dev/uinput`, Wayland + X11, absolute pointer) | X11 XTEST |

The UI footer reports the active `IN:` and `OUT:` backends and shows a one-time setup hint when `input` group membership is needed. See [`linux/README.md`](../linux/README.md).

## Design principles

- **Windows parity:** same modes, controls, hotkeys, settings concepts, and macro JSON.
- **Least privilege:** no root; optional `input` group for full Wayland support.
- **Safety:** single instance, emergency release of held keys/buttons, abort/stop always active even when global hotkeys are disabled.
- **Low memory:** native WebView + Rust engine, static assets bundled into the binary.
