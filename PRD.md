# PRD.md — Product Requirements Document

# AURORA Spot Nexus — Professional Trading Bot

> **Version**: 2.0  
> **Date**: January 2026  
> **Status**: Active Development  
> **Owner**: Project Lead

---

## Table of Contents
1. [Executive Summary](#1-executive-summary)
2. [Product Vision](#2-product-vision)
3. [Target Users](#3-target-users)
4. [System Architecture](#4-system-architecture)
5. [Functional Requirements](#5-functional-requirements)
6. [Trading Strategy Specifications](#6-trading-strategy-specifications)
7. [Risk Management Specifications](#7-risk-management-specifications)
8. [Dashboard Requirements](#8-dashboard-requirements)
9. [API Specifications](#9-api-specifications)
10. [Technical Specifications](#10-technical-specifications)
11. [Configuration Parameters](#11-configuration-parameters)
12. [Testing Requirements](#12-testing-requirements)
13. [Deployment Requirements](#13-deployment-requirements)
14. [Success Metrics](#14-success-metrics)
15. [Timeline & Milestones](#15-timeline--milestones)
16. [Appendix](#16-appendix)

---

## 1. Executive Summary

### 1.1 Product Description
AURORA Spot Nexus is a professional-grade algorithmic trading system for Binance Spot markets. It combines institutional-level Order Flow Analysis, Session-Based Trading strategies, and strict Risk Management to execute automated trades 24/7.

### 1.2 Key Features
- **Order Flow Analysis**: CVD, Delta, VPIN, Imbalance detection
- **Session-Based Trading**: Adapts to Asia/London/NY market sessions
- **Dual-Lane Strategy**: Lane A (Trend-Pullback) + Lane B (Absorption Reversion)
- **Professional Risk Management**: Multiple circuit breakers and exposure limits
- **Real-time Dashboard**: 6-page professional web interface
- **Long-only Spot Trading**: Conservative, no leverage

### 1.3 Goals
| Goal | Target | Timeline |
|------|--------|----------|
| Daily Trade Frequency | 3-15 trades/day | Immediate |
| Win Rate | 55-65% | 30 days |
| Maximum Drawdown | < 10% | Ongoing |
| System Uptime | 99.9% | Ongoing |

---

## 2. Product Vision

### 2.1 Vision Statement
To create a reliable, transparent, and profitable automated trading system that operates with institutional-grade discipline while remaining accessible for individual traders.

### 2.2 Core Principles
1. **Safety First**: Never risk more than defined limits
2. **Transparency**: All decisions logged and visible
3. **Adaptability**: Adjust to market conditions automatically
4. **Simplicity**: Complex strategy, simple interface

### 2.3 What This Is NOT
- ❌ Not a get-rich-quick scheme
- ❌ Not a high-frequency trading system
- ❌ Not a leverage/futures trading bot
- ❌ Not guaranteed to be profitable

---

## 3. Target Users

### 3.1 Primary User
- Individual crypto trader with $500-$10,000 capital
- Comfortable with technology but not a developer
- Wants automated trading with oversight
- Prefers conservative strategies over high-risk speculation

### 3.2 User Needs
| Need | Solution |
|------|----------|
| Monitor trades while away | 24/7 automated execution |
| Avoid emotional trading | Rule-based entry/exit |
| Understand bot decisions | Transparent decision logging |
| Control risk exposure | Multiple safety limits |
| Track performance | Analytics dashboard |

---

## 4. System Architecture

### 4.1 High-Level Architecture
```
┌─────────────────────────────────────────────────────────────────────┐
│                         AURORA SPOT NEXUS                           │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐            │
│  │   BINANCE   │    │    RUST     │    │   REACT     │            │
│  │   EXCHANGE  │◄──►│   BACKEND   │◄──►│  DASHBOARD  │            │
│  └─────────────┘    └─────────────┘    └─────────────┘            │
│        │                   │                   │                   │
│        ▼                   ▼                   ▼                   │
│  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐            │
│  │  WebSocket  │    │   Engine    │    │     UI      │            │
│  │  - Trades   │    │  - Strategy │    │  - Charts   │            │
│  │  - Depth    │    │  - Risk     │    │  - Tables   │            │
│  │  - Klines   │    │  - Execute  │    │  - Forms    │            │
│  └─────────────┘    └─────────────┘    └─────────────┘            │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

### 4.2 Data Flow
```
1. Market Data (Binance WS)
   │
   ▼
2. Data Processing (Indicators: EMA, RSI, ATR, VPIN)
   │
   ▼
3. Strategy Decision (Gates → TryBuy / NoTrade)
   │
   ▼
4. Risk Check (Exposure, Limits, Circuit Breakers)
   │
   ▼
5. Order Execution (LIMIT_MAKER → fallback MARKET → OCO)
   │
   ▼
6. State Update (Positions, Counters, Logs)
   │
   ▼
7. Dashboard Update (WebSocket → React)
```

### 4.3 Module Responsibilities

| Module | File | Responsibility |
|--------|------|----------------|
| Engine | main.rs | Core loop, WS handling, coordination |
| Strategy | strategy.rs | Entry decision logic, gate evaluation |
| State | state.rs | Shared state model, serialization |
| WebSocket | binance_ws.rs | Market & user stream handling |
| REST | binance_rest.rs | Signed API requests, order management |
| Config | config.rs | Configuration parsing, defaults |
| Indicators | indicators.rs | EMA, RSI, ATR calculations |
| Rules | exchange_rules.rs | Tick size, lot size, min notional |
| Events | events.rs | Event buffer for UI |
| Web | web.rs | HTTP API endpoints |
| UI | ui.rs | Simple HTML (to be replaced) |

---

## 5. Functional Requirements

### 5.1 Trading Functions

#### FR-001: Market Data Subscription
```
MUST subscribe to Binance WebSocket streams:
- @bookTicker (best bid/ask)
- @aggTrade (trade executions)
- @depth20@100ms (order book)
- @kline_1m (1-minute candles)
- @kline_15m (15-minute candles)

For symbols: BTCUSDT, ETHUSDT, SOLUSDT
```

#### FR-002: Indicator Calculation
```
MUST calculate and maintain:
- EMA (configurable period, default 20)
- RSI (configurable period, default 14)
- Wilder ATR (configurable period, default 14)
- VPIN (Volume-Synchronized Probability of Informed Trading)
- Order Flow Imbalance
- 15m EMA + Slope for trend filter
```

#### FR-003: Entry Decision
```
MUST evaluate entry gates in order:
1. Kill switch check
2. Pause check
3. Market data availability
4. Indicator warmup
5. 15m trend filter (if enabled)
6. Price vs EMA check
7. Spread limit
8. Depth requirements
9. Flow minimum
10. VPIN limit
11. Deviation threshold
12. RSI filter
13. Confirmation ticks

Result: TryBuy or NoTrade with reason
```

#### FR-004: Order Execution
```
MUST execute orders as follows:
1. Calculate entry price (bid - maker_nudge)
2. Calculate quantity (respect limits)
3. Place LIMIT_MAKER BUY
4. Wait for fill (timeout: entry_fill_timeout_ms)
5. If not filled and fallback enabled:
   a. Cancel maker order
   b. Check slippage guard
   c. Place MARKET BUY if within tolerance
6. Place OCO SELL (TP + SL)
```

#### FR-005: Position Management
```
MUST track positions with:
- Symbol, quantity, entry price
- TP/SL prices
- Stage (WORKING, ENTRY_FILLED, CLOSED)
- Client order IDs
- Open timestamp
- Adopted flag (for manual holdings)
```

#### FR-006: Time-Based Exit
```
MUST implement max_hold_minutes:
1. Check position age on each loop
2. If exceeded:
   a. Attempt to cancel OCO
   b. Place MARKET SELL
   c. Update position stage
```

### 5.2 Risk Management Functions

#### FR-007: Exposure Limits
```
MUST enforce:
- max_open_positions (default: 1)
- max_trades_per_day (default: 20)
- max_notional_per_trade (default: $50)
- min_seconds_between_entries (default: 120)
```

#### FR-008: Circuit Breakers
```
MUST implement:
- Daily loss limit (% of capital)
- Consecutive loss cooldown
- Kill switch (manual emergency stop)
- Spread spike detection
- Unusual volume detection
```

#### FR-009: Holding Awareness
```
MUST detect existing Spot holdings:
- Scan account balances
- Filter by minimum USDT value
- Option to block new buys or warn only
- Support "adopt" to manage existing holdings
```

### 5.3 Dashboard Functions

#### FR-010: Real-time State Display
```
MUST show:
- Current P&L (today, week, month, total)
- Win rate with visual indicator
- Open positions with live P&L
- Recent signals with status
- Risk status (drawdown, exposure)
- Session indicator
```

#### FR-011: Trade History
```
MUST provide:
- Complete trade log
- Date range filtering
- Symbol filtering
- Export to CSV
- Trade detail view
```

#### FR-012: Analytics
```
MUST calculate and display:
- Equity curve chart
- Win/loss distribution
- Performance by symbol
- Performance by session
- Calendar heatmap
```

#### FR-013: Settings Management
```
MUST allow modification of:
- Trading parameters (via API)
- Risk limits (via API)
- Session configuration
- Holding awareness settings
```

---

## 6. Trading Strategy Specifications

### 6.1 Lane A: Trend-Pullback Strategy

#### Entry Conditions
```
1. trend_15m_ok == true (price above 15m EMA)
2. mid < ema_1m (pullback to 1m EMA)
3. dev_below_ema >= dynamic_threshold
4. rsi <= rsi_buy (oversold)
5. spread <= max_spread
6. depth >= min_depth
7. vpin <= vpin_limit
8. flow >= min_flow
```

#### Exit Conditions
```
TP: entry_price * (1 + tp_pct)
SL: entry_price * (1 - sl_stop_pct)
Time: max_hold_minutes exceeded
```

### 6.2 Lane B: Absorption Reversion Strategy

#### Entry Conditions (when trend_15m_ok == false)
```
1. lane_b_enabled == true
2. dev_below_ema15m >= dislocation threshold
3. atr_pct <= atr_cap (volatility not extreme)
4. vpin <= vpin_limit * lane_b_vpin_mult
5. sell_60s <= buy_60s * sell_buy_ratio_max
6. rsi <= lane_b_rsi_micro_max
7. absorption_score >= lane_b_absorb_min_score
   - flow_flip (buy > sell)
   - price_reclaim (mid >= ema)
   - bid_depth_strong (depth >= 1.25x required)
8. Percentile gate (dev15m >= P85 of recent samples)
9. Slope check (ema15m_slope >= lane_b_min_slope)
10. Distance check (close15m not too far below ema15m)
```

### 6.3 Dynamic Threshold Calculation

```rust
// Regime-adaptive threshold (if enabled)
let atr_component = atr_pct * atr_multiplier;
let spread_penalty = spread_pct * spread_penalty_k;
let depth_penalty = if depth_ok { 0.0 } else { depth_penalty_pct };
let session_boost = if is_active_session { session_boost_pct } else { 0.0 };

let dynamic_threshold = atr_component + spread_penalty + depth_penalty - session_boost;
let final_threshold = dynamic_threshold.clamp(thr_floor_pct, thr_cap_pct);
```

### 6.4 Confirmation Ticks
```
To prevent fakeouts:
- Entry signal must persist for N consecutive evaluations
- Default: confirm_ticks = 2
- Resets on any gate failure
```

---

## 7. Risk Management Specifications

### 7.1 Position Sizing

| Capital | Position Size | Risk per Trade |
|---------|--------------|----------------|
| $550 | $20 | $0.30-0.40 |
| $1,000 | $40 | $0.60-0.80 |
| $5,000 | $150 | $2.25-3.00 |
| $10,000 | $300 | $4.50-6.00 |

### 7.2 Stop Loss / Take Profit

| Parameter | Default | Range |
|-----------|---------|-------|
| tp_pct | 1.5% | 1.0% - 3.0% |
| sl_stop_pct | 1.0% | 0.5% - 2.0% |
| sl_limit_extra_pct | 0.1% | 0.05% - 0.2% |

### 7.3 Risk Limits

| Limit | Default | Description |
|-------|---------|-------------|
| max_open_positions | 1 | Maximum concurrent positions |
| max_trades_per_day | 20 | Daily trade cap |
| daily_loss_limit_pct | 5% | Stop trading if reached |
| min_seconds_between_entries | 120 | Cooldown between entries |

### 7.4 Circuit Breaker Rules

```
Circuit Breaker 1: Daily Loss
- Trigger: realized_loss_today >= daily_loss_limit_pct
- Action: Pause bot for 24 hours

Circuit Breaker 2: Consecutive Losses
- Trigger: 3 consecutive losing trades
- Action: 2-hour cooldown

Circuit Breaker 3: Extreme Spread
- Trigger: spread > 0.5%
- Action: Block entries for that symbol

Circuit Breaker 4: Low Liquidity
- Trigger: depth < min_depth_usdt
- Action: Block entries for that symbol
```

### 7.5 Drawdown Recovery

| Drawdown Level | Position Size | Trades/Day |
|----------------|---------------|------------|
| 0% - 3% | 100% | Max |
| 3% - 5% | 75% | Max - 2 |
| 5% - 7% | 50% | Max / 2 |
| > 7% | 25% | 5 only |

---

## 8. Dashboard Requirements

### 8.1 Page Structure

```
Dashboard (6 pages)
├── 1. Main Dashboard (/)
├── 2. Live Trading (/live)
├── 3. Trade History (/history)
├── 4. Analytics (/analytics)
├── 5. Risk Monitor (/risk)
└── 6. Settings (/settings)
```

### 8.2 Page 1: Main Dashboard

#### Layout
```
┌─────────────────────────────────────────────────────────────┐
│  AURORA NEXUS PRO                    [Status] [DRY/LIVE]   │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐          │
│  │  P&L    │ │ Win     │ │ Trades  │ │ Signals │          │
│  │ +$12.50 │ │ Rate    │ │ Today   │ │ Today   │          │
│  │ +2.3%   │ │ 62%     │ │ 8       │ │ 15      │          │
│  └─────────┘ └─────────┘ └─────────┘ └─────────┘          │
├─────────────────────────────────────────────────────────────┤
│  Open Positions                                             │
│  ┌─────────────────────────────────────────────────────┐   │
│  │ BTCUSDT | LONG | 0.0005 | $42,150 | +$0.35 (+1.2%) │   │
│  └─────────────────────────────────────────────────────┘   │
├─────────────────────────────────────────────────────────────┤
│  Recent Signals                    │  Risk Status          │
│  ┌──────────────────────────────┐  │  ┌────────────────┐  │
│  │ 14:32 ETHUSDT TryBuy PASS   │  │  │ Drawdown: 1.2% │  │
│  │ 14:30 BTCUSDT NoTrade RSI   │  │  │ Exposure: 1/1  │  │
│  │ 14:28 SOLUSDT NoTrade VPIN  │  │  │ Daily P&L: +2% │  │
│  └──────────────────────────────┘  │  └────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

#### Components
| Component | Data Source | Update Frequency |
|-----------|-------------|------------------|
| PnLCard | runtime.* | 1 second |
| WinRateCard | calculated | 5 seconds |
| TradesCounter | runtime.trades_today | 1 second |
| SignalsCounter | runtime.signals_today | 1 second |
| PositionsTable | positions[] | 1 second |
| SignalsList | diagnostics.decision_log | 1 second |
| RiskMeter | exposure_summary + runtime | 1 second |

### 8.3 Page 2: Live Trading

#### Layout
```
┌─────────────────────────────────────────────────────────────┐
│  Live Trading                              [Session: LONDON]│
├─────────────────────────────────────────────────────────────┤
│  ┌───────────────────────────────────────────────────────┐ │
│  │                                                       │ │
│  │              PRICE CHART (TradingView)               │ │
│  │                                                       │ │
│  └───────────────────────────────────────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  Order Flow Panel                                           │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐          │
│  │  CVD    │ │  Delta  │ │Imbalance│ │  VPIN   │          │
│  │ +15.2K  │ │ +2.3K   │ │  0.15   │ │  0.42   │          │
│  │   ↑     │ │   ↑     │ │ Bullish │ │   OK    │          │
│  └─────────┘ └─────────┘ └─────────┘ └─────────┘          │
├─────────────────────────────────────────────────────────────┤
│  Entry Conditions (BTCUSDT)                                 │
│  ┌──────────────────────────────────────────────────────┐  │
│  │ ✅ Trend 15m OK    │ ✅ Below EMA    │ ✅ RSI < 65  │  │
│  │ ✅ Spread OK       │ ✅ Depth OK     │ ⚠️ VPIN High │  │
│  │ ✅ Flow OK         │ ❌ Dev < Thr    │ Lane: A      │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

### 8.4 Page 3: Trade History

#### Layout
```
┌─────────────────────────────────────────────────────────────┐
│  Trade History                    [Date Range] [Symbol] 🔍 │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────────────────────────────────────────────────┐│
│  │ Time     │ Symbol  │ Side │ Qty    │ Price  │ P&L     ││
│  │──────────│─────────│──────│────────│────────│─────────││
│  │ 14:32:15 │ BTCUSDT │ BUY  │ 0.0005 │ 42,150 │ -       ││
│  │ 14:45:22 │ BTCUSDT │ SELL │ 0.0005 │ 42,680 │ +$0.26  ││
│  │ 13:15:08 │ ETHUSDT │ BUY  │ 0.015  │ 2,340  │ -       ││
│  │ 13:28:44 │ ETHUSDT │ SELL │ 0.015  │ 2,298  │ -$0.63  ││
│  └─────────────────────────────────────────────────────────┘│
├─────────────────────────────────────────────────────────────┤
│  [← Prev]  Page 1 of 15  [Next →]          [Export CSV]    │
└─────────────────────────────────────────────────────────────┘
```

### 8.5 Page 4: Analytics

#### Layout
```
┌─────────────────────────────────────────────────────────────┐
│  Analytics                                [7D] [30D] [ALL] │
├─────────────────────────────────────────────────────────────┤
│  Equity Curve                                               │
│  ┌─────────────────────────────────────────────────────────┐│
│  │  📈 [Line chart showing cumulative P&L over time]      ││
│  └─────────────────────────────────────────────────────────┘│
├─────────────────────────────────────────────────────────────┤
│  ┌──────────────────────┐  ┌──────────────────────┐        │
│  │ By Symbol            │  │ By Session           │        │
│  │ [Pie Chart]          │  │ [Bar Chart]          │        │
│  │ BTC: 45%             │  │ London: +$8.50       │        │
│  │ ETH: 35%             │  │ NY: +$4.20           │        │
│  │ SOL: 20%             │  │ Asia: +$1.80         │        │
│  └──────────────────────┘  └──────────────────────┘        │
├─────────────────────────────────────────────────────────────┤
│  Win/Loss Distribution                                      │
│  ┌─────────────────────────────────────────────────────────┐│
│  │  [Histogram showing P&L distribution]                  ││
│  └─────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
```

### 8.6 Page 5: Risk Monitor

#### Layout
```
┌─────────────────────────────────────────────────────────────┐
│  Risk Monitor                              [All Systems OK] │
├─────────────────────────────────────────────────────────────┤
│  Circuit Breakers                                           │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐          │
│  │ Daily   │ │ Consec  │ │ Spread  │ │ Volume  │          │
│  │ Loss    │ │ Losses  │ │ Spike   │ │ Alert   │          │
│  │   ✅    │ │   ✅    │ │   ✅    │ │   ✅    │          │
│  │ 1.2%/5% │ │ 0/3     │ │ Normal  │ │ Normal  │          │
│  └─────────┘ └─────────┘ └─────────┘ └─────────┘          │
├─────────────────────────────────────────────────────────────┤
│  Drawdown & Exposure                                        │
│  ┌─────────────────────────────────────────────────────────┐│
│  │ Current Drawdown: 1.2%  [████░░░░░░] 10% max           ││
│  │ Open Exposure:    1/1   [██████████] full              ││
│  │ Daily Trades:     8/20  [████░░░░░░] 40%               ││
│  └─────────────────────────────────────────────────────────┘│
├─────────────────────────────────────────────────────────────┤
│  Risk Events Log                                            │
│  ┌─────────────────────────────────────────────────────────┐│
│  │ 14:32 - Entry blocked: VPIN too high (0.68 > 0.55)     ││
│  │ 13:15 - Position closed: TP hit (+1.5%)                ││
│  │ 12:45 - Cooldown started: 2 consecutive losses         ││
│  └─────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
```

### 8.7 Page 6: Settings

#### Layout
```
┌─────────────────────────────────────────────────────────────┐
│  Settings                                     [Save] [Reset]│
├─────────────────────────────────────────────────────────────┤
│  Trading Parameters                                         │
│  ┌─────────────────────────────────────────────────────────┐│
│  │ Position Size:      [$20    ] USDT                     ││
│  │ Take Profit:        [1.5    ] %                        ││
│  │ Stop Loss:          [1.0    ] %                        ││
│  │ Max Hold Time:      [20     ] minutes                  ││
│  │ Confirm Ticks:      [2      ]                          ││
│  └─────────────────────────────────────────────────────────┘│
├─────────────────────────────────────────────────────────────┤
│  Risk Management                                            │
│  ┌─────────────────────────────────────────────────────────┐│
│  │ Max Open Positions: [1      ]                          ││
│  │ Max Trades/Day:     [20     ]                          ││
│  │ Daily Loss Limit:   [5      ] %                        ││
│  │ Entry Cooldown:     [120    ] seconds                  ││
│  └─────────────────────────────────────────────────────────┘│
├─────────────────────────────────────────────────────────────┤
│  Mode                                                       │
│  ┌─────────────────────────────────────────────────────────┐│
│  │ [🔘] Dry Run (Paper Trading)                           ││
│  │ [⚪] Live Trading (Real Orders)                        ││
│  │                                                         ││
│  │ ⚠️ Live trading requires AURORA_LIVE=YES environment  ││
│  └─────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
```

---

## 9. API Specifications

### 9.1 REST Endpoints

#### GET /api/state
```json
{
  "markets": {
    "BTCUSDT": {
      "symbol": "BTCUSDT",
      "bid": 42150.50,
      "ask": 42151.20,
      "spread_pct": 0.0017,
      "depth_bid_usdt": 125000,
      "depth_ask_usdt": 118000,
      "imbalance": 0.029,
      "buy_usdt_60s": 45000,
      "sell_usdt_60s": 38000,
      "vpin": 0.42,
      "vpin_limit": 0.55,
      "ema": 42180.30,
      "ema_15m": 42050.00,
      "ema_15m_slope_pct": 0.08,
      "rsi": 48.5,
      "atr_pct": 0.35,
      "trend_15m_ok": true,
      "lane": "A",
      "primary_blocker": "PASS",
      "dev_below_ema_pct": 0.07,
      "final_threshold_pct": 0.55
    }
  },
  "positions": [],
  "runtime": {
    "paused": false,
    "kill_switch": false,
    "dry_run": true,
    "live_trading_enabled": false,
    "live_allowed": false,
    "live_allowed_reason": "dry_run=true",
    "trades_today": 8,
    "signals_today": 15,
    "entry_fills_today": 8,
    "exit_fills_today": 7,
    "last_decision": "NO_TRADE",
    "last_reason": "DEV < THR"
  },
  "account": {
    "usdt_free": 532.50,
    "btc_free": 0.0005,
    "eth_free": 0.015
  },
  "diagnostics": {
    "server_time_utc": "2026-01-22T14:32:15Z",
    "last_market_tick_age_ms": 150,
    "market_ws_connected": true,
    "decision_log": []
  },
  "exposure_summary": {
    "exposures": 1,
    "bot_positions": 1,
    "manual_holdings": 0,
    "max_open_positions": 1
  }
}
```

#### POST /api/control/runtime
```json
// Request
{
  "paused": false,
  "live_trading_enabled": true
}

// Response
{
  "success": true,
  "message": "Runtime updated"
}
```

### 9.2 WebSocket /ws

```javascript
// Connection
const ws = new WebSocket('ws://localhost:8080/ws');

// Message format (same as /api/state)
ws.onmessage = (event) => {
  const state = JSON.parse(event.data);
  // Full AppState object
};
```

---

## 10. Technical Specifications

### 10.1 Backend Requirements

| Requirement | Specification |
|-------------|---------------|
| Language | Rust 2021 Edition |
| Async Runtime | Tokio 1.37+ |
| Web Framework | Axum 0.7+ |
| WebSocket | tokio-tungstenite 0.24+ |
| HTTP Client | reqwest 0.12+ |
| Serialization | serde 1.0+ |
| Precision Math | rust_decimal 1.35+ |

### 10.2 Frontend Requirements

| Requirement | Specification |
|-------------|---------------|
| Framework | React 18+ |
| Language | TypeScript 5+ |
| Build Tool | Vite |
| Styling | TailwindCSS 3+ |
| Charts | Recharts + TradingView Lightweight |
| State Management | React Query + Context |
| Routing | React Router 6+ |

### 10.3 Performance Requirements

| Metric | Target |
|--------|--------|
| API Response Time | < 100ms |
| WebSocket Latency | < 50ms |
| Dashboard Refresh | 1 second |
| Memory Usage | < 512MB |
| CPU Usage (idle) | < 5% |

---

## 11. Configuration Parameters

### 11.1 Bot Configuration (config.toml)

```toml
[app]
http_addr = "127.0.0.1:8080"

[binance]
rest_base = "https://api.binance.com"
market_ws_base = "wss://stream.binance.com:9443"
ws_api_base = "wss://ws-api.binance.com:443/ws-api/v3"
api_key_env = "BINANCE_API_KEY"
api_secret_env = "BINANCE_API_SECRET"

[bot]
symbols = ["BTCUSDT", "ETHUSDT", "SOLUSDT"]
max_open_positions = 1
max_trades_per_day = 20
min_seconds_between_entries = 120
entry_timeout_ms = 30000
entry_fill_timeout_ms = 10000
allow_taker_entry = true
max_hold_minutes = 20
fallback_to_market = true
max_slippage_bps = 25.0
dry_run = true
live_trading_enabled = false
max_notional_per_trade = 50.0
daily_loss_limit_pct = 5.0
paused = false
maker_nudge_pct = 0.00005
recv_window_ms = 5000
holding_awareness_enabled = true
holding_min_usdt_value = 20.0
holding_block_mode = "BlockNewBuys"

[strategy]
ema_period = 20
rsi_period = 14
rsi_buy = 65.0
confirm_ticks = 2
trend_15m_enabled = true
trend_15m_ema_period = 50
trend_15m_min_slope_pct = 0.0
trend_15m_buffer_pct = 0.40
ema_pullback_band_pct = 0.30
min_deviation_pct = 0.0045
max_deviation_pct = 0.015
tp_pct = 0.015
sl_stop_pct = 0.01
sl_limit_extra_pct = 0.001
regime_adaptive_enabled = true
atr_period = 14
atr_multiplier = 1.2
atr_fallback_pct = 0.25
thr_floor_pct = 0.35
thr_cap_pct = 1.50
spread_penalty_k = 8.0
depth_penalty_pct = 0.05
liq_penalty_k = 0.5
session_boost_pct = 0.10
session_boost_enabled = true

# Lane B settings
lane_b_enabled = true
lane_b_dislocation_mult = 1.6
lane_b_min_dislocation_pct = 0.25
lane_b_atr_cap_pct = 0.12
lane_b_vpin_mult = 0.80
lane_b_sell_buy_ratio_max = 1.15
lane_b_absorb_min_score = 2
lane_b_quantile_enabled = true
lane_b_quantile_p = 0.85

[quality]
max_spread_pct = 0.001
min_depth_usdt = 15000.0
min_depth_usdt_btc = 50000.0
min_depth_usdt_eth = 30000.0
depth_levels = 20
vpin_window = 50
max_vpin = 0.65
vpin_adaptive_enabled = true
vpin_limit_min = 0.55
vpin_limit_max = 0.75
vpin_flow_scale_usdt = 20000.0
min_imbalance = 0.05
max_vpin_for_entry = 0.25
min_flow_usdt_60s = 3000.0
vpin_bucket_usdt_btc = 5000.0
vpin_bucket_usdt_eth = 2000.0
```

---

## 12. Testing Requirements

### 12.1 Unit Tests

| Module | Tests Required |
|--------|----------------|
| indicators.rs | EMA calculation, RSI calculation, ATR calculation |
| strategy.rs | Gate evaluation, decision logic |
| exchange_rules.rs | Price/qty quantization, min checks |

### 12.2 Integration Tests

| Test | Description |
|------|-------------|
| API endpoints | All endpoints return correct data |
| WebSocket | Connection and message handling |
| Order flow | Full trade lifecycle |

### 12.3 Paper Trading Validation

Before live trading:
- [ ] 7 days of dry_run without errors
- [ ] Win rate > 50%
- [ ] No unexpected behavior
- [ ] All circuit breakers tested

---

## 13. Deployment Requirements

### 13.1 Environment Variables

```bash
# Required
BINANCE_API_KEY=your_api_key
BINANCE_API_SECRET=your_api_secret

# Optional
AURORA_LIVE=YES           # Enable live mode
AURORA_LIVE_OK=YES        # Confirm live arming
AURORA_HTTP_ADDR=0.0.0.0:8080
RUST_LOG=info
```

### 13.2 System Requirements

| Resource | Minimum | Recommended |
|----------|---------|-------------|
| CPU | 2 cores | 4 cores |
| RAM | 1 GB | 2 GB |
| Storage | 10 GB | 50 GB |
| Network | 10 Mbps | 100 Mbps |
| OS | Linux/Windows | Linux (Ubuntu 22.04) |

### 13.3 Security

- Never expose dashboard to public internet without auth
- Use firewall to restrict access
- Rotate API keys periodically
- Monitor for unauthorized access

---

## 14. Success Metrics

### 14.1 Technical Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Uptime | 99.9% | Monitoring |
| API Latency | < 100ms | Logging |
| Error Rate | < 0.1% | Logging |
| Memory Leaks | None | Profiling |

### 14.2 Trading Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Trade Frequency | 3-15/day | Daily count |
| Win Rate | 55-65% | Trade history |
| Profit Factor | > 1.3 | P&L analysis |
| Max Drawdown | < 10% | Equity curve |

---

## 15. Timeline & Milestones

### Phase 1: Dashboard Foundation (Week 1-2)
- [ ] React project setup
- [ ] API integration layer
- [ ] Basic routing
- [ ] Main dashboard page

### Phase 2: Core Pages (Week 3-4)
- [ ] Live trading page
- [ ] Trade history page
- [ ] Analytics page

### Phase 3: Risk & Settings (Week 5)
- [ ] Risk monitor page
- [ ] Settings page
- [ ] All API integrations

### Phase 4: Polish & Testing (Week 6)
- [ ] UI/UX refinement
- [ ] Performance optimization
- [ ] Testing & bug fixes
- [ ] Documentation

---

## 16. Appendix

### A. Glossary

| Term | Definition |
|------|------------|
| CVD | Cumulative Volume Delta - difference between buy and sell volume |
| VPIN | Volume-Synchronized Probability of Informed Trading |
| EMA | Exponential Moving Average |
| RSI | Relative Strength Index |
| ATR | Average True Range |
| OCO | One-Cancels-the-Other order type |
| TP | Take Profit |
| SL | Stop Loss |
| Lane A | Trend-Pullback strategy |
| Lane B | Absorption Reversion strategy |

### B. References

- Binance Spot API Documentation: https://binance-docs.github.io/apidocs/spot/en/
- TradingView Lightweight Charts: https://tradingview.github.io/lightweight-charts/
- React Documentation: https://react.dev/
- TailwindCSS: https://tailwindcss.com/

### C. Change Log

| Version | Date | Changes |
|---------|------|---------|
| 1.0 | 2025-12 | Initial PRD |
| 2.0 | 2026-01 | Added dashboard requirements, Lane B details |

---

*This document is the source of truth for AURORA Spot Nexus development.*
