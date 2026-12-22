@echo off
chcp 65001 >nul
title Compilar MonitorTelefono Nativo (Rust + egui)
cd /d "%~dp0"

set "PATH=%USERPROFILE%\.cargo\bin;C:\msys64\ucrt64\bin;%PATH%"

taskkill /F /IM "Phone task manager.exe" >nul 2>&1
taskkill /F /IM MonitorTelefono.exe >nul 2>&1
taskkill /F /IM MonitorTelefono_Rust.exe >nul 2>&1

cargo +stable-x86_64-pc-windows-gnu build --release
if errorlevel 1 (
    echo [ERROR] Fallo la compilacion de Rust.
    exit /b 1
)

if not exist ".\dist" mkdir ".\dist"
if not exist "..\releases" mkdir "..\releases"
copy /Y ".\target\release\MonitorTelefono_Rust.exe" ".\dist\Phone task manager.exe" >nul
copy /Y ".\target\release\MonitorTelefono_Rust.exe" "..\releases\Phone task manager.exe" >nul
echo Compilacion exitosa en ".\dist\Phone task manager.exe" y "..\releases\Phone task manager.exe"
