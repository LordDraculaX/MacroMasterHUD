# Releasing

Branches: `main` holds stable releases; `dev` integrates ongoing Windows and Linux work. Merge `dev` into `main` when ready, then tag the release.

## Pre-release checklist

1. `cd linux && cargo test --workspace --locked && cargo build --release --locked` passes.
2. Windows app verified: `MacroMasterHUD.ps1` and `MacroMasterHUD.exe` launch, record/replay, auto clicker, hotkeys, save/load/rename/delete, themes.
3. Cross-platform macro JSON verified: export on one platform, import and replay on the other.
4. Docs and version strings updated (`linux/tauri.conf.json`, `Cargo.toml`, `README.md`, release notes) as needed.
5. `SHA256SUMS.txt` regenerated if any root Windows file changed:

```powershell
# From the repository root (Windows PowerShell)
$files = @(
  'MacroMasterHUD.exe', 'MacroMasterHUD.ps1', 'MacroMasterHUD.ico',
  'README.txt', 'AUDIT_REPORT.md', 'PS2EXE-LICENSE.txt',
  'Run Macro Master HUD.cmd', 'Run Macro Master HUD as Administrator.cmd',
  'Run Macro Master HUD as Administrator.ps1'
)
$files | ForEach-Object { '{0}  {1}' -f (Get-FileHash -Algorithm SHA256 $_).Hash.ToLowerInvariant(), $_ } |
  Set-Content -Encoding UTF8 SHA256SUMS.txt
```

## Windows portable release

1. Build `MacroMasterHUD.exe` from `MacroMasterHUD.ps1` with PS2EXE (keep `PS2EXE-LICENSE.txt` alongside it).
2. Assemble the portable ZIP from the root runtime files:
   `MacroMasterHUD.exe`, `MacroMasterHUD.ps1`, `MacroMasterHUD.ico`, `README.txt`, `README.md`, `LICENSE`, `PS2EXE-LICENSE.txt`, `SHA256SUMS.txt`, and the `Run Macro Master HUD*` launchers.
3. Generate `<zip>.sha256.txt` for the ZIP.
4. Attach both files to a GitHub Release.

## Linux release

1. Build: `cd linux && cargo build --release --locked` → `linux/target/release/macro-hud`.
2. Desktop integration for local installs:
   - Binary: `~/.local/share/macro-master-hud/macro-hud`
   - Launcher: `~/.local/bin/macro-hud`
   - Desktop entry: `~/.local/share/applications/macro-master-hud.desktop`
3. When replacing a running installed binary, copy to `<binary>.new` and `mv -f` into place to avoid `Text file busy`.
4. Attach a Linux binary or package to the GitHub Release if distributing Linux builds; document required system libraries (`webkit2gtk-4.1`, `gtk3`, `librsvg`) and the optional `input` group permission.

## CI

`.github/workflows/linux-ci.yml` runs `cargo test --workspace --locked` and `cargo build --locked` on pushes to `main` and `dev` and on pull requests.
