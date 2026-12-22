@echo off
setlocal
cd /d "%~dp0"
title WaveRelay Enhanced
powershell.exe -NoLogo -NoProfile -File "%~dp0IniciarAudio.ps1"
if errorlevel 1 pause
