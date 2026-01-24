<#
.SYNOPSIS
    AURORA Spot Nexus - Professional One-Click Startup (Windows)
    
.DESCRIPTION
    Single-port production setup: Backend serves both API and dashboard on port 8080.
    Features: 2-step health checks, logging, auto-browser, clean shutdown.
    
.PARAMETER Mode
    "dry" (default) - Safe testing mode, no real orders
    "live" - Real trading mode, requires API keys and confirmation
    
.EXAMPLE
    .\START.ps1
    .\START.ps1 -Mode live
#>

param(
    [ValidateSet("dry", "live")]
    [string]$Mode = "dry"
)

# ============================================================
# CONFIGURATION
# ============================================================
$BACKEND_PORT = 8080
$HEALTH_CHECK_TIMEOUT = 120  # seconds (increased for first run)
$HEALTH_CHECK_INTERVAL = 2   # seconds

# Use $PSScriptRoot for reliable path detection (works with spaces)
$RepoRoot = $PSScriptRoot
if (-not $RepoRoot) {
    $RepoRoot = Split-Path -Parent $MyInvocation.MyCommand.Definition
}

# PID file for clean shutdown
$PID_FILE = Join-Path $RepoRoot ".aurora_pids"

# Log directory and file
$LOG_DIR = Join-Path $RepoRoot "logs"
$BACKEND_LOG = Join-Path $LOG_DIR "backend.log"

# ============================================================
# HELPER FUNCTIONS
# ============================================================

function Write-Banner {
    param([string]$Text, [string]$Color = "Cyan")
    $line = "=" * 60
    Write-Host ""
    Write-Host $line -ForegroundColor $Color
    Write-Host "  $Text" -ForegroundColor $Color
    Write-Host $line -ForegroundColor $Color
    Write-Host ""
}

function Write-Step {
    param([int]$Num, [int]$Total, [string]$Text)
    Write-Host "[$Num/$Total] $Text" -ForegroundColor Yellow
}

function Write-Success {
    param([string]$Text)
    Write-Host "  [OK] $Text" -ForegroundColor Green
}

function Write-Fail {
    param([string]$Text)
    Write-Host "  [FAIL] $Text" -ForegroundColor Red
}

function Write-Info {
    param([string]$Text)
    Write-Host "  $Text" -ForegroundColor Gray
}

function Test-PortListening {
    param([int]$Port)
    $conn = Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue
    return ($null -ne $conn)
}

function Wait-ForPortListening {
    param([int]$Port, [int]$TimeoutSec = 120)
    $elapsed = 0
    Write-Host "  Step A: Waiting for port $Port to be listening..." -ForegroundColor Gray -NoNewline
    while ($elapsed -lt $TimeoutSec) {
        if (Test-PortListening -Port $Port) {
            Write-Host " Listening!" -ForegroundColor Green
            return $true
        }
        Write-Host "." -NoNewline -ForegroundColor Gray
        Start-Sleep -Seconds $HEALTH_CHECK_INTERVAL
        $elapsed += $HEALTH_CHECK_INTERVAL
    }
    Write-Host " Timeout!" -ForegroundColor Red
    return $false
}

function Wait-ForHttpReady {
    param([string]$Url, [int]$TimeoutSec = 120)
    $elapsed = 0
    Write-Host "  Step B: Waiting for HTTP $Url..." -ForegroundColor Gray -NoNewline
    while ($elapsed -lt $TimeoutSec) {
        try {
            $response = Invoke-WebRequest -Uri $Url -TimeoutSec 3 -UseBasicParsing -ErrorAction SilentlyContinue
            if ($response.StatusCode -eq 200) {
                Write-Host " Ready!" -ForegroundColor Green
                return $response.Content
            }
        } catch {
            # Not ready yet
        }
        Write-Host "." -NoNewline -ForegroundColor Gray
        Start-Sleep -Seconds $HEALTH_CHECK_INTERVAL
        $elapsed += $HEALTH_CHECK_INTERVAL
    }
    Write-Host " Timeout!" -ForegroundColor Red
    return $null
}

