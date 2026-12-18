@echo off
rem Starless B1 - Windows PowerShell wrapper (works with Restricted execution policy).
rem Usage: tools\b1\b1.cmd <setup^|build^|start^|stop^|restart^|status^|create-account^|help> [options]
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0starless-b1.ps1" %*
exit /b %ERRORLEVEL%
