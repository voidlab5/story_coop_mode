@echo off
rem Publishes the newest ReVIved release zip beside this file to GitHub, after you confirm. See Publish-Release.ps1.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0Publish-Release.ps1"
echo.
pause
