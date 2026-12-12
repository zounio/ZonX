@echo off
if "%~1"=="" if exist "%~dp0Launch Larp.exe" (
    start "" "%~dp0Launch Larp.exe"
    exit /b
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\launch.ps1" %*
pause