function Show-BackendLogs {
    param([int]$Lines = 50)
    if (Test-Path $BACKEND_LOG) {
        Write-Host ""
        Write-Host "  Last $Lines lines of backend log:" -ForegroundColor Yellow
        Write-Host "  ----------------------------------------" -ForegroundColor Gray
        Get-Content $BACKEND_LOG -Tail $Lines | ForEach-Object {
            Write-Host "  $_" -ForegroundColor Gray
        }
        Write-Host "  ----------------------------------------" -ForegroundColor Gray
    } else {
        Write-Host "  No backend log found at: $BACKEND_LOG" -ForegroundColor Gray
    }
}

function Get-ApiState {
    try {
        $response = Invoke-WebRequest -Uri "http://127.0.0.1:$BACKEND_PORT/api/state" -TimeoutSec 5 -UseBasicParsing -ErrorAction SilentlyContinue
        if ($response.StatusCode -eq 200) {
            return $response.Content | ConvertFrom-Json
        }
    } catch {
        return $null
    }
    return $null
}

function Stop-ExistingServices {
    # Kill any existing processes on our ports
    $backendPid = (Get-NetTCPConnection -LocalPort $BACKEND_PORT -ErrorAction SilentlyContinue).OwningProcess | Select-Object -First 1
    
    if ($backendPid) {
        Stop-Process -Id $backendPid -Force -ErrorAction SilentlyContinue
        Write-Info "Stopped existing backend (PID: $backendPid)"
    }
    
    # Also check PID file
    if (Test-Path $PID_FILE) {
        Get-Content $PID_FILE | ForEach-Object {
            $pid = [int]$_
            if (Get-Process -Id $pid -ErrorAction SilentlyContinue) {
                Stop-Process -Id $pid -Force -ErrorAction SilentlyContinue
            }
        }
        Remove-Item $PID_FILE -Force -ErrorAction SilentlyContinue
    }
}

function Save-Pids {
    param([int]$BackendPid)
    @($BackendPid) | Out-File -FilePath $PID_FILE -Encoding UTF8
}

# ============================================================
# MAIN SCRIPT
# ============================================================

Write-Banner "AURORA Spot Nexus - One-Click Startup"

Write-Host "  Repo:  $RepoRoot"
Write-Host "  Mode:  $Mode"
Write-Host ""

# Ensure logs directory exists
if (-not (Test-Path $LOG_DIR)) {
    New-Item -ItemType Directory -Path $LOG_DIR -Force | Out-Null
}

# Step 1: Check prerequisites
Write-Step 1 5 "Checking prerequisites..."

$cargoVersion = cargo --version 2>$null
if ($LASTEXITCODE -ne 0) {
    Write-Fail "Rust/Cargo not found"
    Write-Host ""
    Write-Host "  Install Rust from: https://rustup.rs" -ForegroundColor Yellow
    Write-Host "  Then restart this script." -ForegroundColor Yellow
    exit 1
}
Write-Success "Cargo: $cargoVersion"

$nodeVersion = node --version 2>$null
if ($LASTEXITCODE -ne 0) {
    Write-Fail "Node.js not found"
    Write-Host ""
    Write-Host "  Install Node.js from: https://nodejs.org" -ForegroundColor Yellow
    Write-Host "  Then restart this script." -ForegroundColor Yellow
    exit 1
}
Write-Success "Node: $nodeVersion"

# Step 2: Configure environment
Write-Step 2 5 "Configuring environment..."

