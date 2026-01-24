@echo off
REM AURORA Spot Nexus - One-command startup (double-click to run)
REM This wrapper calls START.ps1 with PowerShell execution policy bypass

echo.
echo ========================================
echo   AURORA Spot Nexus - Launcher
echo ========================================
echo.

REM Get the directory where this script is located
set "SCRIPT_DIR=%~dp0"

REM Check if START.ps1 exists
if not exist "%SCRIPT_DIR%START.ps1" (
    echo ERROR: START.ps1 not found in %SCRIPT_DIR%
    pause
    exit /b 1
)

REM Run PowerShell with execution policy bypass
REM Default mode is "dry" (safe testing)
powershell.exe -ExecutionPolicy Bypass -File "%SCRIPT_DIR%START.ps1" -Mode dry

REM Keep window open if there was an error
if errorlevel 1 (
    echo.
    echo Script exited with error. Press any key to close...
    pause >nul
)
