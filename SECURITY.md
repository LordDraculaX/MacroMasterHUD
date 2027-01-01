# Security Policy

## Supported versions

| Version / branch | Supported |
| --- | --- |
| `main` (latest release) | Yes |
| `dev` (active development) | Best effort |
| Older tagged releases | No |

## What this tool does — and does not do

Macro Master HUD is a local desktop automation utility. By design it can:

- observe global keyboard/mouse input to record macros and trigger hotkeys;
- synthesize keyboard, mouse button, wheel, and pointer events via Windows Win32 APIs, Linux `uinput`, or X11 XTEST;
- run settings and macros from the user's config directory, and optionally launch elevated on Windows by explicit user action.

It is **not** designed to bypass anti-cheat, secure desktops, DRM, application sandboxing, or access controls. Synthetic input may be rejected by games or protected apps; that is expected. Do not use this tool to automate systems you do not own or lack permission to automate.

## Reporting a vulnerability

Please **do not** open a public issue for a suspected vulnerability.

1. Use GitHub's **Report a vulnerability** (private vulnerability reporting) on this repository: `https://github.com/LordDraculaX/MacroMasterHUD/security/advisories/new`.
2. If private reporting is unavailable, contact the maintainer privately via GitHub before disclosing details publicly.
3. Include affected platform/version, impact, reproduction steps, and any suggested mitigation.

We will acknowledge reports within 7 days where possible, investigate, and coordinate a fix and disclosure timeline with you. Please allow reasonable time for a patch before public disclosure.

## Permissions and least privilege

### Windows

- The standard app does not require administrator rights.
- `windows/Run Macro Master HUD as Administrator.cmd` / `.ps1` explicitly requests UAC elevation only when automating elevated target apps. The `.exe` is unsigned; verify the SHA-256 checksum before running.
- Do not run downloaded scripts or executables from untrusted sources. `windows/MacroMasterHUD.ps1` is readable source and can be audited before execution.

### Linux

- **No root required.** Input injection prefers `/dev/uinput` (often granted to the active seat user via logind `uaccess`) and falls back to X11 XTEST.
- **Optional `input` group** (`sudo usermod -aG input $USER`, then log out/in) enables `evdev` capture on Wayland and X11. This grants read access to hardware input devices, so enable it only on a trusted personal machine. The UI shows a one-time setup hint when evdev/uinput are blocked.
- The app uses a single-instance `flock` so two windows do not compete for global hotkeys, and releases held keys/buttons on stop, abort, exit, or panic.
- Disable global hotkeys in Settings (abort/stop remains active as an emergency key) if other applications need those combinations.
- Config, macros, and diagnostics live in `~/.config/MacroMasterHUD/`; no data is sent over the network.

## Downloads and integrity

Windows release ZIPs are **unsigned** (the build environment has no trusted code-signing certificate). Windows SmartScreen or antivirus software may warn. A SHA-256 match confirms the file was not altered in transit; it is **not** a malware scan or a publisher signature.

Always verify downloads:

- Compare the ZIP against its `.sha256.txt` sidecar from the same GitHub Release, or
- Verify repository Windows files against `windows/SHA256SUMS.txt` (run `cd windows && sha256sum -c SHA256SUMS.txt`).

## Dependency and supply-chain notes

- Linux dependencies are pinned in `linux/Cargo.lock`; CI builds with `--locked`.
- Windows `.exe` is produced with PS2EXE; see [`windows/PS2EXE-LICENSE.txt`](windows/PS2EXE-LICENSE.txt) and [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
- Report suspected dependency or build-supply-chain issues through the same private channel.
