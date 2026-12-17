@echo off
title ReVIved logs
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Send-Logs.ps1"
pause
