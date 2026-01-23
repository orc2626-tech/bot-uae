# Security Policy

## Secrets Management

**NEVER commit API keys, secrets, or credentials to version control.**

### Required Environment Variables

| Variable | Purpose | Required For |
|----------|---------|--------------|
| `BINANCE_API_KEY` | Binance API key | Trading (DRY_RUN or LIVE) |
| `BINANCE_API_SECRET` | Binance API secret | Trading (DRY_RUN or LIVE) |
| `AURORA_LIVE_OK` | First LIVE gate | LIVE trading only |
| `AURORA_LIVE` | Second LIVE gate | LIVE trading only |

### How to Set Environment Variables

**Windows PowerShell (session only):**
```powershell
$env:BINANCE_API_KEY = "your_key"
$env:BINANCE_API_SECRET = "your_secret"
```

**Windows PowerShell (persistent):**
```powershell
[Environment]::SetEnvironmentVariable("BINANCE_API_KEY", "your_key", "User")
[Environment]::SetEnvironmentVariable("BINANCE_API_SECRET", "your_secret", "User")
```

**Linux/macOS:**
```bash
export BINANCE_API_KEY="your_key"
export BINANCE_API_SECRET="your_secret"
```

### Using .env Files

1. Copy `.env.example` to `.env`
2. Fill in your credentials
3. **NEVER commit `.env` to git** (it's in .gitignore)

## Binance API Key Security

When creating your Binance API key:

1. **Enable only required permissions:**
   - Enable: "Spot & Margin Trading"
   - Disable: "Enable Withdrawals" (critical!)
   - Disable: "Enable Futures"

2. **Set IP whitelist:**
   - Restrict to your server/PC IP address
   - This prevents key misuse if leaked

3. **Rotate keys regularly:**
   - Create new keys periodically
   - Delete old keys after rotation

## LIVE Trading Gates

LIVE trading requires ALL of the following:

1. `BINANCE_API_KEY` and `BINANCE_API_SECRET` set
2. `AURORA_LIVE_OK=YES` (first safety gate)
3. `AURORA_LIVE=YES` (second safety gate)
4. `dry_run=false` in config.toml
5. `live_trading_enabled=true` in config.toml
6. User confirmation in RUNBOOK_WINDOWS_LIVE.ps1

**Default behavior is DRY_RUN=true (no real orders).**

## Reporting Security Issues

If you discover a security vulnerability, please:

1. Do NOT open a public issue
2. Contact the maintainers privately
3. Allow time for a fix before disclosure

## Files That Should NEVER Be Committed

- `.env` (contains secrets)
- `*.pem`, `*.key` (private keys)
- `credentials.json`
- Any file containing API keys or passwords
