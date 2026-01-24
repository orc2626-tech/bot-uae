<#
.SYNOPSIS
    AURORA Spot Nexus - Stop all services (Windows)
    
.DESCRIPTION
    Cleanly stops the backend and dashboard services.
    
.EXAMPLE
    .\STOP.ps1
#>

# Configuration
$BACKEND_PORT = 8080
$DASHBOARD_PORT = 5173

$RepoRoot = $PSScriptRoot
if (-not $RepoRoot) {
    $RepoRoot = Split-Path -Parent $MyInvocation.MyCommand.Definition
}

$PID_FILE = Join-Path $RepoRoot ".aurora_pids"

Write-Host ""
Write-Host "============================================================" -ForegroundColor Yellow
Write-Host "  AURORA Spot Nexus - Stopping Services" -ForegroundColor Yellow
Write-Host "============================================================" -ForegroundColor Yellow
Write-Host ""

$stopped = 0

# Stop from PID file first
if (Test-Path $PID_FILE) {
    Write-Host "  Reading PID file..." -ForegroundColor Gray
    Get-Content $PID_FILE | ForEach-Object {
        $pid = [int]$_
        $proc = Get-Process -Id $pid -ErrorAction SilentlyContinue
        if ($proc) {
            Stop-Process -Id $pid -Force -ErrorAction SilentlyContinue
            Write-Host "  [OK] Stopped process $pid ($($proc.ProcessName))" -ForegroundColor Green
            $stopped++
        }
    }
    Remove-Item $PID_FILE -Force -ErrorAction SilentlyContinue
}

# Also check ports directly
$backendPid = (Get-NetTCPConnection -LocalPort $BACKEND_PORT -ErrorAction SilentlyContinue).OwningProcess | Select-Object -First 1
if ($backendPid) {
    $proc = Get-Process -Id $backendPid -ErrorAction SilentlyContinue
    if ($proc) {
        Stop-Process -Id $backendPid -Force -ErrorAction SilentlyContinue
        Write-Host "  [OK] Stopped backend on port $BACKEND_PORT (PID: $backendPid)" -ForegroundColor Green
        $stopped++
    }
}

$dashboardPid = (Get-NetTCPConnection -LocalPort $DASHBOARD_PORT -ErrorAction SilentlyContinue).OwningProcess | Select-Object -First 1
if ($dashboardPid) {
    $proc = Get-Process -Id $dashboardPid -ErrorAction SilentlyContinue
    if ($proc) {
        Stop-Process -Id $dashboardPid -Force -ErrorAction SilentlyContinue
        Write-Host "  [OK] Stopped dashboard on port $DASHBOARD_PORT (PID: $dashboardPid)" -ForegroundColor Green
        $stopped++
    }
}

# Kill any orphaned node processes from npm run dev
Get-Process -Name "node" -ErrorAction SilentlyContinue | Where-Object {
    $_.MainWindowTitle -eq "" -and $_.Path -match "node"
} | ForEach-Object {
    # Only kill if it looks like a Vite dev server
    $cmdLine = (Get-CimInstance Win32_Process -Filter "ProcessId = $($_.Id)" -ErrorAction SilentlyContinue).CommandLine
    if ($cmdLine -match "vite" -or $cmdLine -match "dashboard_v2") {
        Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
        Write-Host "  [OK] Stopped orphaned node process (PID: $($_.Id))" -ForegroundColor Green
        $stopped++
    }
}

Write-Host ""
if ($stopped -gt 0) {
    Write-Host "  All services stopped." -ForegroundColor Green
} else {
    Write-Host "  No running services found." -ForegroundColor Gray
}
Write-Host ""
