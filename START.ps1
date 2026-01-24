<#
.SYNOPSIS
    AURORA Spot Nexus - One-command startup script for Windows.
    
.DESCRIPTION
    Starts both the Rust backend and React dashboard with a single command.
    Supports DRY_RUN (safe testing) and LIVE (real trading) modes.
    
.PARAMETER Mode
    "dry" (default) - Safe testing mode, no real orders
    "live" - Real trading mode, requires API keys and confirmation
    
.EXAMPLE
    .\START.ps1
    .\START.ps1 -Mode dry
    .\START.ps1 -Mode live
#>

param(
    [ValidateSet("dry", "live")]
    [string]$Mode = "dry"
)

# Use $PSScriptRoot for reliable path detection (works with spaces in path)
$RepoRoot = $PSScriptRoot
if (-not $RepoRoot) {
    $RepoRoot = Split-Path -Parent $MyInvocation.MyCommand.Definition
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "  AURORA Spot Nexus - One-Command Start" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Repo Root: $RepoRoot"
Write-Host "Mode:      $Mode"
Write-Host ""

# Validate prerequisites
Write-Host "[1/5] Checking prerequisites..." -ForegroundColor Yellow

# Check Rust/Cargo
$cargoVersion = cargo --version 2>$null
if ($LASTEXITCODE -ne 0) {
    Write-Host "ERROR: Rust/Cargo not found. Install from https://rustup.rs" -ForegroundColor Red
    exit 1
}
Write-Host "  Cargo: $cargoVersion" -ForegroundColor Green

# Check Node/npm
$nodeVersion = node --version 2>$null
if ($LASTEXITCODE -ne 0) {
    Write-Host "ERROR: Node.js not found. Install from https://nodejs.org" -ForegroundColor Red
    exit 1
}
Write-Host "  Node:  $nodeVersion" -ForegroundColor Green

$npmVersion = npm --version 2>$null
Write-Host "  npm:   $npmVersion" -ForegroundColor Green

# Mode-specific setup
Write-Host ""
Write-Host "[2/5] Configuring environment for $Mode mode..." -ForegroundColor Yellow

if ($Mode -eq "dry") {
    # DRY_RUN mode - safe testing
    $env:DRY_RUN = "true"
    # Clear LIVE gates to avoid confusing banner
    $env:AURORA_LIVE = ""
    $env:AURORA_LIVE_OK = ""
    Write-Host "  DRY_RUN=true (no real orders)" -ForegroundColor Green
    Write-Host "  AURORA_LIVE/AURORA_LIVE_OK cleared" -ForegroundColor Green
}
elseif ($Mode -eq "live") {
    # LIVE mode - real trading
    Write-Host ""
    Write-Host "  *** LIVE TRADING MODE ***" -ForegroundColor Red
    Write-Host ""
    
    # Check required env vars
    if (-not $env:BINANCE_API_KEY) {
        Write-Host "ERROR: BINANCE_API_KEY not set" -ForegroundColor Red
        Write-Host "Set it with: `$env:BINANCE_API_KEY = 'your_key'" -ForegroundColor Yellow
        exit 1
    }
    if (-not $env:BINANCE_API_SECRET) {
        Write-Host "ERROR: BINANCE_API_SECRET not set" -ForegroundColor Red
        Write-Host "Set it with: `$env:BINANCE_API_SECRET = 'your_secret'" -ForegroundColor Yellow
        exit 1
    }
    
    # Check LIVE gates
    if ($env:AURORA_LIVE_OK -ne "YES") {
        Write-Host "ERROR: AURORA_LIVE_OK must be YES" -ForegroundColor Red
        Write-Host "Set it with: `$env:AURORA_LIVE_OK = 'YES'" -ForegroundColor Yellow
        exit 1
    }
    if ($env:AURORA_LIVE -ne "YES") {
        Write-Host "ERROR: AURORA_LIVE must be YES" -ForegroundColor Red
        Write-Host "Set it with: `$env:AURORA_LIVE = 'YES'" -ForegroundColor Yellow
        exit 1
    }
    
    # Set DRY_RUN=false via env override
    $env:DRY_RUN = "false"
    
    Write-Host "  BINANCE_API_KEY:    (set)" -ForegroundColor Green
    Write-Host "  BINANCE_API_SECRET: (set)" -ForegroundColor Green
    Write-Host "  AURORA_LIVE_OK:     YES" -ForegroundColor Green
    Write-Host "  AURORA_LIVE:        YES" -ForegroundColor Green
    Write-Host "  DRY_RUN:            false" -ForegroundColor Green
    Write-Host ""
    
    # Require explicit confirmation
    Write-Host "Type 'CONFIRM LIVE' to proceed with LIVE trading:" -ForegroundColor Yellow
    $confirm = Read-Host
    if ($confirm -ne "CONFIRM LIVE") {
        Write-Host "LIVE mode cancelled." -ForegroundColor Red
        exit 1
    }
    Write-Host "  LIVE mode confirmed." -ForegroundColor Green
}

# Build backend
Write-Host ""
Write-Host "[3/5] Building Rust backend..." -ForegroundColor Yellow
Push-Location "$RepoRoot"
cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Host "ERROR: Backend build failed" -ForegroundColor Red
    Pop-Location
    exit 1
}
Write-Host "  Backend build: OK" -ForegroundColor Green
Pop-Location

