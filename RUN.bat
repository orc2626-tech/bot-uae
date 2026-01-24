@echo off
chcp 65001 >nul 2>&1
setlocal enabledelayedexpansion

:: ============================================================
:: AURORA Spot Nexus - Simple One-Click Startup (Windows)
:: ============================================================
:: This batch file bypasses PowerShell execution policy issues
:: and provides a reliable way to start the bot and dashboard.
:: ============================================================

set "REPO_ROOT=%~dp0"
set "REPO_ROOT=%REPO_ROOT:~0,-1%"
set "BACKEND_PORT=8080"
set "LOG_DIR=%REPO_ROOT%\logs"
set "BACKEND_LOG=%LOG_DIR%\backend.log"

echo.
echo ============================================================
echo   AURORA Spot Nexus - One-Click Startup
echo ============================================================
echo.
echo   Repo: %REPO_ROOT%
echo   Mode: DRY_RUN (safe, no real orders)
echo.

:: Create logs directory
if not exist "%LOG_DIR%" mkdir "%LOG_DIR%"

:: ============================================================
:: Step 1: Check prerequisites
:: ============================================================
echo [1/5] Checking prerequisites...

where cargo >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo   [FAIL] Cargo not found
    echo.
    echo   Install Rust from: https://rustup.rs
    echo   Then restart this script.
    pause
    exit /b 1
)
for /f "tokens=*" %%i in ('cargo --version 2^>nul') do echo   [OK] %%i

where node >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo   [FAIL] Node.js not found
    echo.
    echo   Install Node.js from: https://nodejs.org
    echo   Then restart this script.
    pause
    exit /b 1
)
for /f "tokens=*" %%i in ('node --version 2^>nul') do echo   [OK] Node %%i

:: ============================================================
:: Step 2: Set environment (DRY_RUN mode)
:: ============================================================
echo.
echo [2/5] Configuring environment...
set "DRY_RUN=true"
set "AURORA_LIVE="
set "AURORA_LIVE_OK="
echo   [OK] DRY_RUN mode (safe, no real orders)

:: ============================================================
:: Step 3: Stop existing services
:: ============================================================
echo.
echo [3/5] Stopping existing services...

:: Kill any process on port 8080
for /f "tokens=5" %%a in ('netstat -ano ^| findstr ":8080.*LISTENING" 2^>nul') do (
    taskkill /F /PID %%a >nul 2>&1
    echo   Stopped process on port 8080 (PID: %%a)
)

:: Kill from PID file if exists
if exist "%REPO_ROOT%\.aurora_pids" (
    for /f "tokens=*" %%p in (%REPO_ROOT%\.aurora_pids) do (
        taskkill /F /PID %%p >nul 2>&1
    )
    del "%REPO_ROOT%\.aurora_pids" >nul 2>&1
)
echo   [OK] Ports cleared

:: ============================================================
:: Step 4: Build dashboard and backend
:: ============================================================
echo.
echo [4/5] Building dashboard and backend...

:: Build dashboard
echo   Building dashboard...
cd /d "%REPO_ROOT%\dashboard_v2"

if not exist "node_modules" (
    echo   Installing dashboard dependencies...
    call npm ci --silent 2>nul || call npm install --silent 2>nul
)

call npm run build >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo   [FAIL] Dashboard build failed
    echo.
    echo   Run 'npm run build' in dashboard_v2/ manually to see errors.
    pause
    exit /b 1
)
echo   [OK] Dashboard built to dist/

:: Build backend
echo   Building backend...
cd /d "%REPO_ROOT%"

cargo build >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo   [FAIL] Backend build failed
    echo.
    echo   Run 'cargo build' manually to see errors.
    pause
    exit /b 1
)
echo   [OK] Backend built

:: Find exe path
set "EXE_PATH=%REPO_ROOT%\target\debug\aurora_spot_nexus.exe"
if not exist "%EXE_PATH%" (
    echo   [FAIL] Backend exe not found at: %EXE_PATH%
    pause
    exit /b 1
)
echo   Exe: %EXE_PATH%

:: Start backend
echo   Starting backend (logging to %BACKEND_LOG%)...

:: Clear old log
if exist "%BACKEND_LOG%" del "%BACKEND_LOG%"

