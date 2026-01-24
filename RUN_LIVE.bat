@echo off
chcp 65001 >nul 2>&1
setlocal enabledelayedexpansion

:: ============================================================
:: AURORA Spot Nexus - LIVE Trading Startup (Windows)
:: ============================================================
:: WARNING: This script runs REAL trades on your Binance account!
:: ============================================================

set "REPO_ROOT=%~dp0"
set "REPO_ROOT=%REPO_ROOT:~0,-1%"
set "BACKEND_PORT=8080"
set "LOG_DIR=%REPO_ROOT%\logs"
set "BACKEND_LOG=%LOG_DIR%\backend.log"

echo.
echo ============================================================
echo   AURORA Spot Nexus - LIVE TRADING MODE
echo ============================================================
echo.
echo   *** WARNING: REAL MONEY TRADING ***
echo.
echo   This will execute REAL trades on your Binance account.
echo   Make sure you understand the risks before proceeding.
echo.
echo ============================================================
echo.

:: Create logs directory
if not exist "%LOG_DIR%" mkdir "%LOG_DIR%"

:: ============================================================
:: Step 1: Check prerequisites
:: ============================================================
echo [1/7] Checking prerequisites...

where cargo >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo   [FAIL] Cargo not found
    echo   Install from: https://rustup.rs
    pause
    exit /b 1
)
for /f "tokens=*" %%i in ('cargo --version 2^>nul') do echo   [OK] %%i

where node >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo   [FAIL] Node.js not found
    echo   Install from: https://nodejs.org
    pause
    exit /b 1
)
for /f "tokens=*" %%i in ('node --version 2^>nul') do echo   [OK] Node %%i

:: ============================================================
:: Step 2: Check LIVE trading gates
:: ============================================================
echo.
echo [2/7] Checking LIVE trading gates...

set "MISSING_GATES=0"

if not defined BINANCE_API_KEY (
    echo   [FAIL] BINANCE_API_KEY not set
    set /a MISSING_GATES+=1
) else (
    echo   [OK] BINANCE_API_KEY is set
)

if not defined BINANCE_API_SECRET (
    echo   [FAIL] BINANCE_API_SECRET not set
    set /a MISSING_GATES+=1
) else (
    echo   [OK] BINANCE_API_SECRET is set
)

if not "%AURORA_LIVE_OK%"=="YES" (
    echo   [FAIL] AURORA_LIVE_OK is not YES
    set /a MISSING_GATES+=1
) else (
    echo   [OK] AURORA_LIVE_OK=YES
)

if not "%AURORA_LIVE%"=="YES" (
    echo   [FAIL] AURORA_LIVE is not YES
    set /a MISSING_GATES+=1
) else (
    echo   [OK] AURORA_LIVE=YES
)

if !MISSING_GATES! GTR 0 (
    echo.
    echo   [FAIL] !MISSING_GATES! gate[s] missing. Cannot proceed with LIVE trading.
    echo.
    echo   Set the required environment variables:
    echo.
    echo   set BINANCE_API_KEY=your_api_key
    echo   set BINANCE_API_SECRET=your_api_secret
    echo   set AURORA_LIVE_OK=YES
    echo   set AURORA_LIVE=YES
    echo.
    echo   Then run this script again.
    pause
    exit /b 1
)

echo   [OK] All LIVE gates verified

:: ============================================================
:: Step 3: Require explicit confirmation
:: ============================================================
echo.
echo [3/7] Requiring explicit confirmation...
echo.
echo   *** FINAL WARNING ***
echo.
echo   You are about to start LIVE trading with REAL money.
echo   The bot will execute REAL orders on your Binance account.
echo.
echo   Type 'CONFIRM LIVE' to proceed:
set /p CONFIRM=  

if not "%CONFIRM%"=="CONFIRM LIVE" (
    echo.
    echo   [FAIL] LIVE mode cancelled. You typed: %CONFIRM%
    pause
    exit /b 1
)
echo   [OK] LIVE mode confirmed

:: ============================================================
:: Step 4: Set LIVE environment
:: ============================================================
echo.
echo [4/7] Configuring LIVE environment...
set "DRY_RUN=false"
echo   [OK] DRY_RUN=false (REAL orders will be placed)

:: ============================================================
:: Step 5: Stop existing services
:: ============================================================
echo.
echo [5/7] Stopping existing services...

for /f "tokens=5" %%a in ('netstat -ano ^| findstr ":8080.*LISTENING" 2^>nul') do (
    taskkill /F /PID %%a >nul 2>&1
    echo   Stopped process on port 8080 (PID: %%a)
)

if exist "%REPO_ROOT%\.aurora_pids" (
    for /f "tokens=*" %%p in (%REPO_ROOT%\.aurora_pids) do (
        taskkill /F /PID %%p >nul 2>&1
    )
    del "%REPO_ROOT%\.aurora_pids" >nul 2>&1
)
echo   [OK] Ports cleared