# Install dashboard dependencies
Write-Host ""
Write-Host "[4/5] Installing dashboard dependencies..." -ForegroundColor Yellow
Push-Location "$RepoRoot\dashboard_v2"
if (Test-Path "package-lock.json") {
    npm ci --silent
} else {
    npm install --silent
}
if ($LASTEXITCODE -ne 0) {
    Write-Host "ERROR: Dashboard npm install failed" -ForegroundColor Red
    Pop-Location
    exit 1
}
Write-Host "  Dashboard dependencies: OK" -ForegroundColor Green
Pop-Location

# Start services
Write-Host ""
Write-Host "[5/5] Starting services..." -ForegroundColor Yellow

# Set dashboard env var for backend URL
$env:VITE_API_URL = "http://localhost:8080"

# Start backend in background
Write-Host "  Starting backend (cargo run --release)..." -ForegroundColor Cyan
$backendJob = Start-Job -ScriptBlock {
    param($repoRoot, $dryRun, $auroraLive, $auroraLiveOk, $apiKey, $apiSecret)
    Set-Location $repoRoot
    $env:DRY_RUN = $dryRun
    $env:AURORA_LIVE = $auroraLive
    $env:AURORA_LIVE_OK = $auroraLiveOk
    $env:BINANCE_API_KEY = $apiKey
    $env:BINANCE_API_SECRET = $apiSecret
    cargo run --release 2>&1
} -ArgumentList $RepoRoot, $env:DRY_RUN, $env:AURORA_LIVE, $env:AURORA_LIVE_OK, $env:BINANCE_API_KEY, $env:BINANCE_API_SECRET

# Wait a moment for backend to start
Start-Sleep -Seconds 3

# Start dashboard in background
Write-Host "  Starting dashboard (npm run dev)..." -ForegroundColor Cyan
$dashboardJob = Start-Job -ScriptBlock {
    param($dashboardPath, $viteApiUrl)
    Set-Location $dashboardPath
    $env:VITE_API_URL = $viteApiUrl
    npm run dev 2>&1
} -ArgumentList "$RepoRoot\dashboard_v2", $env:VITE_API_URL

# Wait a moment for dashboard to start
Start-Sleep -Seconds 3

# Print URLs
Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "  AURORA Spot Nexus is running!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "  Dashboard URL: http://localhost:5173/dashboard" -ForegroundColor Cyan
Write-Host "  API state:     http://localhost:8080/api/state" -ForegroundColor Cyan
Write-Host ""
Write-Host "  Mode: $Mode" -ForegroundColor $(if ($Mode -eq "live") { "Red" } else { "Green" })
Write-Host ""
Write-Host "Press Ctrl+C to stop both services." -ForegroundColor Yellow
Write-Host ""

# Keep script running and show output
try {
    while ($true) {
        # Check if jobs are still running
        $backendState = (Get-Job -Id $backendJob.Id).State
        $dashboardState = (Get-Job -Id $dashboardJob.Id).State
        
        if ($backendState -eq "Failed" -or $dashboardState -eq "Failed") {
            Write-Host "ERROR: A service has failed" -ForegroundColor Red
            if ($backendState -eq "Failed") {
                Write-Host "Backend output:" -ForegroundColor Red
                Receive-Job -Id $backendJob.Id
            }
            if ($dashboardState -eq "Failed") {
                Write-Host "Dashboard output:" -ForegroundColor Red
                Receive-Job -Id $dashboardJob.Id
            }
            break
        }
        
        Start-Sleep -Seconds 5
    }
}
finally {
    # Cleanup on exit
    Write-Host ""
    Write-Host "Stopping services..." -ForegroundColor Yellow
    Stop-Job -Id $backendJob.Id -ErrorAction SilentlyContinue
    Stop-Job -Id $dashboardJob.Id -ErrorAction SilentlyContinue
    Remove-Job -Id $backendJob.Id -Force -ErrorAction SilentlyContinue
    Remove-Job -Id $dashboardJob.Id -Force -ErrorAction SilentlyContinue
    Write-Host "Services stopped." -ForegroundColor Green
}
