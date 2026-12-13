@echo off
if "%~1"=="" if exist "%~dp0Launch ZonX.exe" (
    start "" "%~dp0Launch ZonX.exe" -SeriesX
    exit /b
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\launch.ps1" %*
pause
