@echo off
set "APP=%~dp0artifacts\deck-preview\DeskControl.Desktop.exe"
if not exist "%APP%" (
  echo Please run build.ps1 first.
  pause
  exit /b 1
)
start "" "%APP%"
