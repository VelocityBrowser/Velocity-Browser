@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>nul
if errorlevel 1 (
 echo Rust is not installed. Install it from https://rustup.rs/ and reopen this script.
 pause
 exit /b 1
)
echo Building Velocity Browser in release mode...
cargo build --release > build.log 2>&1
set "BUILD_RESULT=%ERRORLEVEL%"
type build.log
if not "%BUILD_RESULT%"=="0" (
 echo Build failed. Check build.log and see PUBLISHING.md for prerequisites.
 pause
 exit /b 1
)
if not exist dist mkdir dist
copy /Y "target\release\velocity-browser.exe" "dist\Velocity.exe" >nul
if errorlevel 1 exit /b 1
echo Created dist\Velocity.exe
pause
