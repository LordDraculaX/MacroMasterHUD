<p align="center">
  <img src="assets/logo.svg" alt="Macro Master HUD logo" width="96">
</p>

<h1 align="center">Macro Master HUD</h1>

<p align="center">
  <strong>Record. Replay. Auto-click.</strong> A lightweight desktop utility for Windows and Linux.
</p>

<p align="center">
  <a href="https://github.com/LordDraculaX/MacroMasterHUD/actions/workflows/linux-ci.yml"><img src="https://github.com/LordDraculaX/MacroMasterHUD/actions/workflows/linux-ci.yml/badge.svg" alt="Linux Rust checks"></a>
  <a href="https://github.com/LordDraculaX/MacroMasterHUD/releases/latest"><img src="https://img.shields.io/github/v/release/LordDraculaX/MacroMasterHUD?label=release" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License MIT"></a>
  <a href="#windows"><img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&amp;logoColor=white" alt="Windows"></a>
  <a href="#linux"><img src="https://img.shields.io/badge/Linux-Wayland%20%7C%20X11-FCC624?logo=linux&amp;logoColor=black" alt="Linux"></a>
  <a href="#security"><img src="https://img.shields.io/badge/security-policy-brightgreen.svg" alt="Security policy"></a>
</p>

<p align="center">
  <img src="assets/banner.svg" alt="Macro Master HUD — Windows WPF and Linux Rust + Tauri, one shared macro format" width="920">
</p>

Two native implementations share one **Windows-compatible macro JSON** contract. The original Windows app is untouched by Linux development; both can exchange recordings freely.

| Platform | Folder | Stack | Highlights |
| --- | --- | --- | --- |
| **Windows** | [`windows/`](windows/) | PowerShell 5.1 + WPF, portable x64 `.exe` | Original app, Win32 input, UAC helper |
| **Linux** | [`linux/`](linux/) | Rust + Tauri v2, vanilla HTML/CSS/JS | Low RAM, `evdev` capture, `uinput` injection, Wayland + X11 |