if ($Mode -eq "dry") {
    $env:DRY_RUN = "true"
    $env:AURORA_LIVE = ""
    $env:AURORA_LIVE_OK = ""
    Write-Success "DRY_RUN mode (safe, no real orders)"
}
elseif ($Mode -eq "live") {
    Write-Host ""
    Write-Host "  *** LIVE TRADING MODE ***" -ForegroundColor Red
    Write-Host ""
    
    # Check all required gates
    $missing = @()
    if (-not $env:BINANCE_API_KEY) { $missing += "BINANCE_API_KEY" }
    if (-not $env:BINANCE_API_SECRET) { $missing += "BINANCE_API_SECRET" }
    if ($env:AURORA_LIVE_OK -ne "YES") { $missing += "AURORA_LIVE_OK=YES" }
    if ($env:AURORA_LIVE -ne "YES") { $missing += "AURORA_LIVE=YES" }
    
    if ($missing.Count -gt 0) {
        Write-Fail "Missing LIVE gates:"
        $missing | ForEach-Object { Write-Host "    - $_" -ForegroundColor Red }
        Write-Host ""
        Write-Host "  Set them with:" -ForegroundColor Yellow
        Write-Host '    $env:BINANCE_API_KEY = "your_key"' -ForegroundColor Gray
        Write-Host '    $env:BINANCE_API_SECRET = "your_secret"' -ForegroundColor Gray
        Write-Host '    $env:AURORA_LIVE_OK = "YES"' -ForegroundColor Gray
        Write-Host '    $env:AURORA_LIVE = "YES"' -ForegroundColor Gray
        exit 1
    }
    
    $env:DRY_RUN = "false"
    Write-Success "All LIVE gates verified"
    Write-Info "BINANCE_API_KEY: (set)"
    Write-Info "BINANCE_API_SECRET: (set)"
    
    # Require explicit confirmation
    Write-Host ""
    Write-Host "  Type 'CONFIRM LIVE' to proceed:" -ForegroundColor Yellow
    $confirm = Read-Host "  "
    if ($confirm -ne "CONFIRM LIVE") {
        Write-Fail "LIVE mode cancelled"
        exit 1
    }
    Write-Success "LIVE mode confirmed"
}

# Step 3: Stop existing services
Write-Step 3 5 "Stopping existing services..."
Stop-ExistingServices
Write-Success "Ports cleared"

# Step 4: Build dashboard and backend
Write-Step 4 5 "Building dashboard and backend..."

# Build dashboard first (so backend can serve it)
Push-Location "$RepoRoot\dashboard_v2"

# Install dependencies if needed
if (-not (Test-Path "node_modules")) {
    Write-Info "Installing dashboard dependencies..."
    npm ci --silent 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) {
        npm install --silent 2>&1 | Out-Null
    }
}

# Build dashboard to dist/
Write-Info "Building dashboard..."
npm run build 2>&1 | Out-Null
if ($LASTEXITCODE -ne 0) {
    Write-Fail "Dashboard build failed"
    Write-Host ""
    Write-Host "  Run 'npm run build' in dashboard_v2/ manually to see errors." -ForegroundColor Yellow
    Pop-Location
    exit 1
}
Write-Success "Dashboard built to dist/"
Pop-Location

# Build backend (debug for faster build)
Push-Location "$RepoRoot"
Write-Info "Building backend..."
cargo build 2>&1 | Out-Null
if ($LASTEXITCODE -ne 0) {
    Write-Fail "Backend build failed"
    Write-Host ""
    Write-Host "  Run 'cargo build' manually to see errors." -ForegroundColor Yellow
    Pop-Location
    exit 1
}
Write-Success "Backend built"

# Determine exe path
$exePath = Join-Path $RepoRoot "target\debug\aurora_spot_nexus.exe"
if (-not (Test-Path $exePath)) {
    Write-Fail "Backend exe not found at: $exePath"
    Pop-Location
    exit 1
}
Write-Info "Exe: $exePath"

# Start backend exe directly with logging
Write-Info "Starting backend (logging to $BACKEND_LOG)..."
$backendProcess = Start-Process -FilePath $exePath -WorkingDirectory "$RepoRoot" -PassThru -WindowStyle Hidden -RedirectStandardOutput $BACKEND_LOG -RedirectStandardError $BACKEND_LOG
Write-Info "Backend started (PID: $($backendProcess.Id))"
Pop-Location

