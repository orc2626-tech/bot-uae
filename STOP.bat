@echo off
chcp 65001 >nul 2>&1
setlocal enabledelayedexpansion

echo.
echo ============================================================
echo   AURORA Spot Nexus - Stopping Services
echo ============================================================
echo.

set "REPO_ROOT=%~dp0"
set "REPO_ROOT=%REPO_ROOT:~0,-1%"
set "STOPPED=0"

:: Kill from PID file first
if exist "%REPO_ROOT%\.aurora_pids" (
    echo   Reading PID file...
    for /f "tokens=*" %%p in (%REPO_ROOT%\.aurora_pids) do (
        tasklist /fi "pid eq %%p" 2>nul | findstr "%%p" >nul
        if !ERRORLEVEL! EQU 0 (
            taskkill /F /PID %%p >nul 2>&1
            echo   [OK] Stopped process %%p
            set /a STOPPED+=1
        )
    )
    del "%REPO_ROOT%\.aurora_pids" >nul 2>&1
)

:: Kill any process on port 8080
for /f "tokens=5" %%a in ('netstat -ano ^| findstr ":8080.*LISTENING" 2^>nul') do (
    taskkill /F /PID %%a >nul 2>&1
    echo   [OK] Stopped process on port 8080 (PID: %%a)
    set /a STOPPED+=1
)

:: Kill any aurora_spot_nexus.exe processes
tasklist /fi "imagename eq aurora_spot_nexus.exe" 2>nul | findstr "aurora_spot_nexus" >nul
if %ERRORLEVEL% EQU 0 (
    taskkill /F /IM aurora_spot_nexus.exe >nul 2>&1
    echo   [OK] Stopped aurora_spot_nexus.exe
    set /a STOPPED+=1
)

echo.
if %STOPPED% GTR 0 (
    echo   All services stopped.
) else (
    echo   No running services found.
)
echo.

pause
