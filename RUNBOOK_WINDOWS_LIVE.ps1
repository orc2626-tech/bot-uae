<#
.SYNOPSIS
    AURORA Spot Nexus - Windows LIVE Trading Setup & Launch
.DESCRIPTION
    Enables LIVE trading ONLY when ALL required gates are explicitly set.
    REQUIRES: AURORA_LIVE_OK=YES, AURORA_LIVE=YES, dry_run=false in config.toml
    
    SAFETY FEATURES:
    - Validates config.toml has dry_run=false (refuses if dry_run=true)
    - Validates NO testnet URLs in config.toml
    - Runs --check-binance before starting
    - Requires explicit "CONFIRM LIVE" from user
    - Never prints API keys/secrets
.NOTES
    Author: AURORA Team
    Version: 2.0.0
    WARNING: This script enables REAL trading with REAL money!
    
    LIVE ENDPOINTS (hardcoded - never testnet):
    - REST: https://api.binance.com
    - WS Market: wss://stream.binance.com:9443
    - WS API: wss://ws-api.binance.com:443/ws-api/v3
#>

param(
    [switch]$SkipPrereqs,
    [switch]$BackendOnly,
    [switch]$DashboardOnly,
    [switch]$CheckBinance,
    [switch]$Force
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

# Colors for output
function Write-Status { param($msg) Write-Host "[*] $msg" -ForegroundColor Cyan }
function Write-Success { param($msg) Write-Host "[+] $msg" -ForegroundColor Green }
function Write-Warning { param($msg) Write-Host "[!] $msg" -ForegroundColor Yellow }
function Write-Error { param($msg) Write-Host "[-] $msg" -ForegroundColor Red }
function Write-Danger { param($msg) Write-Host "[!!!] $msg" -ForegroundColor Red -BackgroundColor Yellow }

Write-Host ""
Write-Host "========================================" -ForegroundColor Red
Write-Host "  AURORA Spot Nexus - LIVE MODE" -ForegroundColor Red
Write-Host "========================================" -ForegroundColor Red
Write-Host ""
Write-Danger "WARNING: LIVE TRADING WITH REAL MONEY!"
Write-Host ""

# ============================================
# STEP 1: Verify config.toml Settings
# ============================================
Write-Status "Validating config.toml for LIVE mode..."

$configPath = "$PSScriptRoot\config.toml"
if (-not (Test-Path $configPath)) {
    Write-Error "config.toml not found at: $configPath"
    exit 1
}

$configContent = Get-Content $configPath -Raw

# Check dry_run setting - MUST be false for LIVE
if ($configContent -match 'dry_run\s*=\s*true') {
    Write-Host ""
    Write-Danger "FATAL: config.toml has dry_run=true"
    Write-Host ""
    Write-Host "LIVE mode requires dry_run=false in config.toml" -ForegroundColor Red
    Write-Host "Edit config.toml and set: dry_run = false" -ForegroundColor Yellow
    Write-Host ""
    Write-Warning "This is a safety feature to prevent accidental LIVE trading."
    Write-Warning "You must explicitly set dry_run=false to enable LIVE mode."
    Write-Host ""
    exit 1
}

if ($configContent -match 'dry_run\s*=\s*false') {
    Write-Success "CONFIG: dry_run=false (LIVE mode enabled in config)"
} else {
    Write-Warning "CONFIG: dry_run setting not found - defaulting to true (safe)"
    Write-Host ""
    Write-Danger "LIVE mode requires explicit dry_run=false in config.toml"
    exit 1
}

# Check for testnet URLs - FORBIDDEN in LIVE mode
$testnetPatterns = @("testnet", "vision", "sandbox", "paper", "demo", "mock")
$foundTestnet = $false
foreach ($pattern in $testnetPatterns) {
    if ($configContent -match $pattern) {
        Write-Error "TESTNET DETECTED: config.toml contains '$pattern'"
        $foundTestnet = $true
    }
}

if ($foundTestnet) {
    Write-Host ""
    Write-Danger "FATAL: TESTNET URLs DETECTED IN config.toml"
    Write-Host ""
    Write-Host "LIVE mode FORBIDS testnet/sandbox URLs." -ForegroundColor Red
    Write-Host "Ensure config.toml uses ONLY production endpoints:" -ForegroundColor Yellow
    Write-Host "  rest_base = `"https://api.binance.com`"" -ForegroundColor White
    Write-Host "  market_ws_base = `"wss://stream.binance.com:9443`"" -ForegroundColor White
    Write-Host "  ws_api_base = `"wss://ws-api.binance.com:443/ws-api/v3`"" -ForegroundColor White
    Write-Host ""
    exit 1
}

Write-Success "CONFIG: No testnet URLs detected (production endpoints only)"
Write-Host ""

# ============================================
# STEP 2: Verify ALL Required Environment Gates
# ============================================
Write-Status "Verifying LIVE trading environment gates..."

$gatesPassed = $true
$gateErrors = @()

# Check BINANCE_API_KEY
$apiKey = $env:BINANCE_API_KEY
if ([string]::IsNullOrWhiteSpace($apiKey)) {
    $gatesPassed = $false
    $gateErrors += "BINANCE_API_KEY is not set"
    Write-Error "GATE FAILED: BINANCE_API_KEY is not set"
} else {
    Write-Success "GATE PASSED: BINANCE_API_KEY is set (hidden)"
}

# Check BINANCE_API_SECRET
$apiSecret = $env:BINANCE_API_SECRET
if ([string]::IsNullOrWhiteSpace($apiSecret)) {
    $gatesPassed = $false
    $gateErrors += "BINANCE_API_SECRET is not set"
    Write-Error "GATE FAILED: BINANCE_API_SECRET is not set"
} else {
    Write-Success "GATE PASSED: BINANCE_API_SECRET is set (hidden)"
}

# Check AURORA_LIVE_OK
$liveOk = $env:AURORA_LIVE_OK
if ($liveOk -ne "YES") {
    $gatesPassed = $false
    $gateErrors += "AURORA_LIVE_OK must be set to 'YES' (current: '$liveOk')"
    Write-Error "GATE FAILED: AURORA_LIVE_OK != 'YES' (current: '$liveOk')"
} else {
    Write-Success "GATE PASSED: AURORA_LIVE_OK=YES"
}

# Check AURORA_LIVE
$live = $env:AURORA_LIVE
if ($live -ne "YES") {
    $gatesPassed = $false
    $gateErrors += "AURORA_LIVE must be set to 'YES' (current: '$live')"
    Write-Error "GATE FAILED: AURORA_LIVE != 'YES' (current: '$live')"
} else {
    Write-Success "GATE PASSED: AURORA_LIVE=YES"
}

Write-Host ""

# ============================================
# STEP 3: Refuse to Start if Gates Failed
# ============================================
if (-not $gatesPassed) {
    Write-Host ""
    Write-Danger "LIVE TRADING BLOCKED - GATES NOT SATISFIED"
    Write-Host ""
    Write-Host "To enable LIVE trading, set the following environment variables:" -ForegroundColor Yellow
    Write-Host ""
    Write-Host '  $env:BINANCE_API_KEY = "your_api_key"' -ForegroundColor White
    Write-Host '  $env:BINANCE_API_SECRET = "your_api_secret"' -ForegroundColor White
    Write-Host '  $env:AURORA_LIVE_OK = "YES"' -ForegroundColor White
    Write-Host '  $env:AURORA_LIVE = "YES"' -ForegroundColor White
    Write-Host ""
    Write-Host "Then run this script again." -ForegroundColor Yellow
    Write-Host ""
    Write-Warning "For DRY_RUN mode (safe testing), use: .\RUNBOOK_WINDOWS_DRYRUN.ps1"
    Write-Host ""
    exit 1
}

# ============================================
# STEP 4: Final Confirmation
# ============================================
if (-not $Force) {
    Write-Host ""
    Write-Danger "ALL GATES PASSED - READY FOR LIVE TRADING"
    Write-Host ""
    Write-Host "You are about to start LIVE trading with REAL money." -ForegroundColor Red
    Write-Host "This will place REAL orders on Binance." -ForegroundColor Red
    Write-Host ""
    Write-Host "Starting capital: ~550 USDT" -ForegroundColor Yellow
    Write-Host "Trade size: 15-20 USDT per trade" -ForegroundColor Yellow
    Write-Host "Max trades/day: 20" -ForegroundColor Yellow
    Write-Host ""
    
    $confirmation = Read-Host "Type 'CONFIRM LIVE' to proceed (or anything else to cancel)"
    
    if ($confirmation -ne "CONFIRM LIVE") {
        Write-Host ""
        Write-Warning "LIVE trading cancelled by user."
        Write-Host ""
        exit 0
    }
    
    Write-Host ""
    Write-Success "User confirmed LIVE trading"
    Write-Host ""
}

# ============================================
# STEP 5: Check Prerequisites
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
        Write-Error "Cargo not found. Reinstall Rust"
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
# STEP 6: Run --check-binance (Comprehensive Validation)
# ============================================
Write-Status "Running comprehensive Binance connectivity check..."
Write-Host ""

Push-Location $PSScriptRoot

try {
    # Run the built-in --check-binance command
    cargo run --release -- --check-binance 2>&1 | ForEach-Object { Write-Host $_ }
    if ($LASTEXITCODE -ne 0) {
        Write-Error "Binance connectivity check failed"
        Pop-Location
        exit 1
    }
} catch {
    Write-Error "Failed to run --check-binance: $($_.Exception.Message)"
    Pop-Location
    exit 1
}

Pop-Location
Write-Host ""

# ============================================
# STEP 7: Additional Binance Connectivity Verification
# ============================================
Write-Status "Verifying Binance LIVE endpoints directly..."

try {
    $pingResult = Invoke-RestMethod -Uri "https://api.binance.com/api/v3/ping" -Method Get -TimeoutSec 10
    Write-Success "Binance LIVE API ping: OK"
} catch {
    if ($_.Exception.Response.StatusCode -eq 451) {
        Write-Error "Binance blocked (HTTP 451) - Your region/IP is restricted"
        Write-Danger "LIVE trading is NOT possible from this location"
        Write-Warning "You may need a VPN or different network"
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

# ============================================
# STEP 8: Build Backend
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
# STEP 9: Install Dashboard Dependencies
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
# STEP 10: Create .env for Dashboard
# ============================================
if (-not $BackendOnly) {
    Write-Status "Configuring dashboard environment..."
    
    $dashboardEnv = "$PSScriptRoot\dashboard_v2\.env"
    "VITE_API_URL=http://localhost:8080" | Out-File -FilePath $dashboardEnv -Encoding utf8
    
    Write-Success "Dashboard configured: VITE_API_URL=http://localhost:8080"
    Write-Host ""
}

# ============================================
# STEP 11: Launch Backend (LIVE MODE)
# ============================================
if (-not $DashboardOnly) {
    Write-Status "Starting backend in LIVE mode..."
    Write-Danger "LIVE TRADING ENABLED - REAL ORDERS WILL BE PLACED"
    
    # Set DRY_RUN=false for LIVE
    $env:DRY_RUN = "false"
    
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
        Write-Host "    - live_allowed: $($stateResult.runtime.live_allowed)"
        Write-Host "    - live_trading: $($stateResult.runtime.live_trading)"
    } catch {
        Write-Warning "Backend may still be starting. Check http://localhost:8080/api/state"
    }
    
    Write-Host ""
}

# ============================================
# STEP 12: Launch Dashboard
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
# STEP 13: Summary
# ============================================
Write-Host ""
Write-Host "========================================" -ForegroundColor Red
Write-Host "  AURORA Spot Nexus - LIVE ACTIVE" -ForegroundColor Red
Write-Host "========================================" -ForegroundColor Red
Write-Host ""
Write-Host "  Backend API:  http://localhost:8080" -ForegroundColor White
Write-Host "  Dashboard:    http://localhost:5173" -ForegroundColor White
Write-Host "  API State:    http://localhost:8080/api/state" -ForegroundColor White
Write-Host ""
Write-Danger "LIVE TRADING ACTIVE - REAL ORDERS BEING PLACED"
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
