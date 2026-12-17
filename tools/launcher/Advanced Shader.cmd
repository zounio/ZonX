@echo off
setlocal
title ZonX 1.3.1 - Advanced Shader
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\shader-math.ps1" -Change
if errorlevel 1 pause
