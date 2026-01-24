<#
.SYNOPSIS
    AURORA Spot Nexus - Stop all services (Windows)
    
.DESCRIPTION
    Cleanly stops the backend service (single-port mode).
    
.EXAMPLE
    .\STOP.ps1
#>

# Configuration
$BACKEND_PORT = 8080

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

# Note: In single-port mode, dashboard is served by backend, no separate process needed

Write-Host ""
if ($stopped -gt 0) {
    Write-Host "  All services stopped." -ForegroundColor Green
} else {
    Write-Host "  No running services found." -ForegroundColor Gray
}
Write-Host ""