# 2-step health check
# Step A: Wait for port to be listening
if (-not (Wait-ForPortListening -Port $BACKEND_PORT -TimeoutSec $HEALTH_CHECK_TIMEOUT)) {
    Write-Fail "Backend failed to start (port not listening)"
    Show-BackendLogs -Lines 50
    Stop-Process -Id $backendProcess.Id -Force -ErrorAction SilentlyContinue
    exit 1
}

# Step B: Wait for HTTP /api/state to return 200
$stateJson = Wait-ForHttpReady -Url "http://127.0.0.1:$BACKEND_PORT/api/state" -TimeoutSec $HEALTH_CHECK_TIMEOUT
if (-not $stateJson) {
    Write-Fail "Backend failed to respond to /api/state"
    Show-BackendLogs -Lines 50
    Stop-Process -Id $backendProcess.Id -Force -ErrorAction SilentlyContinue
    exit 1
}
Write-Success "Backend ready at http://localhost:$BACKEND_PORT"

# Save PIDs for clean shutdown
Save-Pids -BackendPid $backendProcess.Id

# Step 5: Open browser and show success
Write-Step 5 5 "Opening browser..."

$dashboardUrl = "http://localhost:$BACKEND_PORT"
Start-Process $dashboardUrl
Write-Success "Browser opened"

# Get and display API state
$apiState = Get-ApiState
if ($apiState) {
    Write-Host ""
    Write-Host "  === API State ===" -ForegroundColor Cyan
    Write-Host "  dry_run:              $($apiState.dry_run)" -ForegroundColor $(if ($apiState.dry_run) { "Green" } else { "Red" })
    Write-Host "  live_trading_enabled: $($apiState.live_trading_enabled)" -ForegroundColor $(if ($apiState.live_trading_enabled) { "Red" } else { "Green" })
    Write-Host "  paused:               $($apiState.paused)" -ForegroundColor $(if ($apiState.paused) { "Yellow" } else { "Green" })
    if ($apiState.blocked_reason) {
        Write-Host "  blocked_reason:       $($apiState.blocked_reason)" -ForegroundColor Yellow
    }
}

# Final success banner
Write-Banner "AURORA Spot Nexus is RUNNING!" "Green"

Write-Host "  Dashboard:  $dashboardUrl" -ForegroundColor Cyan
Write-Host "  API State:  http://localhost:$BACKEND_PORT/api/state" -ForegroundColor Cyan
Write-Host "  Logs:       $BACKEND_LOG" -ForegroundColor Cyan
Write-Host ""
Write-Host "  Mode: $Mode" -ForegroundColor $(if ($Mode -eq "live") { "Red" } else { "Green" })
Write-Host ""
Write-Host "  Single-port mode: Backend serves both API and dashboard on port $BACKEND_PORT" -ForegroundColor Gray
Write-Host ""
Write-Host "  To stop: Run .\STOP.ps1 or close this window" -ForegroundColor Yellow
Write-Host ""

# Keep script running to maintain processes
Write-Host "Press Ctrl+C to stop all services..." -ForegroundColor Gray
try {
    while ($true) {
        # Check if backend is still running
        $backendRunning = Get-Process -Id $backendProcess.Id -ErrorAction SilentlyContinue
        
        if (-not $backendRunning) {
            Write-Host ""
            Write-Fail "Backend stopped unexpectedly"
            Show-BackendLogs -Lines 50
            break
        }
        
        Start-Sleep -Seconds 5
    }
}
finally {
    Write-Host ""
    Write-Host "Stopping services..." -ForegroundColor Yellow
    Stop-Process -Id $backendProcess.Id -Force -ErrorAction SilentlyContinue
    Remove-Item $PID_FILE -Force -ErrorAction SilentlyContinue
    Write-Host "Services stopped." -ForegroundColor Green
}
