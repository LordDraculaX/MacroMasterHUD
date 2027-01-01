# Folder structure

## Directory map

```text
MacroMasterHUD/
├── .github/
│   ├── ISSUE_TEMPLATE/          Bug report and feature request templates
│   ├── PULL_REQUEST_TEMPLATE.md
│   └── workflows/linux-ci.yml   Linux cargo test + build (main, dev, PRs)
├── docs/                        Cross-platform documentation
│   ├── FOLDER_STRUCTURE.md      This file
│   ├── WINDOWS.md               Windows usage, verification, elevation
│   ├── ARCHITECTURE.md          Implementations and shared JSON contract
│   └── RELEASING.md             Build, checksum, and release checklist
├── linux/                       Linux Rust + Tauri companion
│   ├── Cargo.toml / Cargo.lock  Workspace manifest and locked dependency graph
│   ├── crates/
│   │   ├── macro-schema/        Windows-compatible macro JSON schema + validation
│   │   └── macro-engine/        State machine, settings, hotkeys, backends
│   │       └── src/
│   │           ├── runtime.rs   Recording/playback/clicker state machine
│   │           ├── state.rs     Settings, hotkey combos, snapshots
│   │           ├── config.rs    Settings/history/diagnostics persistence
│   │           ├── backend.rs   AnySink, capability detection
│   │           ├── evdev.rs     /dev/input/event* capture (Wayland + X11)
│   │           ├── uinput.rs    /dev/uinput injection (Wayland + X11)
│   │           ├── hotkeys.rs   InputMonitor dispatcher + X11 fallback
│   │           ├── x11.rs       X11 XTEST sink + screen/pointer queries
│   │           └── lock.rs      Single-instance flock
│   ├── src/                     Tauri shell and command bridge
│   ├── ui/                      Vanilla HTML/CSS/JS UI (bundled, no Node)
│   ├── icons/                   App icon
│   ├── tauri.conf.json          Tauri v2 bundle configuration
│   ├── build.rs                 Tauri build script
│   ├── capabilities/            Tauri permissions
│   └── README.md                Linux setup, backends, permissions
├── MacroMasterHUD.ps1           Windows application source (PowerShell/WPF)
├── MacroMasterHUD.exe           Portable x64 Windows executable
├── MacroMasterHUD.ico           Windows icon
├── Run Macro Master HUD.cmd                     Launch source version
├── Run Macro Master HUD as Administrator.cmd    Launch elevated
├── Run Macro Master HUD as Administrator.ps1    UAC helper
├── SHA256SUMS.txt               Hashes for root Windows files
├── PS2EXE-LICENSE.txt           PS2EXE build-tool license (MLPL 1.1)
├── README.txt, AUDIT_REPORT.md, RELEASE_GUIDE.md, RELEASE_NOTES_v1.0.0.md
│                                Original Windows docs
├── README.md                    Cross-platform project hub
├── LICENSE                      MIT license for project source
├── THIRD_PARTY_NOTICES.md       Third-party components and licenses
├── CONTRIBUTING.md              Contribution workflow
├── SECURITY.md                  Security policy and permission guidance
└── CODE_OF_CONDUCT.md           Community standards
```

## Why Windows runtime files stay at the root

The Windows launchers resolve their targets relative to their own location:

- `Run Macro Master HUD.cmd` calls `powershell.exe -File "%~dp0MacroMasterHUD.ps1"`.
- `Run Macro Master HUD as Administrator.ps1` looks for `MacroMasterHUD.exe` and `MacroMasterHUD.ps1` via `$PSScriptRoot`.

Moving those files into `windows/` would break the launchers, the portable ZIP layout, and existing `SHA256SUMS.txt` verification paths. Keeping them at the root preserves Windows behavior byte-for-byte while new cross-platform organization lives in `docs/`, `.github/`, and `linux/`.

Root legacy Windows docs (`README.txt`, `AUDIT_REPORT.md`, `RELEASE_GUIDE.md`, `RELEASE_NOTES_v1.0.0.md`) also remain in place because `SHA256SUMS.txt` covers them. New documentation is placed under `docs/` and linked from the root `README.md`.
