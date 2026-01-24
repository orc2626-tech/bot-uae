@echo off
REM ============================================================
REM AURORA Spot Nexus - One-command startup (double-click to run)
REM ============================================================
REM This wrapper tries PowerShell first, falls back to RUN.bat
REM ============================================================

echo.
echo ============================================================
echo   AURORA Spot Nexus - Launcher
echo ============================================================
echo.

REM Get the directory where this script is located
set "SCRIPT_DIR=%~dp0"

REM Try PowerShell first (more features)
if exist "%SCRIPT_DIR%START.ps1" (
    echo Trying PowerShell launcher...
    powershell.exe -ExecutionPolicy Bypass -File "%SCRIPT_DIR%START.ps1" -Mode dry
    if not errorlevel 1 goto :eof
    echo.
    echo PowerShell failed. Trying batch fallback...
    echo.
)

REM Fallback to RUN.bat (simpler, more compatible)
if exist "%SCRIPT_DIR%RUN.bat" (
    call "%SCRIPT_DIR%RUN.bat"
    goto :eof
)

REM Neither found
echo ERROR: Neither START.ps1 nor RUN.bat found in %SCRIPT_DIR%
pause
exit /b 1
