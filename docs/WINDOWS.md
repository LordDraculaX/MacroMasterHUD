# Windows usage

The Windows implementation lives in [`windows/`](../windows/) as a portable PowerShell 5.1 + WPF desktop app. `MacroMasterHUD.ps1` is the readable source; `MacroMasterHUD.exe` is the portable x64 wrapper built with PS2EXE. Neither requires installation or administrator rights for normal use.

## Download and verify

Download `MacroMasterHUD-Portable-x64.zip` and its `.sha256.txt` sidecar from the [latest GitHub Release](https://github.com/LordDraculaX/MacroMasterHUD/releases/latest), then verify and extract in PowerShell:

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

If you have the repository files, verify them from inside `windows/` (where `SHA256SUMS.txt` lives):

```powershell
cd windows
Get-Content SHA256SUMS.txt | ForEach-Object {
  $hash, $file = $_ -split '\s+', 2
  if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant() -ne $hash) {
    throw "Checksum mismatch: $file"
  }
}
```

Or on Linux: `cd windows && sha256sum -c SHA256SUMS.txt`.

## Launching

- **Portable executable:** double-click `windows/MacroMasterHUD.exe`.
- **Readable source:** run `windows/Run Macro Master HUD.cmd` (uses `%~dp0MacroMasterHUD.ps1`).
- **Elevated target apps:** close the normal app first, then run `windows/Run Macro Master HUD as Administrator.cmd` and approve the UAC prompt. Only use elevation when the target application requires it.

## Features

- **Macro Recorder:** record keyboard keys, mouse buttons, wheel, and pointer movement; save/rename/delete/replay macros; loop count, infinite or one-pass; speed `0.2x..3.0x`; pause (`F9`), abort, and configurable hotkeys.
- **Auto Clicker:** select multiple keyboard and mouse targets, click simultaneously or in sequence, set CPS 1–100, Turbo (1 ms), and timer or unlimited duration.
- **UI:** Light/Dark themes, on-screen keyboard and mouse visualizer.

## Compatibility

Designed for Windows with Windows PowerShell 5.1 and WPF. Input goes to the currently focused desktop target; the app does not force focus or automate browser DOMs. Some elevated apps, exclusive/full-screen games, Raw Input software, secure desktop screens, and anti-cheat protected games may reject synthetic input. Universal compatibility cannot be guaranteed.

## Signing and checksums

The release is unsigned because the build environment has no trusted code-signing certificate; Windows SmartScreen or antivirus software may show a warning. A matching SHA-256 hash confirms the file was not altered in transit; it is not a malware scan or publisher signature. Review [`SECURITY.md`](../SECURITY.md) and [`windows/PS2EXE-LICENSE.txt`](../windows/PS2EXE-LICENSE.txt).

Legacy Windows notes remain in `windows/` (`README.txt`, `AUDIT_REPORT.md`, `RELEASE_GUIDE.md`, `RELEASE_NOTES_v1.0.0.md`) beside the files they describe and covered by `windows/SHA256SUMS.txt`. They are preserved verbatim from v1.0 (their path references predate the `windows/` folder); for the current layout and build steps use [`docs/RELEASING.md`](RELEASING.md) and [`docs/FOLDER_STRUCTURE.md`](FOLDER_STRUCTURE.md).
