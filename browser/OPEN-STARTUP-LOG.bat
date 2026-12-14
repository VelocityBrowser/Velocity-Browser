@echo off
if exist "%LOCALAPPDATA%\VelocityBrowser\startup.log" (
 notepad "%LOCALAPPDATA%\VelocityBrowser\startup.log"
) else (
 echo No startup log yet. Open Velocity.exe first.
 pause
)
