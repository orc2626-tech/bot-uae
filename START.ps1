<#
.SYNOPSIS
    AURORA Spot Nexus - Professional One-Click Startup (Windows)
    
.DESCRIPTION
    Starts both the Rust backend and React dashboard with a single click.
    Features: Health checks, auto-browser, progress indicators, clean shutdown.
    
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
$DASHBOARD_PORT = 5173
$HEALTH_CHECK_TIMEOUT = 60  # seconds
$HEALTH_CHECK_INTERVAL = 2  # seconds

# Use $PSScriptRoot for reliable path detection (works with spaces)
$RepoRoot = $PSScriptRoot
if (-not $RepoRoot) {
    $RepoRoot = Split-Path -Parent $MyInvocation.MyCommand.Definition
}

# PID file for clean shutdown
$PID_FILE = Join-Path $RepoRoot ".aurora_pids"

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

function Test-Port {
    param([int]$Port)
    try {
        $connection = New-Object System.Net.Sockets.TcpClient
        $connection.Connect("127.0.0.1", $Port)
        $connection.Close()
        return $true
    } catch {
        return $false
    }
}

function Wait-ForBackend {
    param([int]$TimeoutSec = 60)
    $elapsed = 0
    Write-Host "  Waiting for backend to be ready..." -ForegroundColor Gray -NoNewline
    while ($elapsed -lt $TimeoutSec) {
        try {
            $response = Invoke-WebRequest -Uri "http://localhost:$BACKEND_PORT/api/state" -TimeoutSec 2 -UseBasicParsing -ErrorAction SilentlyContinue
            if ($response.StatusCode -eq 200) {
                Write-Host " Ready!" -ForegroundColor Green
                return $true
            }
        } catch {
            # Not ready yet
        }
        Write-Host "." -NoNewline -ForegroundColor Gray
        Start-Sleep -Seconds $HEALTH_CHECK_INTERVAL
        $elapsed += $HEALTH_CHECK_INTERVAL
    }
    Write-Host " Timeout!" -ForegroundColor Red
    return $false
}

function Wait-ForDashboard {
    param([int]$TimeoutSec = 60)
    $elapsed = 0
    Write-Host "  Waiting for dashboard to be ready..." -ForegroundColor Gray -NoNewline
    while ($elapsed -lt $TimeoutSec) {
        if (Test-Port -Port $DASHBOARD_PORT) {
            Write-Host " Ready!" -ForegroundColor Green
            return $true
        }
        Write-Host "." -NoNewline -ForegroundColor Gray
        Start-Sleep -Seconds $HEALTH_CHECK_INTERVAL
        $elapsed += $HEALTH_CHECK_INTERVAL
    }
    Write-Host " Timeout!" -ForegroundColor Red
    return $false
}

function Stop-ExistingServices {
    # Kill any existing processes on our ports
    $backendPid = (Get-NetTCPConnection -LocalPort $BACKEND_PORT -ErrorAction SilentlyContinue).OwningProcess | Select-Object -First 1
    $dashboardPid = (Get-NetTCPConnection -LocalPort $DASHBOARD_PORT -ErrorAction SilentlyContinue).OwningProcess | Select-Object -First 1
    
    if ($backendPid) {
        Stop-Process -Id $backendPid -Force -ErrorAction SilentlyContinue
        Write-Info "Stopped existing backend (PID: $backendPid)"
    }
    if ($dashboardPid) {
        Stop-Process -Id $dashboardPid -Force -ErrorAction SilentlyContinue
        Write-Info "Stopped existing dashboard (PID: $dashboardPid)"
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
    param([int]$BackendPid, [int]$DashboardPid)
    @($BackendPid, $DashboardPid) | Out-File -FilePath $PID_FILE -Encoding UTF8
}

# ============================================================
# MAIN SCRIPT
# ============================================================

Write-Banner "AURORA Spot Nexus - One-Click Startup"

Write-Host "  Repo:  $RepoRoot"
Write-Host "  Mode:  $Mode"
Write-Host ""

# Step 1: Check prerequisites
Write-Step 1 6 "Checking prerequisites..."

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
Write-Step 2 6 "Configuring environment..."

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
Write-Step 3 6 "Stopping existing services..."
Stop-ExistingServices
Write-Success "Ports cleared"

# Step 4: Build and start backend
Write-Step 4 6 "Building and starting backend..."

Push-Location "$RepoRoot"
cargo build --release 2>&1 | Out-Null
if ($LASTEXITCODE -ne 0) {
    Write-Fail "Backend build failed"
    Write-Host ""
    Write-Host "  Run 'cargo build --release' manually to see errors." -ForegroundColor Yellow
    Pop-Location
    exit 1
}
Write-Success "Backend built"

# Start backend as background process
$backendProcess = Start-Process -FilePath "cargo" -ArgumentList "run", "--release" -WorkingDirectory "$RepoRoot" -PassThru -WindowStyle Hidden
Write-Info "Backend started (PID: $($backendProcess.Id))"
Pop-Location

# Wait for backend to be ready
if (-not (Wait-ForBackend -TimeoutSec $HEALTH_CHECK_TIMEOUT)) {
    Write-Fail "Backend failed to start"
    Stop-Process -Id $backendProcess.Id -Force -ErrorAction SilentlyContinue
    exit 1
}
Write-Success "Backend ready at http://localhost:$BACKEND_PORT"

# Step 5: Install and start dashboard
Write-Step 5 6 "Starting dashboard..."

Push-Location "$RepoRoot\dashboard_v2"

# Install dependencies if needed
if (-not (Test-Path "node_modules")) {
    Write-Info "Installing dependencies..."
    npm ci --silent 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) {
        npm install --silent 2>&1 | Out-Null
    }
}

