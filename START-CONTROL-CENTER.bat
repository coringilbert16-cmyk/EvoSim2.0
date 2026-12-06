@echo off
setlocal
cd /d "%~dp0"
title EvoSim2.0 - Start Control Center
echo.
echo  EvoSim2.0 Control Center
echo  -----------------------
echo.
powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\start-control-center.ps1"
if errorlevel 1 (
  echo.
  echo Setup did not finish. Read the message above, then run this file again.
  pause
)
