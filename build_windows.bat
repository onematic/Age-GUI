@echo off
REM build_windows.bat
REM Wrapper simple para usuarios que prefieren cmd.exe
REM Requiere PowerShell

powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0build_windows.ps1"
if errorlevel 1 exit /b 1
