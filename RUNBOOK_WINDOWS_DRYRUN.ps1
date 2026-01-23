<#
.SYNOPSIS
    AURORA Spot Nexus - Windows DRY_RUN Setup & Launch
.DESCRIPTION
    Installs/checks prerequisites, builds backend + dashboard, and runs in DRY_RUN mode.
    NO live trading - safe for testing and development.
.NOTES
    Author: AURORA Team
    Version: 1.0.0
#>

param(
    [switch]$SkipPrereqs,
    [switch]$BackendOnly,
    [switch]$DashboardOnly,
    [switch]$CheckBinance
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

# Colors for output
function Write-Status { param($msg) Write-Host "[*] $msg" -ForegroundColor Cyan }
function Write-Success { param($msg) Write-Host "[+] $msg" -ForegroundColor Green }
function Write-Warning { param($msg) Write-Host "[!] $msg" -ForegroundColor Yellow }
function Write-Error { param($msg) Write-Host "[-] $msg" -ForegroundColor Red }

Write-Host ""
Write-Host "========================================" -ForegroundColor Magenta
Write-Host "  AURORA Spot Nexus - DRY_RUN Mode" -ForegroundColor Magenta
Write-Host "========================================" -ForegroundColor Magenta
Write-Host ""
Write-Warning "DRY_RUN=true - NO real orders will be placed"
Write-Host ""

# ============================================
# STEP 1: Check Prerequisites
# ============================================
if (-not $SkipPrereqs) {
    Write-Status "Checking prerequisites..."
    
    # Check Rust
    $rustVersion = $null
    try {
        $rustVersion = (rustc --version 2>$null)
    } catch {}
    
    if ($rustVersion) {
        Write-Success "Rust installed: $rustVersion"
    } else {
        Write-Error "Rust not found. Install from https://rustup.rs/"
        Write-Host "  Run: winget install Rustlang.Rustup"
        exit 1
    }
    
    # Check Cargo
    $cargoVersion = $null
    try {
        $cargoVersion = (cargo --version 2>$null)
    } catch {}
    
    if ($cargoVersion) {
        Write-Success "Cargo installed: $cargoVersion"
    } else {
        Write-Error "Cargo not found. Reinstall Rust from https://rustup.rs/"
        exit 1
    }
    
    # Check Node.js
    $nodeVersion = $null
    try {
        $nodeVersion = (node --version 2>$null)
    } catch {}
    
    if ($nodeVersion) {
        Write-Success "Node.js installed: $nodeVersion"
    } else {
        Write-Error "Node.js not found. Install from https://nodejs.org/"
        Write-Host "  Run: winget install OpenJS.NodeJS.LTS"
        exit 1
    }
    
    # Check npm
    $npmVersion = $null
    try {
        $npmVersion = (npm --version 2>$null)
    } catch {}
    
    if ($npmVersion) {
        Write-Success "npm installed: v$npmVersion"
    } else {
        Write-Error "npm not found. Reinstall Node.js"
        exit 1
    }
    
    Write-Host ""
}

# ============================================
# STEP 2: Set Environment Variables
# ============================================
Write-Status "Setting environment variables for DRY_RUN mode..."

$env:DRY_RUN = "true"
$env:AURORA_LIVE = ""
$env:AURORA_LIVE_OK = ""

Write-Success "DRY_RUN=true (safe mode)"
Write-Success "AURORA_LIVE=(not set)"
Write-Success "AURORA_LIVE_OK=(not set)"
Write-Host ""

# ============================================
# STEP 3: Check Binance Connectivity (Optional)
# ============================================
if ($CheckBinance) {
    Write-Status "Checking Binance connectivity..."
    
    try {
        $pingResult = Invoke-RestMethod -Uri "https://api.binance.com/api/v3/ping" -Method Get -TimeoutSec 10
        Write-Success "Binance API ping: OK"
    } catch {
        if ($_.Exception.Response.StatusCode -eq 451) {
            Write-Error "Binance blocked (HTTP 451) - Your region/IP is restricted"
            Write-Warning "You may need a VPN or different network to access Binance"
        } else {
            Write-Error "Binance API unreachable: $($_.Exception.Message)"
        }
        exit 1
    }
    
    try {
        $timeResult = Invoke-RestMethod -Uri "https://api.binance.com/api/v3/time" -Method Get -TimeoutSec 10
        $serverTime = [DateTimeOffset]::FromUnixTimeMilliseconds($timeResult.serverTime).DateTime
        Write-Success "Binance server time: $serverTime UTC"
    } catch {
        Write-Warning "Could not fetch Binance server time"
    }
    
    Write-Host ""
}

# ============================================
# STEP 4: Build Backend
# ============================================
if (-not $DashboardOnly) {
    Write-Status "Building Rust backend..."
    
    Push-Location $PSScriptRoot
    
    try {
        cargo build --release 2>&1 | ForEach-Object { Write-Host $_ }
        if ($LASTEXITCODE -ne 0) {
            Write-Error "Backend build failed"
            Pop-Location
            exit 1
        }
        Write-Success "Backend build complete"
    } catch {
        Write-Error "Backend build failed: $($_.Exception.Message)"
        Pop-Location
        exit 1
    }
    
    Pop-Location
    Write-Host ""
}

# ============================================
# STEP 5: Install Dashboard Dependencies
# ============================================
if (-not $BackendOnly) {
    Write-Status "Installing dashboard dependencies..."
    
    Push-Location "$PSScriptRoot\dashboard_v2"
    
    try {
        npm install 2>&1 | ForEach-Object { Write-Host $_ }
        if ($LASTEXITCODE -ne 0) {
            Write-Error "npm install failed"
            Pop-Location
            exit 1
        }
        Write-Success "Dashboard dependencies installed"
    } catch {
        Write-Error "npm install failed: $($_.Exception.Message)"
        Pop-Location
        exit 1
    }
    
    Pop-Location
    Write-Host ""
}

# ============================================
# STEP 6: Create .env for Dashboard
# ============================================
if (-not $BackendOnly) {
    Write-Status "Configuring dashboard environment..."
    
    $dashboardEnv = "$PSScriptRoot\dashboard_v2\.env"
    "VITE_API_URL=http://localhost:8080" | Out-File -FilePath $dashboardEnv -Encoding utf8
    
    Write-Success "Dashboard configured: VITE_API_URL=http://localhost:8080"
    Write-Host ""
}

# ============================================
# STEP 7: Launch Backend
# ============================================
if (-not $DashboardOnly) {
    Write-Status "Starting backend in DRY_RUN mode..."
    
    $backendProcess = Start-Process -FilePath "cargo" -ArgumentList "run", "--release" -WorkingDirectory $PSScriptRoot -PassThru -NoNewWindow
    
    Write-Success "Backend starting (PID: $($backendProcess.Id))..."
    Write-Host "  Waiting for backend to initialize..."
    Start-Sleep -Seconds 5
    
    # Verify backend is running
    try {
        $stateResult = Invoke-RestMethod -Uri "http://localhost:8080/api/state" -Method Get -TimeoutSec 10
        Write-Success "Backend running on http://localhost:8080"
        Write-Host ""
        Write-Host "  API State:" -ForegroundColor Cyan
        Write-Host "    - configured_symbols: $($stateResult.runtime.configured_symbols -join ', ')"
        Write-Host "    - blocked_reason: $($stateResult.runtime.blocked_reason)"
        Write-Host "    - trades_today: $($stateResult.runtime.trades_today)"
        Write-Host "    - trades_remaining: $($stateResult.runtime.trades_remaining)"
        Write-Host "    - dry_run: $($stateResult.runtime.dry_run)"
        Write-Host "    - paused: $($stateResult.runtime.paused)"
    } catch {
        Write-Warning "Backend may still be starting. Check http://localhost:8080/api/state"
    }
    
    Write-Host ""
}

# ============================================
# STEP 8: Launch Dashboard
# ============================================
if (-not $BackendOnly) {
    Write-Status "Starting dashboard..."
    
    Push-Location "$PSScriptRoot\dashboard_v2"
    
    $dashboardProcess = Start-Process -FilePath "npm" -ArgumentList "run", "dev" -WorkingDirectory "$PSScriptRoot\dashboard_v2" -PassThru -NoNewWindow
    
    Write-Success "Dashboard starting (PID: $($dashboardProcess.Id))..."
    Start-Sleep -Seconds 3
    
    Pop-Location
    Write-Host ""
}

# ============================================
# STEP 9: Summary
# ============================================
Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "  AURORA Spot Nexus - DRY_RUN Ready" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "  Backend API:  http://localhost:8080" -ForegroundColor White
Write-Host "  Dashboard:    http://localhost:5173" -ForegroundColor White
Write-Host "  API State:    http://localhost:8080/api/state" -ForegroundColor White
Write-Host ""
Write-Warning "DRY_RUN=true - NO real orders will be placed"
Write-Host ""
Write-Host "Press Ctrl+C to stop all services" -ForegroundColor Gray
Write-Host ""

# Keep script running
if (-not $DashboardOnly -and -not $BackendOnly) {
    Write-Host "Monitoring... (Press Ctrl+C to exit)" -ForegroundColor Gray
    try {
        while ($true) {
            Start-Sleep -Seconds 60
        }
    } finally {
        Write-Status "Shutting down..."
        if ($backendProcess -and -not $backendProcess.HasExited) {
            Stop-Process -Id $backendProcess.Id -Force -ErrorAction SilentlyContinue
        }
        if ($dashboardProcess -and -not $dashboardProcess.HasExited) {
            Stop-Process -Id $dashboardProcess.Id -Force -ErrorAction SilentlyContinue
        }
    }
}
