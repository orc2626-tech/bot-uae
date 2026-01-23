# AURORA Spot Nexus Dashboard v2 - Windows PowerShell Runbook
# This script helps you set up and run the dashboard on Windows

# ============================================================================
# PREREQUISITES
# ============================================================================
# 1. Node.js 18+ installed (https://nodejs.org/)
# 2. npm (comes with Node.js)
# 3. Rust backend running on port 8080

Write-Host "============================================" -ForegroundColor Cyan
Write-Host "  AURORA Spot Nexus Dashboard v2 Runbook" -ForegroundColor Cyan
Write-Host "============================================" -ForegroundColor Cyan
Write-Host ""

# ============================================================================
# STEP 1: Check Prerequisites
# ============================================================================
function Check-Prerequisites {
    Write-Host "[1/5] Checking prerequisites..." -ForegroundColor Yellow
    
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
# STEP 2: Install Dependencies
# ============================================================================
function Install-Dependencies {
    Write-Host "[2/5] Installing dependencies..." -ForegroundColor Yellow
    
    # Navigate to dashboard_v2 directory
    $scriptPath = Split-Path -Parent $MyInvocation.MyCommand.Path
    Set-Location $scriptPath
    
    # Install npm packages
    npm install
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "  Dependencies installed successfully!" -ForegroundColor Green
    } else {
        Write-Host "  ERROR: Failed to install dependencies" -ForegroundColor Red
        exit 1
    }
    
    Write-Host ""
}

# ============================================================================
# STEP 3: Verify Backend Connection
# ============================================================================
function Test-BackendConnection {
    Write-Host "[3/5] Checking backend connection..." -ForegroundColor Yellow
    
    try {
        $response = Invoke-WebRequest -Uri "http://localhost:8080/api/ping" -TimeoutSec 5 -ErrorAction Stop
        Write-Host "  Backend is running on port 8080" -ForegroundColor Green
    } catch {
        Write-Host "  WARNING: Backend not responding on port 8080" -ForegroundColor Yellow
        Write-Host "  Make sure the Rust backend is running before using the dashboard" -ForegroundColor Yellow
        Write-Host "  To start the backend: cd .. && cargo run" -ForegroundColor Yellow
    }
    
    Write-Host ""
}

# ============================================================================
# STEP 4: Run Lint Check
# ============================================================================
function Run-LintCheck {
    Write-Host "[4/5] Running lint check..." -ForegroundColor Yellow
    
    npm run lint
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "  Lint check passed!" -ForegroundColor Green
    } else {
        Write-Host "  WARNING: Lint check found issues" -ForegroundColor Yellow
    }
    
    Write-Host ""
}

# ============================================================================
# STEP 5: Start Development Server
# ============================================================================
function Start-DevServer {
    Write-Host "[5/5] Starting development server..." -ForegroundColor Yellow
    Write-Host ""
    Write-Host "============================================" -ForegroundColor Cyan
    Write-Host "  Dashboard will be available at:" -ForegroundColor Cyan
    Write-Host "  http://localhost:5173" -ForegroundColor Green
    Write-Host "============================================" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Press Ctrl+C to stop the server" -ForegroundColor Yellow
    Write-Host ""
    
    npm run dev
}

# ============================================================================
# STEP 6: Build for Production (Optional)
# ============================================================================
function Build-Production {
    Write-Host "Building for production..." -ForegroundColor Yellow
    
    npm run build
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "  Production build created in ./dist" -ForegroundColor Green
    } else {
        Write-Host "  ERROR: Build failed" -ForegroundColor Red
        exit 1
    }
}

# ============================================================================
# MAIN EXECUTION
# ============================================================================

param(
    [switch]$Build,
    [switch]$SkipInstall,
    [switch]$Help
)

if ($Help) {
    Write-Host ""
    Write-Host "Usage: .\RUNBOOK.ps1 [options]" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Options:" -ForegroundColor Yellow
    Write-Host "  -Build        Build for production instead of starting dev server"
    Write-Host "  -SkipInstall  Skip npm install step"
    Write-Host "  -Help         Show this help message"
    Write-Host ""
    Write-Host "Examples:" -ForegroundColor Yellow
    Write-Host "  .\RUNBOOK.ps1              # Full setup and start dev server"
    Write-Host "  .\RUNBOOK.ps1 -SkipInstall # Start without reinstalling deps"
    Write-Host "  .\RUNBOOK.ps1 -Build       # Build for production"
    Write-Host ""
    exit 0
}

# Run the setup steps
Check-Prerequisites

if (-not $SkipInstall) {
    Install-Dependencies
}

Test-BackendConnection
Run-LintCheck

if ($Build) {
    Build-Production
} else {
    Start-DevServer
}

# ============================================================================
# TROUBLESHOOTING
# ============================================================================
<#
Common Issues:

1. "Backend not responding"
   - Make sure the Rust backend is running: cd .. && cargo run
   - Check if port 8080 is available

2. "npm install fails"
   - Try deleting node_modules and package-lock.json, then run npm install again
   - Make sure you have Node.js 18+ installed

3. "Port 5173 already in use"
   - Another process is using the port
   - Kill the process or change the port in vite.config.ts

4. "WebSocket connection failed"
   - Backend must be running for real-time updates
   - Check browser console for CORS errors

5. "Charts not rendering"
   - Make sure all dependencies are installed
   - Check browser console for errors

For more help, see the project README.md or contact the development team.
#>
