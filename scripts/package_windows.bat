@echo off
chcp 65001 >nul
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0package_windows.ps1" %*
exit /b %ERRORLEVEL%
