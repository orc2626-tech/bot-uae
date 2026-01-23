# AURORA Spot Nexus - End-to-End Windows PowerShell Runbook
# This script sets up and runs BOTH the Rust backend AND the React dashboard

# ============================================================================
# PREREQUISITES
# ============================================================================
# 1. Rust toolchain installed (https://rustup.rs/)
# 2. Node.js 18+ installed (https://nodejs.org/)
# 3. Environment variables set (optional for DRY_RUN mode):
#    - BINANCE_API_KEY
#    - BINANCE_API_SECRET

Write-Host "============================================" -ForegroundColor Cyan
Write-Host "  AURORA Spot Nexus - End-to-End Setup" -ForegroundColor Cyan
Write-Host "============================================" -ForegroundColor Cyan
Write-Host ""

# ============================================================================
# CONFIGURATION
# ============================================================================
$BACKEND_PORT = 8080
$DASHBOARD_PORT = 5173
$REPO_ROOT = Split-Path -Parent $MyInvocation.MyCommand.Path

# ============================================================================
# STEP 1: Check Prerequisites
# ============================================================================
function Check-Prerequisites {
    Write-Host "[1/6] Checking prerequisites..." -ForegroundColor Yellow
    
    # Check Rust
    try {
        $rustVersion = rustc --version
        Write-Host "  Rust: $rustVersion" -ForegroundColor Green
    } catch {
        Write-Host "  ERROR: Rust not found. Please install from https://rustup.rs/" -ForegroundColor Red
        exit 1
    }
    
    # Check Cargo
    try {
        $cargoVersion = cargo --version
        Write-Host "  Cargo: $cargoVersion" -ForegroundColor Green
    } catch {
        Write-Host "  ERROR: Cargo not found." -ForegroundColor Red
        exit 1
    }
    
    # Check Node.js
    try {
        $nodeVersion = node --version
        Write-Host "  Node.js: $nodeVersion" -ForegroundColor Green
    } catch {
        Write-Host "  ERROR: Node.js not found. Please install from https://nodejs.org/" -ForegroundColor Red
        exit 1
    }
    
    # Check npm
    try {
        $npmVersion = npm --version
        Write-Host "  npm: $npmVersion" -ForegroundColor Green
    } catch {
        Write-Host "  ERROR: npm not found." -ForegroundColor Red
        exit 1
    }
    
    Write-Host ""
}

# ============================================================================
# STEP 2: Check Environment Variables
# ============================================================================
function Check-Environment {
    Write-Host "[2/6] Checking environment variables..." -ForegroundColor Yellow
    
    $apiKey = $env:BINANCE_API_KEY
    $apiSecret = $env:BINANCE_API_SECRET
    
    if ($apiKey -and $apiSecret) {
        Write-Host "  BINANCE_API_KEY: Set (hidden)" -ForegroundColor Green
        Write-Host "  BINANCE_API_SECRET: Set (hidden)" -ForegroundColor Green
    } else {
        Write-Host "  WARNING: Binance API keys not set" -ForegroundColor Yellow
        Write-Host "  Bot will run in DRY_RUN mode (no real trades)" -ForegroundColor Yellow
        Write-Host "  To set keys: `$env:BINANCE_API_KEY = 'your_key'" -ForegroundColor Gray
    }
    
    # Check live trading gates (should be OFF by default)
    $liveOk = $env:AURORA_LIVE_OK
    $live = $env:AURORA_LIVE
    
    if ($liveOk -eq "YES" -and $live -eq "YES") {
        Write-Host "  WARNING: Live trading gates are ENABLED!" -ForegroundColor Red
        Write-Host "  Set AURORA_LIVE_OK and AURORA_LIVE to disable live trading" -ForegroundColor Red
    } else {
        Write-Host "  Live trading: DISABLED (safe)" -ForegroundColor Green
    }
    
    Write-Host ""
}

# ============================================================================
# STEP 3: Build Backend
# ============================================================================
function Build-Backend {
    Write-Host "[3/6] Building Rust backend..." -ForegroundColor Yellow
    
    Set-Location $REPO_ROOT
    
    # Run cargo build
    cargo build --release
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "  Backend built successfully!" -ForegroundColor Green
    } else {
        Write-Host "  ERROR: Backend build failed" -ForegroundColor Red
        exit 1
    }
    
    Write-Host ""
}

# ============================================================================
# STEP 4: Install Dashboard Dependencies
# ============================================================================
function Install-DashboardDeps {
    Write-Host "[4/6] Installing dashboard dependencies..." -ForegroundColor Yellow
    
    Set-Location "$REPO_ROOT\dashboard_v2"
    
    npm install
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "  Dashboard dependencies installed!" -ForegroundColor Green
    } else {
        Write-Host "  ERROR: Failed to install dashboard dependencies" -ForegroundColor Red
        exit 1
    }
    
    Write-Host ""
}

