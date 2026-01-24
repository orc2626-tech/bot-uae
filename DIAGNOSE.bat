@echo off
chcp 65001 >nul 2>&1
setlocal enabledelayedexpansion

echo.
echo ============================================================
echo   AURORA Spot Nexus - System Diagnostics
echo ============================================================
echo.

set ERRORS=0
set WARNINGS=0

echo [1/7] Checking Rust/Cargo...
where cargo >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo   [FAIL] Cargo not found
    echo   Install from: https://rustup.rs
    set /a ERRORS+=1
) else (
    for /f "tokens=*" %%i in ('cargo --version 2^>nul') do echo   [OK] %%i
)

echo.
echo [2/7] Checking Node.js...
where node >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo   [FAIL] Node.js not found
    echo   Install from: https://nodejs.org
    set /a ERRORS+=1
) else (
    for /f "tokens=*" %%i in ('node --version 2^>nul') do echo   [OK] Node %%i
)

echo.
echo [3/7] Checking npm...
where npm >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo   [FAIL] npm not found
    set /a ERRORS+=1
) else (
    for /f "tokens=*" %%i in ('npm --version 2^>nul') do echo   [OK] npm %%i
)

echo.
echo [4/7] Checking project files...
if exist "%~dp0Cargo.toml" (
    echo   [OK] Cargo.toml found
) else (
    echo   [FAIL] Cargo.toml not found
    set /a ERRORS+=1
)

if exist "%~dp0config.toml" (
    echo   [OK] config.toml found
) else (
    echo   [WARN] config.toml not found - will use defaults
    set /a WARNINGS+=1
)

if exist "%~dp0dashboard_v2\package.json" (
    echo   [OK] dashboard_v2/package.json found
) else (
    echo   [FAIL] dashboard_v2/package.json not found
    set /a ERRORS+=1
)

echo.
echo [5/7] Checking port 8080...
netstat -an | findstr ":8080.*LISTENING" >nul 2>&1
if %ERRORLEVEL% EQU 0 (
    echo   [WARN] Port 8080 is already in use
    echo   Run STOP.bat or close the application using port 8080
    set /a WARNINGS+=1
) else (
    echo   [OK] Port 8080 is available
)

echo.
echo [6/7] Checking build artifacts...
if exist "%~dp0target\debug\aurora_spot_nexus.exe" (
    echo   [OK] Backend exe exists (debug)
) else if exist "%~dp0target\release\aurora_spot_nexus.exe" (
    echo   [OK] Backend exe exists (release)
) else (
    echo   [INFO] Backend not built yet - will build on first run
)

if exist "%~dp0dashboard_v2\dist\index.html" (
    echo   [OK] Dashboard built (dist/index.html exists)
) else (
    echo   [INFO] Dashboard not built yet - will build on first run
)

echo.
echo [7/7] Checking PowerShell execution policy...
powershell -Command "Get-ExecutionPolicy" 2>nul | findstr /i "Restricted" >nul
if %ERRORLEVEL% EQU 0 (
    echo   [WARN] PowerShell execution policy is Restricted
    echo   This may prevent START.ps1 from running
    echo   Use RUN.bat instead, or run:
    echo   Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
    set /a WARNINGS+=1
) else (
    echo   [OK] PowerShell execution policy allows scripts
)

echo.
echo ============================================================
if %ERRORS% GTR 0 (
    echo   RESULT: %ERRORS% error(s), %WARNINGS% warning(s)
    echo   Please fix the errors above before running the bot.
) else if %WARNINGS% GTR 0 (
    echo   RESULT: 0 errors, %WARNINGS% warning(s)
    echo   You can proceed, but check the warnings above.
) else (
    echo   RESULT: All checks passed!
    echo   You can run the bot with: RUN.bat
)
echo ============================================================
echo.

pause