# Set API URL and start dashboard
$env:VITE_API_URL = "http://localhost:$BACKEND_PORT"
$dashboardProcess = Start-Process -FilePath "npm" -ArgumentList "run", "dev" -WorkingDirectory "$RepoRoot\dashboard_v2" -PassThru -WindowStyle Hidden
Write-Info "Dashboard started (PID: $($dashboardProcess.Id))"
Pop-Location

# Wait for dashboard to be ready
if (-not (Wait-ForDashboard -TimeoutSec $HEALTH_CHECK_TIMEOUT)) {
    Write-Fail "Dashboard failed to start"
    Stop-Process -Id $backendProcess.Id -Force -ErrorAction SilentlyContinue
    Stop-Process -Id $dashboardProcess.Id -Force -ErrorAction SilentlyContinue
    exit 1
}
Write-Success "Dashboard ready at http://localhost:$DASHBOARD_PORT"

# Save PIDs for clean shutdown
Save-Pids -BackendPid $backendProcess.Id -DashboardPid $dashboardProcess.Id

# Step 6: Open browser and show success
Write-Step 6 6 "Opening browser..."

$dashboardUrl = "http://localhost:$DASHBOARD_PORT/dashboard"
Start-Process $dashboardUrl
Write-Success "Browser opened"

# Final success banner
Write-Banner "AURORA Spot Nexus is RUNNING!" "Green"

Write-Host "  Dashboard:  $dashboardUrl" -ForegroundColor Cyan
Write-Host "  API State:  http://localhost:$BACKEND_PORT/api/state" -ForegroundColor Cyan
Write-Host ""
Write-Host "  Mode: $Mode" -ForegroundColor $(if ($Mode -eq "live") { "Red" } else { "Green" })
Write-Host ""
Write-Host "  To stop: Run .\STOP.ps1 or close this window" -ForegroundColor Yellow
Write-Host ""

# Keep script running to maintain processes
Write-Host "Press Ctrl+C to stop all services..." -ForegroundColor Gray
try {
    while ($true) {
        # Check if processes are still running
        $backendRunning = Get-Process -Id $backendProcess.Id -ErrorAction SilentlyContinue
        $dashboardRunning = Get-Process -Id $dashboardProcess.Id -ErrorAction SilentlyContinue
        
        if (-not $backendRunning) {
            Write-Host ""
            Write-Fail "Backend stopped unexpectedly"
            break
        }
        if (-not $dashboardRunning) {
            Write-Host ""
            Write-Fail "Dashboard stopped unexpectedly"
            break
        }
        
        Start-Sleep -Seconds 5
    }
}
finally {
    Write-Host ""
    Write-Host "Stopping services..." -ForegroundColor Yellow
    Stop-Process -Id $backendProcess.Id -Force -ErrorAction SilentlyContinue
    Stop-Process -Id $dashboardProcess.Id -Force -ErrorAction SilentlyContinue
    Remove-Item $PID_FILE -Force -ErrorAction SilentlyContinue
    Write-Host "Services stopped." -ForegroundColor Green
}