:: Start backend in background using cmd /c with output redirection
start /B "" cmd /c ""%EXE_PATH%" > "%BACKEND_LOG%" 2>&1"

:: Wait a moment for process to start
timeout /t 2 /nobreak >nul

:: Get the PID of the backend process
for /f "tokens=2" %%a in ('tasklist /fi "imagename eq aurora_spot_nexus.exe" /fo list ^| findstr "PID:"') do (
    set "BACKEND_PID=%%a"
)

if not defined BACKEND_PID (
    echo   [FAIL] Backend failed to start
    echo.
    echo   Last 20 lines of log:
    echo   ----------------------------------------
    if exist "%BACKEND_LOG%" (
        powershell -Command "Get-Content '%BACKEND_LOG%' -Tail 20"
    )
    echo   ----------------------------------------
    pause
    exit /b 1
)

echo   [OK] Backend started (PID: %BACKEND_PID%)

:: Save PID for clean shutdown
echo %BACKEND_PID%> "%REPO_ROOT%\.aurora_pids"

:: Wait for port to be listening
echo   Waiting for port %BACKEND_PORT%...
set "TIMEOUT=60"
set "ELAPSED=0"

:wait_port
netstat -an | findstr ":%BACKEND_PORT%.*LISTENING" >nul 2>&1
if %ERRORLEVEL% EQU 0 goto port_ready

timeout /t 2 /nobreak >nul
set /a ELAPSED+=2
if %ELAPSED% GEQ %TIMEOUT% (
    echo   [FAIL] Timeout waiting for port %BACKEND_PORT%
    echo.
    echo   Last 30 lines of log:
    echo   ----------------------------------------
    if exist "%BACKEND_LOG%" (
        powershell -Command "Get-Content '%BACKEND_LOG%' -Tail 30"
    )
    echo   ----------------------------------------
    taskkill /F /PID %BACKEND_PID% >nul 2>&1
    pause
    exit /b 1
)
goto wait_port

:port_ready
echo   [OK] Port %BACKEND_PORT% is listening

:: Wait for HTTP to be ready
echo   Waiting for HTTP ready...
set "ELAPSED=0"

:wait_http
curl -s -o nul -w "%%{http_code}" "http://127.0.0.1:%BACKEND_PORT%/api/state" 2>nul | findstr "200" >nul
if %ERRORLEVEL% EQU 0 goto http_ready

timeout /t 2 /nobreak >nul
set /a ELAPSED+=2
if %ELAPSED% GEQ %TIMEOUT% (
    echo   [FAIL] Timeout waiting for HTTP
    echo.
    echo   Last 30 lines of log:
    echo   ----------------------------------------
    if exist "%BACKEND_LOG%" (
        powershell -Command "Get-Content '%BACKEND_LOG%' -Tail 30"
    )
    echo   ----------------------------------------
    taskkill /F /PID %BACKEND_PID% >nul 2>&1
    pause
    exit /b 1
)
goto wait_http

:http_ready
echo   [OK] Backend ready at http://localhost:%BACKEND_PORT%

:: ============================================================
:: Step 5: Open browser and show success
:: ============================================================
echo.
echo [5/5] Opening browser...
start "" "http://localhost:%BACKEND_PORT%"
echo   [OK] Browser opened

:: Show API state
echo.
echo   === API State ===
curl -s "http://127.0.0.1:%BACKEND_PORT%/api/state" 2>nul | findstr /i "dry_run live_trading_enabled paused"
echo.

:: Final success banner
echo.
echo ============================================================
echo   AURORA Spot Nexus is RUNNING!
echo ============================================================
echo.
echo   Dashboard:  http://localhost:%BACKEND_PORT%
echo   API State:  http://localhost:%BACKEND_PORT%/api/state
echo   Logs:       %BACKEND_LOG%
echo.
echo   Mode: DRY_RUN (safe)
echo.
echo   To stop: Run STOP.bat or close this window
echo.
echo ============================================================
echo.
echo Press any key to stop the bot...
pause >nul

:: Cleanup
echo.
echo Stopping services...
taskkill /F /PID %BACKEND_PID% >nul 2>&1
del "%REPO_ROOT%\.aurora_pids" >nul 2>&1
echo Services stopped.
