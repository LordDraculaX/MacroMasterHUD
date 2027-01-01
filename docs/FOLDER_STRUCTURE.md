# Folder structure

The repository is split into two self-contained platform folders — `windows/` and `linux/` — plus shared documentation, assets, and CI under the root.

## Directory map

```text
MacroMasterHUD/
├── .github/
│   ├── ISSUE_TEMPLATE/          Bug report and feature request templates
│   ├── PULL_REQUEST_TEMPLATE.md
│   └── workflows/linux-ci.yml   Linux cargo test + build (main, dev, PRs)
├── assets/                      Logos, banner, architecture & security SVGs
│   ├── logo.svg                 Project mark
│   ├── banner.svg               README header graphic
│   ├── architecture.svg         Two implementations + shared JSON contract
│   └── security.svg             Least-privilege / permissions diagram
├── docs/                        Cross-platform documentation
│   ├── FOLDER_STRUCTURE.md      This file
│   ├── WINDOWS.md               Windows usage, verification, elevation
│   ├── ARCHITECTURE.md          Implementations and shared JSON contract
│   └── RELEASING.md             Build, checksum, and release checklist
├── windows/                     Self-contained Windows portable app
│   ├── MacroMasterHUD.ps1       Windows application source (PowerShell/WPF)
│   ├── MacroMasterHUD.exe       Portable x64 Windows executable
│   ├── MacroMasterHUD.ico       Windows icon
│   ├── Run Macro Master HUD.cmd                     Launch source version
│   ├── Run Macro Master HUD as Administrator.cmd    Launch elevated
│   ├── Run Macro Master HUD as Administrator.ps1    UAC helper
│   ├── SHA256SUMS.txt           Hashes for all files in windows/
│   ├── PS2EXE-LICENSE.txt       PS2EXE build-tool license (MLPL 1.1)
│   └── README.txt, AUDIT_REPORT.md, RELEASE_GUIDE.md, RELEASE_NOTES_v1.0.0.md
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
├── README.md                    Cross-platform project hub
├── LICENSE                      MIT license for project source
├── THIRD_PARTY_NOTICES.md       Third-party components and licenses
├── CONTRIBUTING.md              Contributor workflow and quality bar
├── SECURITY.md                  Security policy and permission guidance
└── CODE_OF_CONDUCT.md           Community standards
```

## Why `windows/` is self-contained

All Windows runtime files move together, preserving relative paths:

- `windows/Run Macro Master HUD.cmd` calls `powershell.exe -File "%~dp0MacroMasterHUD.ps1"`.
- `windows/Run Macro Master HUD as Administrator.ps1` resolves `MacroMasterHUD.exe` and `MacroMasterHUD.ps1` via `$PSScriptRoot`.

Checksums in `windows/SHA256SUMS.txt` are relative to `windows/`, so verify from inside that folder:

```bash
cd windows && sha256sum -c SHA256SUMS.txt
```

The Windows portable ZIP is assembled directly from the contents of `windows/` (plus root `README.md`, `LICENSE`, and `THIRD_PARTY_NOTICES.md` if desired), so no paths need rewriting. Legacy Windows docs stay beside the binaries they describe and remain covered by `SHA256SUMS.txt`.
