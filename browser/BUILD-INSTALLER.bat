@echo off
cd /d "%~dp0"
set /p "VELOCITY_RELEASE_REPO=GitHub repository (owner/name; blank for local testing only): "
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0BUILD-INSTALLER.ps1"
if errorlevel 1 echo Installer build failed. Read the error above.
pause
