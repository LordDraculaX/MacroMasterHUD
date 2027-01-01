# Macro Master HUD

A lightweight, portable desktop utility for **recording and replaying macros** and for **auto clicking** with configurable global hotkeys and multi-input targets.

Two native implementations share one Windows-compatible macro JSON format:

| Platform | Implementation | Status |
| --- | --- | --- |
| **Windows** | PowerShell 5.1 + WPF (`MacroMasterHUD.ps1` / `MacroMasterHUD.exe`) | Original, stable |
| **Linux** | Rust + Tauri v2, vanilla HTML/CSS/JS (`linux/`) | Companion, feature parity |

[**Download for Windows (portable ZIP)**](https://github.com/LordDraculaX/MacroMasterHUD/releases/latest/download/MacroMasterHUD-Portable-x64.zip) · [Latest release](https://github.com/LordDraculaX/MacroMasterHUD/releases/latest) · [Linux build instructions](linux/README.md)

> The Windows download link points to the portable ZIP attached to the latest GitHub Release.

## Features

- **Macro Recorder:** record keyboard keys, mouse buttons, wheel, and pointer movement; replay with loop count / infinite / one-pass, speed `0.2x..3.0x`, and pause/abort hotkeys.
- **Macro library:** save, rename, delete, and replay recorded macros in Windows-compatible JSON.
- **Auto Clicker:** click with multiple keyboard and mouse targets, simultaneously or in sequence; CPS 1–100, Turbo (1 ms), timer or unlimited duration.
- **Global hotkeys:** configurable combos such as `CTRL+ALT+F6`; F9 pauses/resumes playback; abort/stop stays available as an emergency key.
- **Live visualizer:** on-screen keyboard and mouse highlight active/held inputs; Dark and Light themes.
- **Low memory footprint:** no Electron or bundled browser on Linux; native WebView via Tauri plus a Rust state machine.

## Quick start

### Windows — download, verify, extract, and run

Download the ZIP and checksum sidecar from the latest release, then run this in PowerShell to verify, extract, and launch the app:

```powershell
$repo = 'LordDraculaX/MacroMasterHUD'
$base = "https://github.com/$repo/releases/latest/download"
$zipName = 'MacroMasterHUD-Portable-x64.zip'
$zipPath = Join-Path $env:TEMP $zipName
$hashPath = "$zipPath.sha256.txt"
$installPath = Join-Path $env:LOCALAPPDATA 'Programs\MacroMasterHUD'

Invoke-WebRequest "$base/$zipName" -OutFile $zipPath
Invoke-WebRequest "$base/$zipName.sha256.txt" -OutFile $hashPath
$expected = ((Get-Content -LiteralPath $hashPath -Raw).Trim() -split '\s+')[0].ToLowerInvariant()
$actual = (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
if ($actual -ne $expected) { throw 'SHA-256 mismatch. Delete the download and do not run it.' }

New-Item -ItemType Directory -Path $installPath -Force | Out-Null
Expand-Archive -LiteralPath $zipPath -DestinationPath $installPath -Force
Start-Process (Join-Path $installPath 'MacroMasterHUD.exe')
```

You can also extract manually and double-click `MacroMasterHUD.exe`. To automate an elevated target app, close the normal app and run `Run Macro Master HUD as Administrator.cmd`, then approve the UAC prompt. Full Windows usage and compatibility notes: [`docs/WINDOWS.md`](docs/WINDOWS.md).

### Linux (Arch / Ubuntu / Fedora)

Rust + Tauri v2 app; no Node.js or bundler required.

```bash
# Arch: system dependencies
sudo pacman -S --needed webkit2gtk-4.1 gtk3 libayatana-appindicator librsvg

# Build and run from this repository
cd linux
cargo test --workspace
cargo run            # or: cargo build --release
```

For full Wayland + X11 input capture and injection, grant `input` group access once and log out/in:

```bash
sudo usermod -aG input $USER
```

See [`linux/README.md`](linux/README.md) for the full setup, backends (`evdev` capture, `uinput` injection, X11 fallbacks), config paths, and security notes. macOS is not supported.

## Repository layout

```text
.
├── MacroMasterHUD.ps1 / .exe / .ico   Windows app + launcher assets (kept at root)
├── Run Macro Master HUD*.cmd/.ps1     Windows launchers (rely on files beside them)
├── SHA256SUMS.txt                     Checksums for root Windows release files
├── README.txt, AUDIT_REPORT.md,
│   RELEASE_GUIDE.md, RELEASE_NOTES_*  Original Windows docs (kept for hash stability)
├── linux/                             Linux Rust + Tauri companion workspace
│   ├── crates/macro-schema/           Shared Windows-compatible macro JSON schema
│   ├── crates/macro-engine/           Runtime, hotkeys, evdev/uinput/X11 backends
│   ├── src/, ui/, icons/              Tauri shell and vanilla web UI
│   └── README.md                      Linux-specific setup and caveats
├── docs/                              Cross-platform guides and architecture docs
├── .github/                           CI workflow, issue/PR templates
├── LICENSE                            MIT license for project source
├── THIRD_PARTY_NOTICES.md             Third-party components and licenses
├── CONTRIBUTING.md                    Contributor workflow and quality bar
├── SECURITY.md                        Security policy and permission guidance
└── CODE_OF_CONDUCT.md                 Community standards
```

Windows runtime files intentionally stay at the repository root: the `.cmd`/`.ps1` launchers resolve `MacroMasterHUD.exe` and `MacroMasterHUD.ps1` relative to their own directory, and `SHA256SUMS.txt` is verified against those root-relative paths. See [`docs/FOLDER_STRUCTURE.md`](docs/FOLDER_STRUCTURE.md).

## Documentation

- [`docs/WINDOWS.md`](docs/WINDOWS.md) — Windows usage, verification, elevation, compatibility
- [`linux/README.md`](linux/README.md) — Linux setup, backends, permissions, macro JSON
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — both implementations and the shared JSON contract
- [`docs/FOLDER_STRUCTURE.md`](docs/FOLDER_STRUCTURE.md) — directory map and why root files stay put
- [`docs/RELEASING.md`](docs/RELEASING.md) — Windows and Linux release/checksum workflow
- [`CONTRIBUTING.md`](CONTRIBUTING.md) · [`SECURITY.md`](SECURITY.md) · [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)

## Compatibility and security notes

Input goes to the currently focused desktop target; the app does not force focus or automate browser DOMs. Some elevated apps, exclusive/full-screen games, Raw Input software, secure desktop screens, and anti-cheat protected games may reject synthetic input. Universal compatibility cannot be guaranteed, and this project is not intended to bypass anti-cheat or security controls.

Windows releases are unsigned because the build environment has no trusted code-signing certificate; SmartScreen or antivirus may warn. Always verify SHA-256 checksums. The `input` group on Linux grants read access to hardware input devices — only enable it on a trusted personal machine. See [`SECURITY.md`](SECURITY.md) for details and vulnerability reporting.

## License

Project source is licensed under the [MIT License](LICENSE). The Windows executable is built with PS2EXE; see [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) and [`PS2EXE-LICENSE.txt`](PS2EXE-LICENSE.txt) for the separate build-tool license.
