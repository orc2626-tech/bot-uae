# AURORA Spot Nexus

<div align="center">

![AURORA Logo](https://img.shields.io/badge/AURORA-Spot%20Nexus-blue?style=for-the-badge&logo=bitcoin&logoColor=white)
Setup branch for Devin
**Professional Binance Spot Trading Bot**

[![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust)](https://www.rust-lang.org/)
[![React](https://img.shields.io/badge/React-18-blue?logo=react)](https://react.dev/)
[![TypeScript](https://img.shields.io/badge/TypeScript-5-blue?logo=typescript)](https://www.typescriptlang.org/)
[![License](https://img.shields.io/badge/License-Private-red)](LICENSE)

</div>

---

## 📋 Table of Contents

- [Overview](#-overview)
- [Features](#-features)
- [Architecture](#-architecture)
- [Quick Start](#-quick-start)
- [Configuration](#-configuration)
- [Dashboard](#-dashboard)
- [Trading Strategy](#-trading-strategy)
- [Risk Management](#-risk-management)
- [API Reference](#-api-reference)
- [Development](#-development)
- [Troubleshooting](#-troubleshooting)
- [Disclaimer](#-disclaimer)

---

## 🎯 Overview

AURORA Spot Nexus is a **professional-grade algorithmic trading system** for Binance Spot markets. It combines institutional-level strategies with strict risk management to execute automated trades 24/7.

### Key Highlights

| Feature | Description |
|---------|-------------|
| **Order Flow Analysis** | VPIN, CVD, Delta, Imbalance detection |
| **Dual-Lane Strategy** | Trend-Pullback (A) + Absorption Reversion (B) |
| **Risk Management** | Circuit breakers, exposure limits, drawdown control |
| **Real-time Dashboard** | 6-page professional web interface |
| **Long-only Trading** | Conservative, no leverage, Spot only |

---

## ✨ Features

### Trading Engine
- ✅ Real-time WebSocket data (trades, depth, klines)
- ✅ Technical indicators (EMA, RSI, Wilder ATR)
- ✅ Order Flow metrics (VPIN, CVD, Imbalance)
- ✅ Multi-timeframe analysis (1m + 15m)
- ✅ Session-based trading (Asia/London/NY)

### Execution
- ✅ LIMIT_MAKER entries (maker fees)
- ✅ Fallback to MARKET with slippage guard
- ✅ OCO exits (Take Profit + Stop Loss)
- ✅ Time-based exits (max hold time)
- ✅ OTOCO support

### Risk Management
- ✅ Position limits
- ✅ Daily trade limits
- ✅ Daily loss limits
- ✅ Entry cooldowns
- ✅ Circuit breakers
- ✅ Holding awareness

### Dashboard (In Development)
- 📊 Main Dashboard - P&L, positions, signals
- 📈 Live Trading - Charts, order flow, conditions
- 📜 Trade History - Full log with filters
- 📉 Analytics - Performance charts
- ⚠️ Risk Monitor - Circuit breakers, exposure
- ⚙️ Settings - Configuration management

---

## 🏗 Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    AURORA SPOT NEXUS                        │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  ┌─────────────────┐         ┌─────────────────┐          │
│  │     BINANCE     │◄───────►│   RUST BACKEND  │          │
│  │   (Exchange)    │         │                 │          │
│  │                 │         │  ┌───────────┐  │          │
│  │  - REST API     │         │  │  Engine   │  │          │
│  │  - WebSocket    │         │  ├───────────┤  │          │
│  │  - User Stream  │         │  │  Strategy │  │          │
│  │                 │         │  ├───────────┤  │          │
│  └─────────────────┘         │  │  Risk Mgmt│  │          │
│                              │  ├───────────┤  │          │
│                              │  │  Execution│  │          │
│                              │  └───────────┘  │          │
│                              └────────┬────────┘          │
│                                       │                    │
│                                       ▼                    │
│                              ┌─────────────────┐          │
│                              │ REACT DASHBOARD │          │
│                              │                 │          │
│                              │  - Real-time    │          │
│                              │  - Charts       │          │
│                              │  - Analytics    │          │
│                              │  - Settings     │          │
│                              └─────────────────┘          │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

---

## 🚀 Quick Start

### Prerequisites

- Rust 1.75+ ([Install](https://rustup.rs/))
- Node.js 20+ ([Install](https://nodejs.org/))
- Binance Account with API keys

### 1. Clone Repository

```bash
git clone https://github.com/your-repo/aurora-spot-nexus.git
cd aurora-spot-nexus
```

### 2. Configure Environment

```bash
# Create .env file
cp .env.example .env

# Edit with your API keys
nano .env
```

```env
BINANCE_API_KEY=your_api_key_here
BINANCE_API_SECRET=your_api_secret_here
RUST_LOG=info
```

### 3. Configure Trading Parameters

```bash
# Edit config.toml
nano config.toml
```

### 4. Build & Run Backend

```bash
# Development
cargo run

# Production
cargo build --release
./target/release/aurora_spot_nexus
```

### 5. Run Dashboard (Optional)

```bash
cd dashboard_v2
npm install
npm run dev
```

### 6. Access Dashboard

Open http://localhost:5173 in your browser.

---

## ⚙️ Configuration

### config.toml Structure

```toml
[app]
http_addr = "127.0.0.1:8080"

[binance]
rest_base = "https://api.binance.com"
market_ws_base = "wss://stream.binance.com:9443"
api_key_env = "BINANCE_API_KEY"
api_secret_env = "BINANCE_API_SECRET"

[bot]
symbols = ["BTCUSDT", "ETHUSDT", "SOLUSDT"]
max_open_positions = 1
max_trades_per_day = 20
max_notional_per_trade = 50.0
dry_run = true                    # Set to false for live trading

[strategy]
ema_period = 20
rsi_period = 14
rsi_buy = 65.0
tp_pct = 0.015                    # 1.5% take profit
sl_stop_pct = 0.01                # 1.0% stop loss

[quality]
max_spread_pct = 0.001
min_depth_usdt = 15000.0
max_vpin = 0.65
```

### Environment Variables

| Variable | Required | Description |
|----------|----------|-------------|
| `BINANCE_API_KEY` | Yes | Your Binance API key |
| `BINANCE_API_SECRET` | Yes | Your Binance API secret |
| `AURORA_LIVE` | No | Set to `YES` to enable live mode |
| `AURORA_LIVE_OK` | No | Set to `YES` to confirm live arming |
| `AURORA_HTTP_ADDR` | No | Override HTTP listen address |
| `RUST_LOG` | No | Log level (info, debug, trace) |

---

## 📊 Dashboard

### Pages

| Page | Description | Status |
|------|-------------|--------|
| **Main Dashboard** | P&L overview, positions, signals | 🔄 In Progress |
| **Live Trading** | Real-time charts, order flow | 🔄 In Progress |
| **Trade History** | Complete trade log | 🔄 In Progress |
| **Analytics** | Performance analysis | 🔄 In Progress |
| **Risk Monitor** | Circuit breakers, exposure | 🔄 In Progress |
| **Settings** | Configuration management | 🔄 In Progress |

### Screenshots

*Coming soon*

---

## 📈 Trading Strategy

### Lane A: Trend-Pullback

**When:** 15m trend is bullish (price above 15m EMA)

**Entry Conditions:**
1. Price pulled back below 1m EMA
2. Deviation from EMA exceeds threshold
3. RSI is not overbought
4. Order flow conditions met
5. Quality filters passed

### Lane B: Absorption Reversion

**When:** 15m trend is bearish but showing absorption signs

**Entry Conditions:**
1. Significant dislocation from 15m EMA
2. Absorption score ≥ 2 (flow flip, price reclaim, depth)
3. VPIN within acceptable range
4. Volatility not extreme
5. Percentile gate passed (dev15m ≥ P85)

### Exit Strategy

- **Take Profit:** Configurable percentage (default 1.5%)
- **Stop Loss:** Configurable percentage (default 1.0%)
- **Time Exit:** Maximum hold time (default 20 minutes)

---

## ⚠️ Risk Management

### Position Limits

| Parameter | Default | Description |
|-----------|---------|-------------|
| `max_open_positions` | 1 | Maximum concurrent positions |
| `max_trades_per_day` | 20 | Daily trade limit |
| `max_notional_per_trade` | $50 | Maximum position size |

### Circuit Breakers

| Breaker | Trigger | Action |
|---------|---------|--------|
| Daily Loss | ≥ 5% | Pause 24 hours |
| Consecutive Losses | 3 trades | 2-hour cooldown |
| Spread Spike | > 0.5% | Block entries |
| Low Depth | < min_depth | Block entries |

### Safety Features

- **Dry Run Mode:** Test without real orders (default)
- **Live Lock:** Requires explicit environment variable
- **Kill Switch:** Emergency stop via API/UI
- **Slippage Guard:** Blocks bad market entries

### LIVE Trading Checklist (5 Steps)

Before enabling LIVE trading, complete this checklist:

1. **Set environment variables:**
   ```powershell
   $env:BINANCE_API_KEY = "your_key"
   $env:BINANCE_API_SECRET = "your_secret"
   $env:AURORA_LIVE_OK = "YES"
   $env:AURORA_LIVE = "YES"
   ```
2. **Run connectivity check:** `cargo run -- --check-binance`
3. **Run LIVE runbook:** `.\RUNBOOK_WINDOWS_LIVE.ps1`
4. **Type `CONFIRM LIVE`** when prompted
5. **Verify dashboard shows:** `dry_run: false` and `live_allowed: true`

**Note:** config.toml keeps `dry_run = true` by default for safety. The RUNBOOK sets `DRY_RUN=false` via environment variable to enable LIVE mode without editing config files.

The system will validate: no testnet URLs, API keys valid, account has trading permission, SPOT account type, and symbols are tradeable.

---

## 📡 API Reference

### GET Endpoints

```
GET /api/ping          → { "status": "ok" }
GET /api/state         → Full AppState JSON
GET /api/events        → Recent events buffer
```

### POST Endpoints

```
POST /api/control/runtime   → Update runtime settings
POST /api/control/pause     → Pause trading
POST /api/control/resume    → Resume trading
POST /api/control/adopt     → Adopt manual holding
POST /api/control/close     → Close position
POST /api/control/panic     → Emergency stop
```

### WebSocket

```
WS /ws                 → Real-time state updates
```

### Example: Get State

```bash
curl http://localhost:8080/api/state | jq
```

### Example: Pause Bot

```bash
curl -X POST http://localhost:8080/api/control/pause
```

---

## 🛠 Development

### Prerequisites

```bash
# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Node.js (for dashboard)
# Use nvm or download from nodejs.org
```

### Backend Development

```bash
# Run with hot reload (cargo-watch)
cargo install cargo-watch
cargo watch -x run

# Run tests
cargo test

# Check code quality
cargo clippy
cargo fmt
```

### Dashboard Development

```bash
cd dashboard_v2
npm install
npm run dev          # Development server
npm run build        # Production build
npm run lint         # ESLint check
```

### Project Structure

```
aurora-spot-nexus/
├── src/
│   ├── main.rs           # Engine core
│   ├── strategy.rs       # Entry logic
│   ├── state.rs          # State model
│   ├── binance_ws.rs     # WebSocket
│   ├── binance_rest.rs   # REST API
│   ├── config.rs         # Configuration
│   ├── indicators.rs     # Technical indicators
│   ├── exchange_rules.rs # Binance rules
│   ├── events.rs         # Event buffer
│   ├── web.rs            # HTTP routes
│   ├── sessions.rs       # Session-based trading
│   ├── risk.rs           # Risk management
│   ├── order_flow.rs     # Order flow analysis
│   └── sim_feed.rs       # Simulation market feed
├── dashboard_v2/         # React TypeScript frontend
├── config.toml           # Configuration
├── Cargo.toml            # Rust dependencies
├── RUNBOOK_WINDOWS_DRYRUN.ps1  # Windows DRY_RUN setup
├── RUNBOOK_WINDOWS_LIVE.ps1    # Windows LIVE setup
├── SECURITY.md           # Security guidelines
├── AGENTS.md             # AI agent instructions
├── PRD.md                # Requirements document
├── TASKS.md              # Development tasks
└── README.md             # This file
```

---

## 🔧 Troubleshooting

### Common Issues

#### "Timestamp for this request is outside of the recvWindow"
```bash
# Time sync issue. The bot auto-syncs, but you can force it:
# Check your system clock is accurate
```

#### "-2010 Order rejected"
```
Possible causes:
- Insufficient balance
- LOT_SIZE filter (quantity too small)
- MIN_NOTIONAL filter (value too small)
- Order would immediately match (LIMIT_MAKER)
```

#### "WebSocket disconnected"
```
The bot auto-reconnects. If persistent:
- Check internet connection
- Check Binance status
- Check firewall settings
```

#### "No trades happening"
```
Check /api/state for:
- runtime.paused (should be false)
- runtime.dry_run (if true, check signals_today)
- markets.BTCUSDT.primary_blocker (shows why no entry)
```

### Logs

```bash
# Enable detailed logging
RUST_LOG=debug cargo run

# Log to file
RUST_LOG=info cargo run 2>&1 | tee bot.log
```

---

## ⚠️ Disclaimer

**IMPORTANT: Read Before Using**

1. **No Profit Guarantee:** This software does not guarantee profits. Trading cryptocurrencies involves significant risk.

2. **Test First:** Always test thoroughly in dry_run mode before enabling live trading.

3. **Use at Your Own Risk:** The developers are not responsible for any financial losses.

4. **Not Financial Advice:** This software is a tool, not financial advice. Consult a professional before trading.

5. **Security:** Never share your API keys. Use IP whitelist on Binance. The bot only needs trade permissions, not withdrawal.

---

## 📜 License

Private - All Rights Reserved

---

## 🤝 Contributing

See [AGENTS.md](AGENTS.md) for AI agent guidelines and [TASKS.md](TASKS.md) for current development tasks.

---

<div align="center">

**Built with ❤️ using Rust & React**

[Report Bug](https://github.com/your-repo/issues) · [Request Feature](https://github.com/your-repo/issues)

</div>
