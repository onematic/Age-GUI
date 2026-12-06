@echo off
REM build_windows_installer.bat
REM Wrapper para el script de instalador

powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0build_windows_installer.ps1"
if errorlevel 1 exit /b 1
