MACRO MASTER HUD v1.0 — PORTABLE WINDOWS APP

START THE APP
1. Double-click MacroMasterHUD.exe.
2. Use the top mode buttons to switch between Macro Recorder and Auto Clicker.
3. To run automation against an elevated target app, close the normal instance and use "Run Macro Master HUD as Administrator.cmd"; Windows will ask for UAC approval.

This folder is portable. It does not install a service or add a startup task. The PowerShell source is included so the executable can be inspected. User settings and macro JSON are stored under %APPDATA%\MacroMasterHUD.

TRUST AND ANTIVIRUS
This executable is not Authenticode-signed because no code-signing certificate was available in the build environment. Windows may show an unknown-publisher or SmartScreen warning, and antivirus products can still flag unsigned files. The package does not hide, disable, or bypass security checks. Compare file hashes with SHA256SUMS.txt if you need to verify that files have not changed. A hash verifies integrity; it does not certify that a file is safe or remove a warning.

FEATURES AND COMPATIBILITY
- Auto Clicker sends selected keyboard and mouse inputs to the active desktop at the chosen CPS. The click target is the current pointer position; move the pointer after pressing Start. Stop ends the loop. A set timer stops it automatically.
- No spam targets are preselected when the app opens; select the desired keys or mouse buttons in place. Unselected targets follow the active theme; selected targets are yellow. Their state changes in the same panel without opening another panel.
- Simultaneous mode presses all selected inputs in one cycle. In Sequence mode, it advances in the order you selected the targets, one target per cycle. Turbo uses a 1 ms timer interval.
- Rebind a hotkey by focusing its field and pressing a key, or click a key on the virtual keyboard. Rebound labels and key highlights update together and settings persist locally.
- Macro Recorder captures external keyboard presses/releases, mouse buttons, wheel and pointer movement. Play replays the captured sequence to the active desktop. The Run button gives 5 seconds to switch to the target app; the playback hotkey starts immediately in the active app. Save Current writes a JSON macro under %APPDATA%\MacroMasterHUD\Macros and loads it on restart.
- Compatibility: input is sent through the Windows desktop input stream to the currently focused target. It works with many launchers, desktop apps, and browser pages that accept standard Windows input; it does not automate browser DOMs or force window focus.
- The HUD and target need matching integrity levels for Windows to accept injected input. Some games read device-level Raw Input, use exclusive/full-screen paths, or apply anti-cheat protections. Secure desktop prompts also block ordinary desktop automation. Universal compatibility cannot be guaranteed.
- Only the selected mode's hotkeys are registered. Minimizing to the taskbar keeps the app running. Windows may refuse a key already registered by another app; the buttons remain available.
- The top Reset button restores default settings and hotkeys, clears selected click targets, and returns to Dark mode. Saved macro history is preserved.
- No sample macros are created. Rename on a saved macro updates its displayed name and the name stored in its JSON file.
- Set the Macro Recorder timer by entering hours, minutes, and seconds then pressing Set, or select No Limit. Loop Infinite repeats until stopped or the selected time limit expires; Loop Count plays the entered number of passes. Timer Reset clears only elapsed time and does not stop the current recording or playback.
- Macro playback preserves the full recorded interval, including quiet time after the last input. Older saved macros use their saved duration to restore that quiet ending.
- Light mode uses black text throughout the UI; Dark mode restores light text. Theme is saved with the hotkey settings.

SOURCE AND BUILD
MacroMasterHUD.ps1 is the readable application source. MacroMasterHUD.ico is the embedded application icon. PS2EXE-LICENSE.txt contains the license for the build tool used to package the PowerShell app. The normal .cmd launcher starts the source with Windows PowerShell 5.1; the administrator launcher prefers the packaged EXE.
