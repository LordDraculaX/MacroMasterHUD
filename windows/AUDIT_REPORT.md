# Macro Master HUD v1.0 — Code Audit

## Scope and inventory

Audited the complete project workspace. Runtime files are `MacroMasterHUD.ps1`, the launcher command file, and the README. The two SVG files are UI design references. `work/Test-MacroMasterHUD.ps1` is the repeatable QA harness. The remaining files under `work/` are historical stdout/stderr captures from previous launches; they are not imported or executed by the app.

Workspace files:

- `outputs/MacroMasterHUD/MacroMasterHUD.ps1` — WPF application, state machine, input recording/playback, clicker, persistence, themes, and native helper.
- `outputs/MacroMasterHUD/Run Macro Master HUD.cmd` — launches Windows PowerShell with `-NoProfile -STA -ExecutionPolicy Bypass`.
- `outputs/MacroMasterHUD/Run Macro Master HUD as Administrator.cmd` and its `.ps1` helper — optional UAC-elevated launch for targets running at a higher integrity level.
- `outputs/MacroMasterHUD/README.txt` — operator instructions and compatibility scope.
- `outputs/macro-master-hud.svg`, `outputs/macro-master-hud-autoclicker.svg` — design references only.
- `work/Test-MacroMasterHUD.ps1` — parser, WPF, macro file, loop, persistence, and timer ring checks.
- `work/hud-capture-err.log`, `work/hud-capture-out.log`, `work/hud-err.log`, `work/hud-err2.log`, `work/hud-err3.log`, `work/hud-final-err.log`, `work/hud-final-out.log`, `work/hud-final2-err.log`, `work/hud-final2-out.log`, `work/hud-out.log`, `work/hud-out2.log`, `work/hud-out3.log`, `work/hud-real-err.log`, `work/hud-real-out.log`, `work/hud-release-err.log`, `work/hud-release-out.log`, `work/hud-run-err.log`, `work/hud-run-final-err.log`, `work/hud-run-final-out.log`, `work/hud-run-out.log`, `work/hud-theme-err.log`, `work/hud-theme-out.log`, `work/hud-theme2-err.log`, `work/hud-theme2-out.log` — historical launch captures, not runtime dependencies.

## Root causes found

### High severity

- The PowerShell source had been saved without a UTF-8 BOM. Windows PowerShell 5.1 interpreted non-ASCII UI characters using the legacy system code page and reported parser failures. The source now has a UTF-8 BOM and parses cleanly in Windows PowerShell 5.1.
- Saved-history playback depended on closure state and could resolve the most recent recording instead of the selected row. History rows now pass their own JSON path to a top-level loader, validate that file, and set the playback event array and source explicitly. Starting another history row first stops and releases the prior playback.
- XAML `Click` attributes referred to handlers that were not compiled code-behind methods. Those attributes were removed; the controls are wired in PowerShell after XAML loading.
- Run/Record buttons had separate state logic from their hotkeys. They now share the same toggle functions, including paused-state and cross-mode transitions.
- The app could close while leaving playback or clicker timers/hooks active. Closing now stops active work and releases held inputs before unregistering hooks and hotkeys.
- Multiple app instances could each install global hooks, causing one key to trigger more than once and creating hotkey registration conflicts. A per-session named mutex now rejects a second instance and is released on normal close.

### Medium severity