# ============================================================================
# STEP 5: Run Lint Checks
# ============================================================================
function Run-LintChecks {
    Write-Host "[5/6] Running lint checks..." -ForegroundColor Yellow
    
    # Backend lint (clippy)
    Set-Location $REPO_ROOT
    Write-Host "  Running cargo clippy..." -ForegroundColor Gray
    cargo clippy -- -D warnings 2>$null
    if ($LASTEXITCODE -ne 0) {
        Write-Host "  WARNING: Clippy found warnings (non-blocking)" -ForegroundColor Yellow
    } else {
        Write-Host "  Cargo clippy: OK" -ForegroundColor Green
    }
    
    # Dashboard lint
    Set-Location "$REPO_ROOT\dashboard_v2"
    Write-Host "  Running npm lint..." -ForegroundColor Gray
    npm run lint
    if ($LASTEXITCODE -eq 0) {
        Write-Host "  Dashboard lint: OK" -ForegroundColor Green
    } else {
        Write-Host "  WARNING: Dashboard lint found issues" -ForegroundColor Yellow
    }
    
    Write-Host ""
}

# ============================================================================
# STEP 6: Start Services
# ============================================================================
function Start-Services {
    Write-Host "[6/6] Starting services..." -ForegroundColor Yellow
    Write-Host ""
    Write-Host "============================================" -ForegroundColor Cyan
    Write-Host "  Starting AURORA Spot Nexus" -ForegroundColor Cyan
    Write-Host "============================================" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "  Backend:   http://localhost:$BACKEND_PORT" -ForegroundColor Green
    Write-Host "  Dashboard: http://localhost:$DASHBOARD_PORT" -ForegroundColor Green
    Write-Host "  API State: http://localhost:$BACKEND_PORT/api/state" -ForegroundColor Gray
    Write-Host ""
    Write-Host "============================================" -ForegroundColor Cyan
    Write-Host ""
    
    # Start backend in background
    Write-Host "Starting backend..." -ForegroundColor Yellow
    Set-Location $REPO_ROOT
    $backendJob = Start-Job -ScriptBlock {
        param($path)
        Set-Location $path
        cargo run --release
    } -ArgumentList $REPO_ROOT
    
    # Wait for backend to start
    Write-Host "Waiting for backend to start..." -ForegroundColor Gray
    Start-Sleep -Seconds 5
    
    # Check if backend is running
    try {
        $response = Invoke-WebRequest -Uri "http://localhost:$BACKEND_PORT/api/ping" -TimeoutSec 10 -ErrorAction Stop
        Write-Host "Backend started successfully!" -ForegroundColor Green
    } catch {
        Write-Host "WARNING: Backend may not be ready yet. Check the backend window." -ForegroundColor Yellow
    }
    
    # Start dashboard in foreground
    Write-Host ""
    Write-Host "Starting dashboard..." -ForegroundColor Yellow
    Write-Host "Press Ctrl+C to stop all services" -ForegroundColor Yellow
    Write-Host ""
    
    Set-Location "$REPO_ROOT\dashboard_v2"
    npm run dev
    
    # Cleanup when dashboard stops
    Write-Host ""
    Write-Host "Stopping backend..." -ForegroundColor Yellow
    Stop-Job $backendJob -ErrorAction SilentlyContinue
    Remove-Job $backendJob -ErrorAction SilentlyContinue
}

# ============================================================================
# ALTERNATIVE: Start in Separate Terminals
# ============================================================================
function Start-SeparateTerminals {
    Write-Host "Starting services in separate terminals..." -ForegroundColor Yellow
    Write-Host ""
    
    # Start backend in new terminal
    Start-Process powershell -ArgumentList "-NoExit", "-Command", "cd '$REPO_ROOT'; cargo run --release"
    
    # Wait a moment
    Start-Sleep -Seconds 2
    
    # Start dashboard in new terminal
    Start-Process powershell -ArgumentList "-NoExit", "-Command", "cd '$REPO_ROOT\dashboard_v2'; npm run dev"
    
    Write-Host "============================================" -ForegroundColor Cyan
    Write-Host "  Services started in separate terminals" -ForegroundColor Cyan
    Write-Host "============================================" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "  Backend:   http://localhost:$BACKEND_PORT" -ForegroundColor Green
    Write-Host "  Dashboard: http://localhost:$DASHBOARD_PORT" -ForegroundColor Green
    Write-Host ""
    Write-Host "Close the terminal windows to stop the services." -ForegroundColor Yellow
}

# ============================================================================
# BACKEND ONLY
# ============================================================================
function Start-BackendOnly {
    Write-Host "Starting backend only..." -ForegroundColor Yellow
    
    Set-Location $REPO_ROOT
    cargo run --release
}

