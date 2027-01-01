# Contributing to Macro Master HUD

Thanks for helping improve Macro Master HUD. This project maintains two native implementations — Windows (PowerShell/WPF) and Linux (Rust/Tauri) — that share one macro JSON contract. Contributions to either platform are welcome.

## Ground rules

- **Do not break the Windows app.** `windows/MacroMasterHUD.ps1`, `windows/MacroMasterHUD.exe`, `windows/MacroMasterHUD.ico`, the `windows/Run Macro Master HUD*` launchers, and `windows/SHA256SUMS.txt` must stay together as a self-contained set; regenerate checksums when any of them changes.
- **Keep the macro JSON contract compatible.** Event kinds `1..5` (mouse buttons), `6` (wheel), `7` (move), `8` (end), `100` (keyboard, Windows VK), and PascalCase fields (`Name`, `Duration`, `Events`, `At`, `Kind`, `Code`, `Down`, `X`, `Y`) are shared with Windows 1.0. Windows ignores unknown fields; Linux accepts both camelCase and legacy Windows setting keys.
- **No elevated or covert behavior by default.** Global input capture/injection is an explicit user feature; never add persistence, anti-cheat evasion, credential capture, or silent privilege escalation.
- **Keep Linux low-RAM.** Prefer Rust and vanilla HTML/CSS/JS; do not introduce Node.js bundlers or Electron.

## Branches and workflow

- `main` — stable release branch; always usable.
- `dev` — integration branch for new work; CI runs on both.

```bash
git checkout dev
git pull origin dev
git checkout -b feature/my-change
# ... edit, test, document ...
git push origin feature/my-change
# open a pull request against dev
```

For urgent documentation-only fixes, target `main` directly. Merge `dev` into `main` for releases.

## Development setup

### Windows

- Windows PowerShell 5.1 (ships with Windows), WPF/.NET Framework.
- Run `windows/Run Macro Master HUD.cmd` to launch the script directly, or open `windows/MacroMasterHUD.ps1` in VS Code / PowerShell ISE.
- If rebuilding `windows/MacroMasterHUD.exe` with PS2EXE, regenerate `windows/SHA256SUMS.txt` and keep `windows/PS2EXE-LICENSE.txt` with the distribution.

### Linux

- Rust (stable, via `rustup`), `pkg-config`, and Tauri v2 system libraries:

```bash
# Arch
sudo pacman -S --needed webkit2gtk-4.1 gtk3 libayatana-appindicator librsvg

# Ubuntu / Debian
sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev \
  librsvg2-dev libsoup-3.0-dev libssl-dev pkg-config build-essential
```

```bash
cd linux
cargo test --workspace --locked
cargo build --locked
cargo run
```

For evdev capture + uinput injection on Wayland, `sudo usermod -aG input $USER` then log out/in (see `linux/README.md`).

## Tests and checks

- Linux: `cargo test --workspace --locked` must pass with no new warnings in changed crates. CI (`.github/workflows/linux-ci.yml`) runs tests and a build on `main` and `dev`.
- Windows: verify both Macro Recorder and Auto Clicker tabs, hotkeys, save/load/rename/delete of macros, and Light/Dark themes.
- Cross-platform: export a macro on one OS and import it on the other; check that keys, buttons, wheel, and pointer moves replay correctly.

## Pull request checklist

- [ ] Targets `dev` (or `main` for doc-only fixes) and describes the user-visible change.
- [ ] Windows files untouched, or checksums/launchers updated consistently if intentionally changed.
- [ ] Linux tests and build pass (`cargo test --workspace --locked`, `cargo build --locked`).
- [ ] Settings/hotkeys/macros remain compatible with existing saved files.
- [ ] Documentation updated (`README.md`, `linux/README.md`, or `docs/`) when behavior or setup changes.
- [ ] No secrets, personal config, or generated binaries added to the commit.

## Reporting bugs and requesting features

Use the GitHub issue templates in `.github/ISSUE_TEMPLATE/`. Include your OS/session type (Windows version or Linux + Wayland/X11), app version, active backends from the Linux footer, and steps to reproduce. For security issues, follow [`SECURITY.md`](SECURITY.md) instead of opening a public issue.

## Code of conduct

By participating you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).

## License

Contributions are licensed under the [MIT License](LICENSE) unless you state otherwise; third-party code must carry compatible licenses and be listed in [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