- Manual duration, persisted No Limit, and the displayed fields could disagree. Startup now restores the actual saved duration to the segmented editor; No Limit persists as zero and clears the segment fields. The ring is empty at zero elapsed and in No Limit mode, draws timed progress, and completes at the configured limit.
- Macro filenames used a timestamp with insufficient uniqueness and could overwrite another save. New names include milliseconds and a random suffix; JSON writes use a temporary file and replace the destination.
- Older macro files without a terminal event stopped at their last input, losing the quiet tail. Import now adds a terminal marker using the saved duration. Import also rejects invalid event fields, unsupported event kinds, invalid key codes, and unordered timelines with actionable errors.
- Rename relied on `Microsoft.VisualBasic.Interaction`, unavailable in some Windows PowerShell installations. It now uses a native WPF dialog.
- SendInput and cursor failures were not surfaced. The app now checks SendInput counts and reports one clear status plus diagnostics for rejected input.
- The CPS text box could be edited without changing the slider value. Losing focus now validates and applies the entered CPS.
- Recorder virtual-key redraws restored light-colored keys in Dark mode. Redraw now uses the active theme while preserving green/red hotkey markers.
- Clicker sequence mode read selected targets from a HashSet, whose enumeration order is not a public guarantee. It now keeps a separate ordered selection list so sequence mode follows the selected order.
- Rename and Run buttons did not have equal widths; both use the same width.
- Reset and timer reset omitted some visible progress/state updates; they now clear the timer ring and keep duration labels coherent.

### Low severity and maintenance

- Removed dead native declarations and duplicate helper logic found during review.
- Replaced empty catches with logged errors, visible feedback, or an explicit `Trace` fallback for diagnostic logging failure.
- Added startup checks for Windows, Windows PowerShell 5.1+, and STA mode so unsupported launch conditions fail with instructions instead of an opaque WPF error.
- Updated README claims for the five-second Run-button target-switch delay and removed the implication that history rows are sample data.
- Removed the `GAMING MOUSE` caption. Idle input polling now runs only when native hooks fail, and the mouse hook fast-path skips idle movement work; movement events are posted only while mouse movement recording is enabled.

## Code inventory

PowerShell functions in the runtime script:

`ConvertTo-Brush`, `Write-AppDiagnostic`, `Write-JsonAtomically`, `New-MacroFilePath`, `Import-MacroRecord`, `Set-Mode`, `Set-NoLimit`, `Set-ManualDuration`, `Update-LoopControls`, `Get-PlaybackRepeatTarget`, `Get-LoopAction`, `Update-TimerRing`, `Start-SavedMacroPlayback`, `Show-RenameMacroDialog`, `Rename-SavedMacroFromRow`, `Remove-SavedMacroFromRow`, `Add-SavedMacro`, `Save-CurrentMacro`, `Update-ClickRate`, `Get-VirtualKeyCode`, `Register-GlobalHotkeys`, `Invoke-TargetDown`, `Invoke-TargetUp`, `Test-LastInputSend`, `Invoke-TargetPulse`, `Invoke-ClickCycle`, `Start-ClickerRun`, `Stop-ClickerRun`, `Adjust-Cps`, `Toggle-Selected`, `Add-KeyboardLayout`, `Normalize-Hotkey`, `Get-KeyLabel`, `Start-MacroRecording`, `Update-RecordingCount`, `Toggle-MacroRecord`, `Stop-MacroRecording`, `Invoke-MacroEvent`, `Stop-MacroPlayback`, `Start-MacroPlayback`, `Toggle-MacroPlayback`, `Toggle-MacroPause`, `Advance-MacroPlayback`, `Invoke-GlobalHotkey`, `Handle-ObservedInput`, `Handle-ObservedMove`, `Poll-DesktopInput`, `Capture-Hotkey`, `Apply-VisualKey`, `Get-KeyText`, `Set-KeyTextColor`, `Reset-RecorderInputHighlight`, `Show-RecorderInput`, `Update-RecorderBindings`, `Update-ClickerBindings`, `Set-Theme`, `Reset-AppState`, and `Save-HotkeySettings`.

Event wiring covers mode/theme/minimize/close/reset buttons; recorder record/play/pause/force-stop; saved-row run/rename/delete; timer/manual-duration and loop controls; clicker CPS, target selection, start/stop, and sequence mode; hotkey text capture; WPF startup/load/state/closing; and dispatcher timers for recorder duration, playback, clicker, input polling, and visual highlight clearing.

Global hotkeys are registered only for the active mode. IDs 201/202/203 map to configured Macro Record/Playback/Abort keys; 204 is F9 Pause/Resume. IDs 101/102 map to configured Auto Clicker Start/Stop keys. They use `RegisterHotKey` with no-repeat and fall back to the app's low-level input hook when registration conflicts. Rebinding temporarily unregisters them.