**On this page:** [Features](#features) · [Releases](#releases) · [Windows](#windows) · [Linux](#linux) · [Architecture](#architecture) · [Security](#security) · [Folder structure](#folder-structure) · [Documentation](#documentation) · [Contributing](#contributing) · [License](#license)

---

## Features

<a id="features"></a>

- **Macro Recorder** — capture keyboard keys, mouse buttons, wheel, and pointer movement; replay with loop count / infinite / one-pass and speed `0.2x..3.0x`; pause (`F9`), abort, and configurable global hotkey combos (`CTRL+ALT+F6`).
- **Macro library** — save, rename, delete, and replay multiple macros in a format compatible with the Windows app.
- **Auto Clicker** — click with multiple keyboard and mouse targets simultaneously or in sequence; CPS 1–100, Turbo (1 ms), timer or unlimited duration.
- **Live visualizer** — on-screen keyboard and mouse highlight active/held inputs; Dark and Light themes.
- **Global hotkeys & safety** — Linux uses a single-instance lock and releases held keys/buttons on stop, abort, exit, or panic; abort/stop stays active even when hotkeys are disabled.
- **Low memory footprint** — no Electron or bundled browser on Linux; native WebView via Tauri + Rust engine.

## Releases

<a id="releases"></a>

| Asset | Where |
| --- | --- |
| Windows portable ZIP + `.sha256.txt` | [Latest GitHub Release](https://github.com/LordDraculaX/MacroMasterHUD/releases/latest/download/MacroMasterHUD-Portable-x64.zip) |
| Release history & notes | [Releases page](https://github.com/LordDraculaX/MacroMasterHUD/releases) |
| Source archives | [Repository tags](https://github.com/LordDraculaX/MacroMasterHUD/tags) |
| Linux | Build from source in [`linux/`](linux/README.md) (see [Linux](#linux)) |

Windows release ZIPs are **unsigned**; verify the SHA-256 sidecar from the same release before running. See [Security](#security).

## Windows

<a id="windows"></a>

Portable PowerShell 5.1 + WPF application — no installation or admin rights needed for normal use. Source: [`windows/MacroMasterHUD.ps1`](windows/MacroMasterHUD.ps1); portable executable: [`windows/MacroMasterHUD.exe`](windows/MacroMasterHUD.exe).

### Download, verify, extract, run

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

Or from a source checkout, verify and launch directly:

```powershell
cd windows
Get-Content SHA256SUMS.txt | ForEach-Object {
  $hash, $file = $_ -split '\s+', 2
  if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant() -ne $hash) {
    throw "Checksum mismatch: $file"
  }
}
.\Run Macro Master HUD.cmd
```

To automate an elevated target app, close the normal app and run `windows/Run Macro Master HUD as Administrator.cmd`, then approve the UAC prompt. Full notes: [`docs/WINDOWS.md`](docs/WINDOWS.md).

## Linux

<a id="linux"></a>

Rust + Tauri v2 companion in [`linux/`](linux/). No Node.js, no bundler, no bundled Chromium. Wayland and X11/XWayland supported.

```bash
# Arch: system dependencies
sudo pacman -S --needed webkit2gtk-4.1 gtk3 libayatana-appindicator librsvg

# Ubuntu / Debian
sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev \
  librsvg2-dev libsoup-3.0-dev libssl-dev pkg-config build-essential

# Build and run
cd linux
cargo test --workspace --locked
cargo run            # or: cargo build --release
```

For full Wayland + X11 input capture and injection, grant `input` group access once and log out/in:

```bash
sudo usermod -aG input $USER
```

The UI footer shows active `IN:` / `OUT:` backends and a one-time setup hint when permissions are missing. Configuration, macros, and diagnostics live in `~/.config/MacroMasterHUD/`. Full setup, backends (`evdev`, `uinput`, X11 fallbacks), and macro JSON details: [`linux/README.md`](linux/README.md).

## Architecture

<a id="architecture"></a>

<p align="center">
  <img src="assets/architecture.svg" alt="Windows and Linux implementations sharing one macro JSON contract" width="920">
</p>

- **`windows/`** — `MacroMasterHUD.ps1` (WPF UI + Win32 input) and PS2EXE-built `MacroMasterHUD.exe`.
- **`linux/`** — `macro-schema` (shared JSON validation), `macro-engine` (state machine, settings, hotkeys, `evdev`/`uinput`/X11 backends, single-instance lock), and a Tauri v2 + vanilla JS shell.
- **Shared contract** — `{ Name, Duration, Events }` with `At`, `Kind`, `Code`, `Down`, optional `X`/`Y`; event kinds `1..5` mouse buttons, `6` wheel, `7` move, `8` end, `100` keyboard (Windows VK).

Full design notes: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

## Security

<a id="security"></a>

<p align="center">
  <img src="assets/security.svg" alt="Least-privilege security and permissions model across Windows and Linux" width="920">
</p>

- **No root or always-on daemon.** Windows runs normally without admin; elevation is an explicit UAC launch for elevated target apps. Linux uses user-accessible `/dev/uinput` (or X11 XTEST) and optionally the `input` group for `evdev` capture — grant it only on a trusted personal machine.
- **Local only.** No telemetry, no network calls; config and macros stay under `~/.config/MacroMasterHUD/` (Linux) or the user's profile (Windows).
- **Focused target only.** Input goes to the focused desktop app; the project does not bypass anti-cheat, secure desktops, DRM, or access controls.
- **Integrity.** Verify release ZIPs against their `.sha256.txt` sidecar and repository files against `windows/SHA256SUMS.txt` (`cd windows && sha256sum -c SHA256SUMS.txt`). A hash match confirms integrity, not a malware scan or publisher signature.
- **Vulnerability reporting.** Please report security issues privately via [GitHub private vulnerability reporting](https://github.com/LordDraculaX/MacroMasterHUD/security/advisories/new), not public issues.

See [`SECURITY.md`](SECURITY.md) for supported versions, threat model, and permission details.

## Folder structure

<a id="folder-structure"></a>

```text
MacroMasterHUD/
├── assets/                      Logos, banner, architecture & security SVGs
├── windows/                     Windows app (self-contained portable set)
│   ├── MacroMasterHUD.ps1       Readable PowerShell/WPF source
│   ├── MacroMasterHUD.exe       Portable x64 executable
│   ├── MacroMasterHUD.ico       App icon
│   ├── Run Macro Master HUD*.cmd/.ps1   Standard & elevated launchers
│   ├── SHA256SUMS.txt           Checksums (run from inside windows/)
│   ├── PS2EXE-LICENSE.txt       PS2EXE build-tool license (MLPL 1.1)
│   └── README.txt, AUDIT_REPORT.md, RELEASE_GUIDE.md, RELEASE_NOTES_*
├── linux/                       Linux Rust + Tauri companion
│   ├── crates/macro-schema/     Shared Windows-compatible macro JSON
│   ├── crates/macro-engine/     Runtime, settings, hotkeys, evdev/uinput/X11
│   ├── src/, ui/, icons/        Tauri shell + vanilla HTML/CSS/JS
│   └── README.md                Linux setup and caveats
├── docs/                        Cross-platform guides and design docs
├── .github/                     Linux CI workflow, issue/PR templates
├── README.md                    This file
├── LICENSE                      MIT license for project source
├── THIRD_PARTY_NOTICES.md       Third-party licenses
├── CONTRIBUTING.md              Contributor workflow
├── SECURITY.md                  Security policy
└── CODE_OF_CONDUCT.md           Community standards
```

All Windows runtime files live together in `windows/`; the launchers use `%~dp0`/`$PSScriptRoot` and `SHA256SUMS.txt` is verified from that directory, so the portable ZIP can be assembled directly from its contents. See [`docs/FOLDER_STRUCTURE.md`](docs/FOLDER_STRUCTURE.md).

## Documentation

<a id="documentation"></a>

- [`docs/WINDOWS.md`](docs/WINDOWS.md) — Windows usage, verification, elevation, compatibility
- [`linux/README.md`](linux/README.md) — Linux setup, backends, permissions, macro JSON
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — both implementations and the shared contract
- [`docs/FOLDER_STRUCTURE.md`](docs/FOLDER_STRUCTURE.md) — directory map and release layout
- [`docs/RELEASING.md`](docs/RELEASING.md) — build, checksum, and release checklist
- [`CONTRIBUTING.md`](CONTRIBUTING.md) · [`SECURITY.md`](SECURITY.md) · [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)

## Contributing

<a id="contributing"></a>

Issues and pull requests are welcome. `main` is stable and `dev` integrates new work. Please keep the Windows app and macro JSON compatible, run `cd linux && cargo test --workspace --locked`, and follow [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).

## License

<a id="license"></a>

Project source is licensed under the [MIT License](LICENSE). Third-party components (including the PS2EXE build tool used for `windows/MacroMasterHUD.exe`) are licensed separately — see [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) and [`windows/PS2EXE-LICENSE.txt`](windows/PS2EXE-LICENSE.txt).

---

<p align="center">
  <img src="assets/logo.svg" alt="Macro Master HUD" width="48">
  &nbsp; Made for desktop automation on Windows and Linux &nbsp;
  <a href="#windows">Windows</a> · <a href="#linux">Linux</a> · <a href="#security">Security</a> · <a href="#releases">Releases</a>
</p>
