@echo off
chcp 65001 >nul
title Compilar MonitorTelefono Turbo (C# .NET 9)
cd /d "%~dp0"

set "DOTNET_BIN=dotnet"
if exist "%LOCALAPPDATA%\dotnet_sdk_9\dotnet.exe" set "DOTNET_BIN=%LOCALAPPDATA%\dotnet_sdk_9\dotnet.exe"

"%DOTNET_BIN%" publish -c Release -r win-x64 -o ".\dist"
if errorlevel 1 (
    echo [ERROR] Fallo la compilacion.
    pause
    exit /b 1
)
echo Compilacion exitosa en .\dist\MonitorTelefono_Turbo.exe
pause
