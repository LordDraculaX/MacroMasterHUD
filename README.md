# Macro Master HUD

A portable Windows desktop utility for recording and replaying macros, plus an auto clicker with configurable hotkeys and multi-input targets.

[**Download for Windows (portable ZIP)**](https://github.com/LordDraculaX/MacroMasterHUD/releases/latest/download/MacroMasterHUD-Portable-x64.zip) · [Latest release](https://github.com/LordDraculaX/MacroMasterHUD/releases/latest) · [Source code](https://github.com/LordDraculaX/MacroMasterHUD)

> The download link works after uploading the ZIP to a GitHub Release using the exact asset filename above.

## Download and run

### Windows — download, verify, extract, and run

Download the ZIP and its checksum sidecar from the latest release. Then run this in PowerShell. Replace the repository owner first:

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

You can also download the ZIP manually from the **Download for Windows** link, verify it against the `.sha256.txt` asset, extract it, and double-click `MacroMasterHUD.exe`. To automate an elevated target app, close the normal app and run `Run Macro Master HUD as Administrator.cmd`, then approve the Windows UAC prompt.

### Linux and macOS

There is no Linux or macOS build. This app uses Windows WPF and Win32 desktop input APIs, so the Windows EXE and PowerShell script do not run as native Linux/macOS apps. Do not download the Windows build for those systems.

## What it does

- Record keyboard, mouse button, wheel, and pointer movement, then replay saved macros.
- Save, rename, and replay multiple macro history entries.
- Configure global hotkeys for the active Macro Recorder or Auto Clicker mode.
- Click with multiple selected keyboard and mouse targets, simultaneously or in sequence.
- Set click speed and duration; switch between Light and Dark themes.

## Compatibility notes

Designed for Windows with Windows PowerShell 5.1 and WPF. Input goes to the currently focused desktop target; the app does not force focus or automate browser DOMs. Some elevated apps, exclusive/full-screen games, Raw Input software, secure desktop screens, and anti-cheat protected games may reject synthetic input. Universal compatibility cannot be guaranteed.

## Security and verification

The release is unsigned because the build environment did not have a trusted code-signing certificate. Windows SmartScreen or antivirus software may show a warning. The project does not disable or bypass security checks. The release includes readable PowerShell source and SHA-256 files so users can inspect the code and verify download integrity. A matching hash confirms the file was not changed in transit; it is not a malware scan or publisher signature.

## Repository contents

- `MacroMasterHUD.ps1` — readable application source.
- `MacroMasterHUD.exe` — portable x64 Windows executable.
- `MacroMasterHUD-Portable-x64.zip` — release archive (attach this file to a GitHub Release; it need not be committed to the source repository).
- `MacroMasterHUD-Portable-x64.zip.sha256.txt` — archive checksum sidecar (attach this beside the ZIP in the same Release).
- `SHA256SUMS.txt` — checksums for package files.
- `PS2EXE-LICENSE.txt` — build-tool license.
- `Run Macro Master HUD.cmd` — starts the source version.
- `Run Macro Master HUD as Administrator.cmd` — optional elevated launch.

## License

Choose and add a license for your own source before publishing if you want others to have explicit reuse rights. `PS2EXE-LICENSE.txt` applies to the build tool, not automatically to this application.
