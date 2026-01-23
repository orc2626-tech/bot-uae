[CmdletBinding(PositionalBinding=$false)]
param(
  [ValidateSet("trace","debug","info","warn","error")]
  [string]$Log = "info",
  [int]$WaitSeconds = 6,
  [switch]$Force,
  # If set, opens the cargo/bot window (useful for debugging).
  [switch]$ShowWindow,
  # If set, do NOT stop the spawned bot process when preflight refuses (so you can use the UI/API to fix config).
  [switch]$KeepBotOnRefuse,
  # If set, allow running even if positions already exist (e.g. adopted holdings),
  # so we can ARM live and backfill OCO protection.
  [switch]$AllowExistingPositions,
  # Set max_open_positions via control-plane after boot (1 or 2). Default stays safe at 1.
  [ValidateRange(1,2)]
  [int]$MaxOpenPositions = 1,
  # If set, do NOT refuse when exposure limit is already reached; we still allow arming LIVE (useful for OCO backfill on adopted holdings).
  [switch]$AllowBlockedExposure,
  # Professional default: if we detect a manual holding under block policy that would stop trading,
  # we auto-adopt it so the bot can manage it (and then trade a second exposure if max_open_positions=2).
  [bool]$AutoAdoptHoldings = $true,
  # If manual holdings are blocking and max_open_positions is 1, bump to 2 automatically (safer than disabling holding awareness).
  [bool]$AutoBumpMaxOpenPositionsForHoldings = $true,
  # Safety: by default, refuse to run if config.toml max_notional_per_trade is above this amount.
  # Override only if you explicitly accept larger risk.
  [double]$MaxNotionalGuard = 20.0,
  [switch]$AllowLargerNotional,
  # If set, enables the in-UI PANIC button (requires typed phrase too).
  [switch]$EnablePanic
  ,
  # If port 8080 is locked by another process, you can run the bot/UI on a different port (e.g. 8081).
  [int]$Port = 8080
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

Set-Location -Path (Split-Path -Parent $MyInvocation.MyCommand.Path) | Out-Null
Set-Location -Path ".." | Out-Null

if (-not $Force) {
  Write-Host ""
  Write-Host "MICRO LIVE will place REAL orders (max_notional_per_trade from config)." -ForegroundColor Yellow
  Write-Host "To continue, re-run with:  .\\scripts\\run_live_micro.ps1 -Force" -ForegroundColor Yellow
  Write-Host ""
  exit 1
}

# Professional behavior: when -Force is provided, allow proceeding even if exposure is currently at max.
# This is needed to ARM live and to backfill OCO protection for adopted holdings; it does NOT force new entries.
if ($Force -and -not $AllowBlockedExposure) {
  $AllowBlockedExposure = $true
  Write-Host "NOTE: -Force enabled -> implicitly enabling -AllowBlockedExposure (to allow LIVE arming / OCO backfill even if exposure is full)." -ForegroundColor Yellow
}
if ($Force -and -not $AllowExistingPositions) {
  $AllowExistingPositions = $true
  Write-Host "NOTE: -Force enabled -> implicitly enabling -AllowExistingPositions (to allow LIVE arming / OCO backfill even if a position already exists)." -ForegroundColor Yellow
}

# Preflight (static): refuse unsafe max_notional unless explicitly overridden.
try {
  $rawCfg = Get-Content -Raw -Path "config.toml"
  $m = [regex]::Match($rawCfg, "max_notional_per_trade\s*=\s*([0-9]+(\.[0-9]+)?)")
  if ($m.Success) {
    $maxNotional = [double]$m.Groups[1].Value
    if (-not $AllowLargerNotional -and $maxNotional -gt $MaxNotionalGuard) {
      Write-Host ""
      Write-Host ("REFUSED: config.toml max_notional_per_trade={0} > guard={1}. Set it <= {1} OR re-run with -AllowLargerNotional." -f $maxNotional, $MaxNotionalGuard) -ForegroundColor Red
      Write-Host ""
      exit 10
    }
  }
} catch {
  Write-Host ("WARN: Could not read config.toml for notional guard: {0}" -f $_.Exception.Message) -ForegroundColor Yellow
}

# LIVE gates (required by the bot)
$env:AURORA_LIVE_OK = "YES"
$env:AURORA_LIVE = "YES"
$env:RUST_LOG = $Log
if ($EnablePanic) { $env:AURORA_PANIC_OK = "YES" } else { $env:AURORA_PANIC_OK = "" }

Write-Host ""
Write-Host "=== AURORA LIVE MICRO LAUNCH ===" -ForegroundColor Cyan
Write-Host ("cwd: {0}" -f (Get-Location)) -ForegroundColor DarkGray
if ($EnablePanic) {
  Write-Host ("RUST_LOG={0}  AURORA_LIVE_OK=YES  AURORA_LIVE=YES  AURORA_PANIC_OK=YES" -f $Log) -ForegroundColor DarkGray
} else {
  Write-Host ("RUST_LOG={0}  AURORA_LIVE_OK=YES  AURORA_LIVE=YES  AURORA_PANIC_OK=NO" -f $Log) -ForegroundColor DarkGray
}
Write-Host ""

# 1) Kill existing bot process (if any)
Get-Process aurora_spot_nexus -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

# 2) Kill any process listening on the selected port
try {
  $conns = Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction Stop
  $pids = $conns | Select-Object -ExpandProperty OwningProcess -Unique
  foreach ($procId in $pids) { Stop-Process -Id $procId -Force -ErrorAction SilentlyContinue }
} catch {
  $lines = netstat -ano | findstr (":$Port") | findstr "LISTENING"
  if ($lines) {
    $pids2 = $lines | ForEach-Object { ($_ -split "\s+")[-1] } | Sort-Object -Unique
    foreach ($procId in $pids2) { taskkill /PID $procId /F | Out-Null }
  }
}

# Verify port is actually free (otherwise we may not have permission to kill the listener).
$still = netstat -ano | findstr (":$Port") | findstr "LISTENING"
if ($still) {
  Write-Host "" -ForegroundColor Yellow
  Write-Host "REFUSED: port 8080 is still LISTENING after kill attempt (likely Access Denied / elevated process)." -ForegroundColor Red
  Write-Host "Please close the running bot or run PowerShell with elevated privileges, then re-run the script." -ForegroundColor Yellow
  try {
    $pidsStill = $still | ForEach-Object { ($_ -split "\s+")[-1] } | Sort-Object -Unique
    if ($pidsStill -and $pidsStill.Count -gt 0) {
      Write-Host "" -ForegroundColor Yellow
      Write-Host "FIX (run in PowerShell with elevated privileges):" -ForegroundColor Yellow
      foreach ($pid in $pidsStill) {
        Write-Host ("  taskkill /PID {0} /F /T" -f $pid) -ForegroundColor Yellow
      }
    }
  } catch { }
  Write-Host "Details:" -ForegroundColor Yellow
  Write-Host $still -ForegroundColor DarkGray
  exit 21
}

# Start bot in background + write a log file for evidence/ops (recommended)
$ts = Get-Date -Format "yyyyMMdd-HHmmss"
$liveLog = "logs\\live-$ts.log"
New-Item -ItemType Directory -Force -Path "logs" | Out-Null

# Run cargo in a child PowerShell so we can Tee stdout/stderr to a file.
# IMPORTANT:
# - set LIVE env gates inside the child as well (robust across shells)
# - use a dedicated target dir to avoid Windows locking target\\release\\aurora_spot_nexus.exe
$panicEnv = ""
if ($EnablePanic) { $panicEnv = "`$env:AURORA_PANIC_OK='YES'; " }
$cmd = "cd `"$PWD`"; `$env:RUST_LOG=`"$Log`"; `$env:AURORA_LIVE_OK='YES'; `$env:AURORA_LIVE='YES'; `$env:AURORA_HTTP_ADDR='127.0.0.1:$Port'; $panicEnv`$env:CARGO_TARGET_DIR='target_live'; cargo run --release 2>&1 | Tee-Object -FilePath `"$liveLog`""
$winStyle = "Hidden"
if ($ShowWindow) { $winStyle = "Normal" }
$p = Start-Process -PassThru -WindowStyle $winStyle -FilePath powershell -ArgumentList @(
  "-NoProfile","-ExecutionPolicy","Bypass","-Command", $cmd
)
Write-Host ("Started bot (pid={0}). Log: {1}" -f $p.Id, $liveLog) -ForegroundColor DarkGray

Start-Sleep -Seconds $WaitSeconds

function Stop-AuroraBot {
  param([int]$PidToStop, [string]$Why)
  Write-Host ("STOPPING bot (pid={0}) because: {1}" -f $PidToStop, $Why) -ForegroundColor Yellow
  try { Stop-Process -Id $PidToStop -Force -ErrorAction SilentlyContinue } catch { }
  # Best-effort: also kill by name + port in case cargo spawned a child exe.
  try { Get-Process aurora_spot_nexus -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue } catch { }
  try {
    $conns = Get-NetTCPConnection -LocalPort 8080 -State Listen -ErrorAction Stop
    $pids = $conns | Select-Object -ExpandProperty OwningProcess -Unique
    foreach ($procId in $pids) { Stop-Process -Id $procId -Force -ErrorAction SilentlyContinue }
  } catch {
    try {
      $lines = netstat -ano | findstr ":8080" | findstr "LISTENING"
      if ($lines) {
        $pids2 = $lines | ForEach-Object { ($_ -split "\s+")[-1] } | Sort-Object -Unique
        foreach ($procId in $pids2) { taskkill /PID $procId /F | Out-Null }
      }
    } catch { }
  }
}
function Maybe-StopOnRefuse {
  param([string]$Why)
  if ($KeepBotOnRefuse) {
    Write-Host ""
    Write-Host "NOTE: -KeepBotOnRefuse is set -> leaving bot running so you can fix settings in UI/API." -ForegroundColor Yellow
    Write-Host "UI: http://127.0.0.1:8080" -ForegroundColor Yellow
    Write-Host ("Reason: {0}" -f $Why) -ForegroundColor Yellow
    Write-Host ""
    return
  }
  Stop-AuroraBot -PidToStop $p.Id -Why $Why
}

try {
  # Preflight: wait for API (retry) to avoid flaky startup timing.
  $deadline = (Get-Date).AddSeconds(20)
  $raw = $null
  while ((Get-Date) -lt $deadline) {
    try {
  $raw = (Invoke-WebRequest -UseBasicParsing ("http://127.0.0.1:{0}/api/state" -f $Port)).Content
      if ($raw) { break }
    } catch {
      Start-Sleep -Milliseconds 500
    }
  }
  if (-not $raw) { throw "API did not respond on http://127.0.0.1:8080 within 20s." }
  $s = $raw | ConvertFrom-Json
  Write-Host ("API OK. dry_run={0} live_trading_enabled={1} live_allowed={2} reason={3}" -f `
    $s.runtime.dry_run, $s.runtime.live_trading_enabled, $s.runtime.live_allowed, $s.runtime.live_allowed_reason) -ForegroundColor Cyan

  # Optional: set max_open_positions early (so exposure checks reflect the intended runtime).
  if ($MaxOpenPositions -ne $null) {
    try {
      $bodyTmp = @{ max_open_positions = $MaxOpenPositions } | ConvertTo-Json
      Invoke-WebRequest -UseBasicParsing -Method Post `
        -Uri "http://127.0.0.1:8080/api/control/runtime" `
        -ContentType "application/json" `
        -Body $bodyTmp | Out-Null
      Start-Sleep -Milliseconds 300
      $s = ((Invoke-WebRequest -UseBasicParsing "http://127.0.0.1:8080/api/state").Content | ConvertFrom-Json)
    } catch { }
  }

  # Safety: refuse to ARM live if manual holdings exist under block policy, or if positions already exist.
  $mhCount = 0
  if ($s.manual_holdings) { $mhCount = @($s.manual_holdings).Count }
  $posCount = 0
  if ($s.positions) { $posCount = @($s.positions).Count }

  # Exposure awareness: holdings count as exposure. If already at max, bot won't open new positions anyway.
  $exposures = 0
  $maxPos = 1
  if ($s.exposure_summary) {
    $exposures = [int]$s.exposure_summary.exposures
    $maxPos = [int]$s.exposure_summary.max_open_positions
  } else {
    # best-effort fallback (older state)
    $exposures = $posCount + $mhCount
    $maxPos = [int]$s.runtime.max_open_positions
  }

  # Auto-remediation: if holdings are blocking and policy is block, adopt them (managed position) and optionally bump max positions.
  if (($s.runtime.holding_policy -eq "block") -and ($mhCount -gt 0) -and $AutoAdoptHoldings) {
    Write-Host ("AUTO: manual_holdings={0} with holding_policy=block -> queuing Adopt & Manage" -f $mhCount) -ForegroundColor Yellow
    foreach ($h in @($s.manual_holdings)) {
      try {
        $sym = [string]$h.symbol
        if ([string]::IsNullOrWhiteSpace($sym)) { continue }
        $abody = @{ symbol = $sym; place_oco = $true } | ConvertTo-Json
        Invoke-WebRequest -UseBasicParsing -Method Post `
          -Uri "http://127.0.0.1:8080/api/control/adopt" `
          -ContentType "application/json" `
          -Body $abody | Out-Null
      } catch { }
    }
    Start-Sleep -Seconds 2
    $s = ((Invoke-WebRequest -UseBasicParsing "http://127.0.0.1:8080/api/state").Content | ConvertFrom-Json)
    $mhCount = 0
    if ($s.manual_holdings) { $mhCount = @($s.manual_holdings).Count }
    $posCount = 0
    if ($s.positions) { $posCount = @($s.positions).Count }
    if ($s.exposure_summary) {
      $exposures = [int]$s.exposure_summary.exposures
      $maxPos = [int]$s.exposure_summary.max_open_positions
    }
  }

  if (($mhCount -gt 0) -and ($s.runtime.holding_policy -eq "block") -and $AutoBumpMaxOpenPositionsForHoldings -and ($maxPos -lt 2)) {
    Write-Host "AUTO: holdings still present under block policy -> bumping max_open_positions to 2 (to allow trading another symbol)" -ForegroundColor Yellow
    try {
      $bodyTmp = @{ max_open_positions = 2 } | ConvertTo-Json
      Invoke-WebRequest -UseBasicParsing -Method Post `
        -Uri "http://127.0.0.1:8080/api/control/runtime" `
        -ContentType "application/json" `
        -Body $bodyTmp | Out-Null
      $MaxOpenPositions = 2
      Start-Sleep -Milliseconds 300
      $s = ((Invoke-WebRequest -UseBasicParsing "http://127.0.0.1:8080/api/state").Content | ConvertFrom-Json)
      if ($s.exposure_summary) {
        $exposures = [int]$s.exposure_summary.exposures
        $maxPos = [int]$s.exposure_summary.max_open_positions
      }
    } catch { }
  }

  if ($exposures -ge $maxPos) {
    Write-Host ("WARN: exposure limit reached (exposures={0} max_open_positions={1}). New entries will be blocked until exposure decreases. Continuing to allow LIVE arming / OCO backfill." -f $exposures, $maxPos) -ForegroundColor Yellow
  }

  if ($posCount -gt 0 -and -not $AllowExistingPositions) {
    $msg = ("REFUSED: positions already exist ({0}). Close positions first, then re-run. (Or use -AllowExistingPositions to only ARM/backfill OCO)" -f $posCount)
    Write-Host $msg -ForegroundColor Red
    Maybe-StopOnRefuse -Why $msg
    exit 11
  } elseif ($posCount -gt 0 -and $AllowExistingPositions) {
    Write-Host ("WARN: positions already exist ({0}). Continuing because -AllowExistingPositions is set." -f $posCount) -ForegroundColor Yellow
  }
  if (($s.runtime.holding_policy -eq "block") -and ($mhCount -gt 0)) {
    $msg = ("REFUSED: manual_holdings={0} while holding_policy=block. AutoAdoptHoldings={1}. " -f $mhCount, $AutoAdoptHoldings) +
           ("Sell/transfer holdings OR switch policy to warn OR re-run with -AllowBlockedExposure.")
    Write-Host $msg -ForegroundColor Red
    Maybe-StopOnRefuse -Why $msg
    exit 12
  }
  if ($s.account -and $s.account.usdt_free -lt 10) {
    $msg = ("REFUSED: usdt_free too low ({0}). Add USDT or lower max_notional_per_trade." -f $s.account.usdt_free)
    Write-Host $msg -ForegroundColor Red
    Maybe-StopOnRefuse -Why $msg
    exit 13
  }
} catch {
  Write-Host ("API not ready: {0}" -f $_.Exception.Message) -ForegroundColor Red
  Write-Host ("Last log lines from: {0}" -f $liveLog) -ForegroundColor Yellow
  try {
    if (Test-Path $liveLog) { Get-Content -Tail 80 -Path $liveLog }
    else { Write-Host "Log file not found yet (cargo may not have started)." -ForegroundColor Yellow }
  } catch { }
  Maybe-StopOnRefuse -Why "API not ready"
  exit 2
}

try {
  # Arm + disable dry_run via control-plane (safer than editing config and restarting again)
  $body = @{ dry_run = $false; live_trading_enabled = $true; max_open_positions = $MaxOpenPositions } | ConvertTo-Json
  Invoke-WebRequest -UseBasicParsing -Method Post `
    -Uri "http://127.0.0.1:8080/api/control/runtime" `
    -ContentType "application/json" `
    -Body $body | Out-Null

  # live_allowed is computed by the heartbeat task, so poll briefly after ARM.
  $ok = $false
  $last = $null
  for($i=1; $i -le 15; $i++){
    Start-Sleep -Seconds 1
    $raw2 = (Invoke-WebRequest -UseBasicParsing "http://127.0.0.1:8080/api/state").Content
    $s2 = $raw2 | ConvertFrom-Json
    $last = $s2
    if ($s2.runtime.live_allowed) { $ok = $true; break }
  }
  Write-Host ("ARM SENT. dry_run={0} live_trading_enabled={1} live_env_ok={2} live_allowed={3} reason={4}" -f `
    $last.runtime.dry_run, $last.runtime.live_trading_enabled, $last.runtime.live_env_ok, $last.runtime.live_allowed, $last.runtime.live_allowed_reason) -ForegroundColor Green

  if (-not $ok) {
    Write-Host ("REFUSED: live_allowed=false after ARM. Reason: {0}" -f $last.runtime.live_allowed_reason) -ForegroundColor Red
    Write-Host "Fix the reason (usually: Dry Run ON, missing env AURORA_LIVE=YES, missing AURORA_LIVE_OK=YES) then re-run." -ForegroundColor Yellow
    exit 14
  }
Write-Host ("UI: http://127.0.0.1:{0}" -f $Port) -ForegroundColor Green
} catch {
  Write-Host ("ARM FAILED: {0}" -f $_.Exception.Message) -ForegroundColor Red
  Write-Host "Check /api/state runtime.live_allowed_reason and ensure keys + env are correct." -ForegroundColor Yellow
  exit 3
}