External dependencies are Windows, Windows PowerShell 5.1+, WPF assemblies (`PresentationFramework`, `PresentationCore`, `WindowsBase`), and built-in .NET APIs. Native desktop input uses `user32.dll` (`SetWindowsHookEx`, `SendInput`, `RegisterHotKey`, cursor/key-state calls). There are no NuGet modules, network calls, credentials, or external services. User settings and macro JSON are stored in `%APPDATA%\MacroMasterHUD`.

## Verification

Command run:

```powershell
powershell.exe -NoProfile -STA -ExecutionPolicy Bypass -File .\work\Test-MacroMasterHUD.ps1
```

Result: **all 92 checks passed**. Checks cover Windows PowerShell parsing (including the optional UAC launcher), XAML parse and WPF tree construction, named-control references, no unresolved XAML click handlers, no empty catch blocks, native helper compilation, timer-ring states, all three recorder capture checkboxes (on and off behavior), simultaneous and sequential clicker dry-runs (including selection order), mouse target selection and all six mappings, CPS intervals at 1/10/100 and Turbo plus +/- controls, empty clicker selection, infinite/count/one-pass loop decisions, existing saved macro chronology and end markers, distinct history records, collision-resistant paths, JSON round-trip, legacy quiet-tail recovery, and malformed timeline rejection.


Five-pass debug sequence:

1. PowerShell 5.1 parse, WPF XAML parse/build, control-name references, and source guard checks.
2. Elevated launcher parse and mocked launch from a path containing spaces; the UAC prompt was not invoked.
3. Macro and clicker global-hotkey routing, mode isolation, duplicate-binding behavior, and debounce.
4. CPS intervals and +/- controls, clicker start guards, selected mouse targets, simultaneous/sequential cycles, and all target mappings.
5. Full 92-check suite rerun, including saved macro validation and persistence dry-runs.
The harness inspects the actual macro files under the current user's `%APPDATA%\MacroMasterHUD\Macros` directory without changing them. It does not send keyboard/mouse events to a third-party foreground application. That live target test is intentionally not automated because SendInput would perform real actions in whichever app had focus; behavior can also differ for elevated apps, games, secure desktop, raw-input software, and anti-cheat protected processes.

## Manual test checklist

1. Launch with `Run Macro Master HUD.cmd`; confirm no startup parser/XAML error and the saved theme, hotkeys, timer setting, and histories load.
2. In Macro Recorder, record two different short sequences, save both, run each history row, and confirm each replays its own distinct input sequence. Rename one and restart to confirm the new name persists.
3. Test configured Record, Playback, Abort, and F9 Pause keys while the app is minimized. Rebind each to another key and repeat. Keep the target app at the same or lower elevation and verify it accepts synthetic input.
4. Test No Limit and a short manual duration. Confirm no-limit shows infinity and leaves the ring empty; timed recording/playback fills the blue ring and stops at its configured limit; Reset clears elapsed time and ring progress.
5. Test Loop Infinite, Loop Count (2+), and one pass. Stop manually and confirm held keys/buttons are released.
6. In Auto Clicker, select multiple keyboard/mouse inputs, test Simultaneous and In Sequence, change CPS, test Turbo and a short duration, then rebind Start/Stop. Confirm switching modes disables the other mode's hotkeys.
7. Switch Light/Dark repeatedly and confirm readable text, theme-correct unselected keys, and preserved green/red hotkey markers. Close while idle and while an automation is active; confirm hooks/timers stop.
## Windows release package

`MacroMasterHUD.exe` is a portable x64, STA, no-console build with embedded version metadata and icon. It was launched locally and reported a responsive main window. The distributed ZIP includes the PowerShell source, README, launcher scripts, icon, and build-tool license, plus SHA-256 checksums for the included files. The EXE is unsigned: the build environment had no usable code-signing certificate, so Windows may still show an unknown-publisher or SmartScreen warning. No antivirus bypass or obfuscation was applied.