:: ============================================================
:: Step 6: Build and verify Binance connectivity
:: ============================================================
echo.
echo [6/7] Building and verifying Binance connectivity...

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
    pause
    exit /b 1
)
echo   [OK] Dashboard built

:: Build backend
echo   Building backend...
cd /d "%REPO_ROOT%"

cargo build >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo   [FAIL] Backend build failed
    pause
    exit /b 1
)
echo   [OK] Backend built

:: Verify Binance connectivity
echo   Verifying Binance connectivity...
set "EXE_PATH=%REPO_ROOT%\target\debug\aurora_spot_nexus.exe"

"%EXE_PATH%" --check-binance 2>&1 | findstr /i "error fail" >nul
if %ERRORLEVEL% EQU 0 (
    echo   [FAIL] Binance connectivity check failed
    echo.
    echo   Running check again with full output:
    "%EXE_PATH%" --check-binance
    echo.
    pause
    exit /b 1
)
echo   [OK] Binance connectivity verified

:: ============================================================
:: Step 7: Start LIVE trading
:: ============================================================
echo.
echo [7/7] Starting LIVE trading...

:: Clear old log
if exist "%BACKEND_LOG%" del "%BACKEND_LOG%"

:: Start backend
start /B "" cmd /c ""%EXE_PATH%" > "%BACKEND_LOG%" 2>&1"

timeout /t 2 /nobreak >nul

:: Get PID
for /f "tokens=2" %%a in ('tasklist /fi "imagename eq aurora_spot_nexus.exe" /fo list ^| findstr "PID:"') do (
    set "BACKEND_PID=%%a"
)

if not defined BACKEND_PID (
    echo   [FAIL] Backend failed to start
    if exist "%BACKEND_LOG%" (
        echo.
        echo   Last 20 lines of log:
        powershell -Command "Get-Content '%BACKEND_LOG%' -Tail 20"
    )
    pause
    exit /b 1
)

echo   [OK] Backend started (PID: %BACKEND_PID%)
echo %BACKEND_PID%> "%REPO_ROOT%\.aurora_pids"

:: Wait for port
echo   Waiting for port %BACKEND_PORT%...
set "TIMEOUT=120"
set "ELAPSED=0"

:wait_port
netstat -an | findstr ":%BACKEND_PORT%.*LISTENING" >nul 2>&1
if %ERRORLEVEL% EQU 0 goto port_ready

timeout /t 2 /nobreak >nul
set /a ELAPSED+=2
if %ELAPSED% GEQ %TIMEOUT% (
    echo   [FAIL] Timeout waiting for port
    if exist "%BACKEND_LOG%" (
        powershell -Command "Get-Content '%BACKEND_LOG%' -Tail 30"
    )
    taskkill /F /PID %BACKEND_PID% >nul 2>&1
    pause
    exit /b 1
)
goto wait_port

:port_ready
echo   [OK] Port %BACKEND_PORT% is listening

:: Wait for HTTP
echo   Waiting for HTTP ready...
set "ELAPSED=0"

:wait_http
curl -s -o nul -w "%%{http_code}" "http://127.0.0.1:%BACKEND_PORT%/api/state" 2>nul | findstr "200" >nul
if %ERRORLEVEL% EQU 0 goto http_ready

timeout /t 2 /nobreak >nul
set /a ELAPSED+=2
if %ELAPSED% GEQ %TIMEOUT% (
    echo   [FAIL] Timeout waiting for HTTP
    if exist "%BACKEND_LOG%" (
        powershell -Command "Get-Content '%BACKEND_LOG%' -Tail 30"
    )
    taskkill /F /PID %BACKEND_PID% >nul 2>&1
    pause
    exit /b 1
)
goto wait_http

:http_ready
echo   [OK] Backend ready at http://localhost:%BACKEND_PORT%

:: Open browser
start "" "http://localhost:%BACKEND_PORT%"
echo   [OK] Browser opened

:: Show API state
echo.
echo   === LIVE Trading Status ===
curl -s "http://127.0.0.1:%BACKEND_PORT%/api/state" 2>nul | findstr /i "dry_run live_trading_enabled paused"
echo.

:: Final banner
echo.
echo ============================================================
echo   AURORA Spot Nexus is RUNNING in LIVE MODE!
echo ============================================================
echo.
echo   *** REAL MONEY TRADING ACTIVE ***
echo.
echo   Dashboard:  http://localhost:%BACKEND_PORT%
echo   API State:  http://localhost:%BACKEND_PORT%/api/state
echo   Logs:       %BACKEND_LOG%
echo.
echo   Mode: LIVE (DRY_RUN=false)
echo.
echo   To stop: Run STOP.bat or close this window
echo.
echo ============================================================
echo.
echo Press any key to stop LIVE trading...
pause >nul

:: Cleanup
echo.
echo Stopping LIVE trading...
taskkill /F /PID %BACKEND_PID% >nul 2>&1
del "%REPO_ROOT%\.aurora_pids" >nul 2>&1
echo LIVE trading stopped.
