param(
  [ValidateSet("trace","debug","info","warn","error")]
  [string]$Log = "info",
  [int]$Port = 8080
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

Set-Location -Path (Split-Path -Parent $MyInvocation.MyCommand.Path) | Out-Null
Set-Location -Path ".." | Out-Null

# Safety: ensure child process cannot place live orders even if user has system env vars set.
# (We only clear AURORA_LIVE; arming still requires AURORA_LIVE_OK and control-plane.)
$env:AURORA_LIVE = ""

# 1) Kill existing bot process (if any)
Get-Process aurora_spot_nexus -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

# 2) Kill any process listening on selected port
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

$still = netstat -ano | findstr (":$Port") | findstr "LISTENING"
if ($still) {
  Write-Host ""
  Write-Host "REFUSED: port 8080 is still LISTENING after kill attempt (likely Access Denied / elevated process)." -ForegroundColor Red
  Write-Host "Please close the running bot or run PowerShell with elevated privileges, then re-run." -ForegroundColor Yellow
  Write-Host $still -ForegroundColor DarkGray
  exit 21
}

$env:RUST_LOG = $Log
 # Use a dedicated target dir to avoid Windows locking target\\release\\aurora_spot_nexus.exe
$env:CARGO_TARGET_DIR = "target_dry"
$env:AURORA_HTTP_ADDR = "127.0.0.1:$Port"

Write-Host ("Starting DRY_RUN (no real orders). UI: http://127.0.0.1:{0}" -f $Port) -ForegroundColor Cyan
cargo run --release