# ============================================================================
# DASHBOARD ONLY
# ============================================================================
function Start-DashboardOnly {
    Write-Host "Starting dashboard only..." -ForegroundColor Yellow
    Write-Host "Make sure the backend is running on port $BACKEND_PORT" -ForegroundColor Yellow
    Write-Host ""
    
    Set-Location "$REPO_ROOT\dashboard_v2"
    npm run dev
}

# ============================================================================
# RUN TESTS
# ============================================================================
function Run-Tests {
    Write-Host "Running tests..." -ForegroundColor Yellow
    
    # Backend tests
    Set-Location $REPO_ROOT
    Write-Host ""
    Write-Host "Running backend tests (cargo test)..." -ForegroundColor Yellow
    cargo test
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "Backend tests: PASSED" -ForegroundColor Green
    } else {
        Write-Host "Backend tests: FAILED" -ForegroundColor Red
    }
    
    Write-Host ""
}

# ============================================================================
# MAIN EXECUTION
# ============================================================================

param(
    [switch]$Backend,
    [switch]$Dashboard,
    [switch]$Separate,
    [switch]$Test,
    [switch]$SkipBuild,
    [switch]$Help
)

if ($Help) {
    Write-Host ""
    Write-Host "Usage: .\RUNBOOK_E2E.ps1 [options]" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Options:" -ForegroundColor Yellow
    Write-Host "  -Backend     Start backend only"
    Write-Host "  -Dashboard   Start dashboard only (backend must be running)"
    Write-Host "  -Separate    Start backend and dashboard in separate terminals"
    Write-Host "  -Test        Run all tests"
    Write-Host "  -SkipBuild   Skip the build step"
    Write-Host "  -Help        Show this help message"
    Write-Host ""
    Write-Host "Examples:" -ForegroundColor Yellow
    Write-Host "  .\RUNBOOK_E2E.ps1              # Full setup and start both services"
    Write-Host "  .\RUNBOOK_E2E.ps1 -Separate    # Start in separate terminal windows"
    Write-Host "  .\RUNBOOK_E2E.ps1 -Backend     # Start backend only"
    Write-Host "  .\RUNBOOK_E2E.ps1 -Dashboard   # Start dashboard only"
    Write-Host "  .\RUNBOOK_E2E.ps1 -Test        # Run all tests"
    Write-Host ""
    Write-Host "Environment Variables:" -ForegroundColor Yellow
    Write-Host "  BINANCE_API_KEY      Your Binance API key"
    Write-Host "  BINANCE_API_SECRET   Your Binance API secret"
    Write-Host "  AURORA_LIVE_OK=YES   Enable live trading gate 1 (DANGEROUS)"
    Write-Host "  AURORA_LIVE=YES      Enable live trading gate 2 (DANGEROUS)"
    Write-Host ""
    Write-Host "Default Mode:" -ForegroundColor Yellow
    Write-Host "  DRY_RUN=true (no real trades)"
    Write-Host "  live_trading_enabled=false"
    Write-Host ""
    exit 0
}

# Run the setup steps
Check-Prerequisites
Check-Environment

if ($Test) {
    Run-Tests
    exit 0
}

if (-not $SkipBuild) {
    Build-Backend
    Install-DashboardDeps
}

Run-LintChecks

if ($Backend) {
    Start-BackendOnly
} elseif ($Dashboard) {
    Start-DashboardOnly
} elseif ($Separate) {
    Start-SeparateTerminals
} else {
    Start-Services
}

# ============================================================================
# TROUBLESHOOTING
# ============================================================================
<#
Common Issues:

1. "Rust/Cargo not found"
   - Install Rust from https://rustup.rs/
   - Restart your terminal after installation

2. "Node.js/npm not found"
   - Install Node.js from https://nodejs.org/
   - Restart your terminal after installation

3. "Backend build fails"
   - Make sure you have the latest Rust: rustup update
   - Check for missing dependencies in Cargo.toml

4. "Dashboard won't start"
   - Delete node_modules and package-lock.json
   - Run: npm install

5. "Can't connect to backend"
   - Make sure backend is running on port 8080
   - Check firewall settings

6. "WebSocket connection failed"
   - Backend must be running for real-time updates
   - Check browser console for CORS errors

7. "Live trading not working"
   - Set AURORA_LIVE_OK=YES and AURORA_LIVE=YES
   - Set live_trading_enabled=true in config.toml
   - ARM the bot from the dashboard UI

SAFETY NOTES:
- Default mode is DRY_RUN (no real trades)
- Live trading requires BOTH env gates + explicit arming
- Never commit API keys to git
- Start with small amounts ($550) before scaling

For more help, see the project README.md
#>
