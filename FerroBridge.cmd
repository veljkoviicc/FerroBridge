@echo off
rem FerroBridge one-click launcher - starts the offline Ferrite server and the
rem Rust New Engine client under Intel SDE. Found, researched and documented by Vortex Systems.
rem Extra arguments are passed to FerroBridge.ps1, e.g.:  FerroBridge.cmd -GameDir D:\RustStaging -SdeExe C:\sde\sde.exe
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0FerroBridge.ps1" %*
echo.
pause
