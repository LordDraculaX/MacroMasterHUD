# Publishing Macro Master HUD on GitHub

## 1. Create the repository

1. Sign in to GitHub and choose **New repository**.
2. Set the name to `MacroMasterHUD` (or update the README download links if you choose another name).
3. Choose **Public** so anyone with the link can download the release.
4. Use this already-prepared README; do not add an automatically generated README during repository creation.

## 2. Prepare a clean source folder

Put these files at the repository root: `README.md`, `MacroMasterHUD.ps1`, `MacroMasterHUD.ico`, `PS2EXE-LICENSE.txt`, `Run Macro Master HUD.cmd`, `Run Macro Master HUD as Administrator.cmd`, `Run Macro Master HUD as Administrator.ps1`, and `SHA256SUMS.txt`. Include `MacroMasterHUD.exe` if you want the binary visible in the repository; the recommended download route is the Release asset. Do not upload local logs, temporary captures, user macro history, or `%APPDATA%` settings.

## 3. Push source

From the clean folder, use GitHub's suggested commands, typically:

```powershell
git init
git add README.md MacroMasterHUD.ps1 MacroMasterHUD.ico PS2EXE-LICENSE.txt 'Run Macro Master HUD.cmd' 'Run Macro Master HUD as Administrator.cmd' 'Run Macro Master HUD as Administrator.ps1' SHA256SUMS.txt
git commit -m "Prepare Macro Master HUD v1.0"
git branch -M main
git remote add origin https://github.com/LordDraculaX/MacroMasterHUD.git
git push -u origin main
```

If Git is not installed or GitHub asks you to authenticate, install Git for Windows and sign in using Git Credential Manager. Never put a password or access token in a command or public file.

## 4. Publish downloads

1. Open the repository's **Releases** page and select **Draft a new release**.
2. Create tag `v1.0.0` and title `Macro Master HUD v1.0.0`.
3. Attach `MacroMasterHUD-Portable-x64.zip` and `MacroMasterHUD-Portable-x64.zip.sha256.txt` from the existing output folder.
4. Describe it as a portable Windows x64 build. State that it is unsigned and may receive a SmartScreen warning.
5. Publish the release. Verify that the README's latest-release link downloads the ZIP and the `.sha256.txt` file is beside it.

The README URL uses GitHub's latest-release asset path and will work only when the exact asset filename is attached to a published release. For a later release, upload the same asset filename again to the new release.

## 5. Platform availability

Publish Windows only for this build. Linux/macOS packages would need separate native implementations and tests; renaming the Windows EXE or ZIP does not make it compatible.
