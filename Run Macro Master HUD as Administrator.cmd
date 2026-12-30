@echo off
setlocal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Run Macro Master HUD as Administrator.ps1"
if errorlevel 1 pause