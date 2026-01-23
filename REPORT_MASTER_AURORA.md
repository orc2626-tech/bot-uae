# Project Master Report — AURORA (Spot) Nexus

**Project**: `aurora-spot-nexus` (Rust, Binance Spot, long-only)  
**Generated**: 2026-01-20  
**Audience**: External expert reviewer (profitability + 24/7 LIVE readiness)  
**Hard constraint**: No auth/login/password added; local dashboard only.

---

## 0) Executive Summary (one page)

### What is the system?
**AURORA Spot Nexus** is a Binance Spot **long-only** trading bot (BUY with USDT, SELL to exit) with a local, single-page dashboard. It consumes Binance market data via WebSocket, computes indicators + market microstructure metrics, decides entries via a gate-ordered strategy (Lane A/B), executes via REST (maker → taker fallback), and keeps its internal state reconciled with REST truth.

### Trading philosophy (high level)
- **Lane A (Trend/Pullback)**: active when 15m trend is OK; allows controlled pullback entries near EMA with tightened RSI when price is slightly above EMA (pullback band).
- **Lane B (Absorption/Reversion)**: active when 15m trend is not OK; requires “dislocation” + absorption confirmation (flow flip / price reclaim / bid depth strong), and uses **micro sizing overrides** to reduce risk.

### Current status (verifiable, same process)
**Evidence files (saved snapshots)**:
- `/api/state`: `logs/state-20260120-180633.json`
- `config.toml snapshot`: `logs/config-20260120-180408.toml`
- last 200 log lines (current run): `logs/run-tail200-20260120-180644.log`

**LIVE readiness** (from `logs/state-20260120-180633.json`):
- `runtime.dry_run=true`
- `runtime.live_trading_enabled=false`
- `runtime.live_allowed=false`
- `runtime.live_allowed_reason="Live trading DISARMED"`
- `positions=[]`, `trades_today=0`, **but** `signals_today=2` (WOULD_BUY)

**Top blockers (last ~60m rolling counts)**:
- Global: `LANE_B_SLOPE`, `LANE_B_P85`, `LANE_B_DIST15M`, `VPIN`, `DEPTH`, `NO_BOOKTICKER`, plus `PASS`.
- Per-symbol: ETH dominated by `LANE_B_SLOPE/LANE_B_DIST15M/DEPTH`; BTC dominated by `LANE_B_P85/VPIN/PASS`.

### Three biggest current risks + mitigations
1) **Multi-instance / arming confusion**
   - Mitigation: use `diagnostics.instance_id` in `/api/state` + follow a strict runbook (kill old instance on 8080 before starting).
2) **Lane B calibration risk (mean reversion into downtrend)**
   - Mitigation: keep crash-mode hard block; keep micro overrides micro; calibrate thresholds with conservative KPIs (fills/day, drawdown, slippage, error rate).
3) **Execution safety (OCO cancellation + time-exit sell)**
   - Mitigation: confirm-cancel via openOrders before market sell; sell free qty only; do not mark closing unless sell request succeeded; reconcile loop.

---

## 1) Architecture Overview

### Components (files)
- **Bot engine / orchestration**: `src/main.rs`
- **Strategy decision gates + Lane A/B**: `src/strategy.rs`
- **State schema exposed to UI**: `src/state.rs`
- **Binance REST client**: `src/binance_rest.rs`
- **Binance WS client (market + user stream)**: `src/binance_ws.rs`
- **Axum API server**: `src/web.rs`
- **Local dashboard (single page)**: `src/ui.rs`
- **UI event buffer**: `src/events.rs`
- **Exchange rules + quantization**: `src/exchange_rules.rs`
- **Config model/defaults**: `src/config.rs` + `config.toml`

### ASCII data + order flow
```
 Binance WS (market streams)                 Binance WS API (user stream)
 bookTicker/aggTrade/kline(1m,15m)/depth     executionReport + heartbeat
              |                                         |
              v                                         v
        WsEvent::Market                           WsEvent::User/UserHeartbeat
              \                                         /
               \                                       /
                v                                     v
          +----------------------------------------------------+
          |                Bot Engine (src/main.rs)            |
          | - handle_market: updates MarketTop + indicators     |
          | - strategy::decide: gates -> Decision               |
          | - try_trade: DRY_RUN vs REST order placement        |
          | - time-exit + reconcile loops (REST truth)          |
          +-------------------+--------------------------------+
                              |
                              v
                      AppState (RwLock)
                              |
                              v
               +-------------------------------+
               | Axum (src/web.rs + src/ui.rs) |
               | GET /api/state, /api/ping     |
               | POST /api/control/*           |
               | WS /ws/state                  |
               +---------------+---------------+
                               |
                               v
                    Browser UI (single page)
```

---

## 2) Trading Lifecycle (Flow)

### 2.1 Data ingestion
- Market WS combined streams include:
  - `@bookTicker`, `@aggTrade`, `@kline_1m`, `@kline_15m`, `@depth20@100ms`
  - Implemented in: `src/binance_ws.rs` (`run_market_streams`)
- User stream uses WS API signature subscription with an internal heartbeat event:
  - Implemented in: `src/binance_ws.rs` (`run_user_stream_wsapi`)

### 2.2 Indicator seeding (startup)
- On startup, before WS, bot seeds indicators from REST klines:
  - `GET /api/v3/klines?symbol=<>&interval=1m&limit>=200`
  - `GET /api/v3/klines?symbol=<>&interval=15m&limit>=200`
- Purpose: avoid “cold-start” where EMA/RSI/ATR are ~0 and bot sits for hours.
- Implemented in: `src/main.rs` (search: “Seed indicators from REST klines”)

### 2.3 Decision pipeline (gate order / FIRST blocker)
Core gate order is implemented in `src/strategy.rs` (`decide(cfg, rt, m)`):
- KILL / PAUSE
- bookTicker present (`NO_BOOKTICKER`)
- indicators ready (`WARMUP`)
- 15m trend warmup/block/slope: `TREND15M_WARMUP`, `TREND15M_BLOCK`, `TREND15M_SLOPE`
- long-only price relation to EMA (or pullback band): `ABOVE_EMA` / `RSI_TREND`
- spread (`SPREAD`)
- depth entry-side (`DEPTH_BID` and optionally `DEPTH_ASK` if taker fallback allowed)
- flow minimum (`FLOW`)
- VPIN (`VPIN` with adaptive limit)
- deviation vs threshold:
  - if `strategy.regime_adaptive_enabled=true`, uses `m.final_threshold_pct`
  - else uses `strategy.min_deviation_pct`
- Lane B: dislocation / quantile gate / absorption confirmation, plus micro override rules

### 2.4 Entry execution
- Maker-first entry:
  - `LIMIT_MAKER` at bid (or adjusted) via `POST /api/v3/order` (REST)
  - Implemented in: `src/binance_rest.rs` (`place_limit_maker`)
- Maker → taker fallback:
  - If not filled within `bot.entry_fill_timeout_ms`, cancel maker and place `MARKET` for remaining qty
  - **Needs confirmation**: full details are implemented in `try_trade()` in `src/main.rs` (not fully quoted here).

### 2.5 OCO/OTOCO (TP/SL)
- Uses `/api/v3/orderList/otoco`:
  - working BUY + pending OCO SELL (TP/SL)
  - Implemented in: `src/binance_rest.rs` (`place_otoco`)
- Position tracking uses client order ids stored in `src/state.rs::Position`.

### 2.6 Exit
#### TP/SL fills
- Handled via user stream `executionReport` (implementation in `src/main.rs`; reviewer should audit fill transitions and counters).

#### Time-exit (max_hold_minutes)
Time-exit lifecycle (from `src/main.rs`):
1) Cancel the OCO list (`cancel_order_list`)
2) Confirm cancellation via `get_open_orders(symbol)` within a **4s timeout**
3) If SELL orders remain → `TIME_EXIT_SAFE_BLOCK` (no market sell)
4) Else, sell **only free qty** from `/api/v3/account` (`get_account()`) to avoid -2010 / locked qty
5) Market sell (`place_market_sell`)
6) If market sell fails: log full error and do **not** mark `CLOSING_TIME`.

### 2.7 Reconciliation (REST truth)
- A periodic reconcile loop runs at startup and every 7s to:
  - fetch account balances
  - fetch openOrders
  - update per-symbol truth fields in `/api/state` (base_free/locked/total, open orders counts)
  - correct stuck positions when WS misses events
- Implemented in: `src/main.rs` (`reconcile_once(...)` + spawn loop).

---

## 3) Risk & Safety Controls

### Core risk limits (runtime-configured)
From `config.toml` snapshot (`logs/config-20260120-180408.toml`):
- `bot.max_open_positions` (default 1; UI can clamp 1..2)
- `bot.max_trades_per_day`
- `bot.min_seconds_between_entries`
- `bot.max_notional_per_trade`
- `bot.max_hold_minutes` (time-exit)

### Holding awareness (Spot exposure)
Policy fields:
- `runtime.holding_awareness_enabled`
- `runtime.holding_min_usdt_value`
- `runtime.holding_policy` = `"block"` or `"warn"`
Controls:
- `POST /api/control/holding` (`src/web.rs`)
Behavior:
- **Never auto-sells holdings**. It only blocks/warns on new BUY decisions.

### Live locks (two-step)
1) UI arming requires env `AURORA_LIVE_OK=YES`:
   - `POST /api/control/runtime` with `live_trading_enabled=true` will be rejected without that env.
2) Live allowed requires:
   - `runtime.live_trading_enabled=true`
   - `runtime.dry_run=false`
   - env `AURORA_LIVE=YES`
   - and (if `bot.live_enabled=true`) env `AURORA_LIVE_OK=YES`

---

## 4) Observability & Diagnostics

### /api/state endpoint
Implemented in `src/web.rs`:
- `GET /api/state` returns a cloned `AppState` JSON with timeouts (2s lock + 2s serialization).
- `GET /api/ping` returns `ok` (quick liveness check).

### Key fields (examples)
From `src/state.rs`:
- `markets.<sym>.atr_pct` and `markets.<sym>.final_threshold_pct` are explicit keys.
- `markets.<sym>.why_not`, `primary_blocker`, `secondary_blockers`
- `diagnostics.instance_id` helps detect stale/mixed instances.
- `diagnostics.last_market_tick_age_ms`, `last_user_event_age_ms`, `heartbeat_seq`
- `diagnostics.blocker_counts_60m` and `_by_symbol`
- `runtime.last_decision`, `runtime.last_reason`, `signals_today`, `trades_today`

### Heartbeat logging
Every ~10 seconds, a single heartbeat log line is emitted (anti “dead logs”).

### Blocker counts meaning
- Counts are based on the **first failing gate** from `strategy::decide()` sampled at ~1Hz.

---

## 5) Platform / UI (Local Dashboard)

### UI features (single page)
Implemented in `src/ui.rs`:
- Controls: Pause/Resume/Kill; Max open positions; Dry Run; Live arming + Apply
- Status panel: Dry run, live allowed, reason, counters, last decision
- Account summary
- Manual holdings panel:
  - shows holdings; policy controls; warning/block banner
  - includes “Adopt & Manage” actions (control-plane)
- Open positions table

### Control-plane endpoints (no auth)
Implemented in `src/web.rs`:
- `POST /api/control/runtime` (max positions, dry_run, live_trading_enabled)
- `POST /api/control/holding` (enabled/min_usdt/policy)
- `POST /api/control/adopt` (queue adopt request)
- `POST /api/control/pause`, `/resume`, `/kill`

---

## 6) Configuration & Deployment

### Primary configuration
- `config.toml` (example snapshot: `logs/config-20260120-180408.toml`)
- Environment:
  - `BINANCE_API_KEY`, `BINANCE_API_SECRET`
  - `AURORA_LIVE_OK=YES` (arming gate)
  - `AURORA_LIVE=YES` (live allow gate)
  - `RUST_LOG=info`

### Windows run pattern (recommended)
- Use a tee’d log file so evidence exists:
  - `cargo run --release 2>&1 | Tee-Object -FilePath logs/run-<ts>.log`

**Known ops issue**: port 8080 conflict yields `os error 10048`. Old instances must be killed before restart.

---

## 7) Current State Snapshot (mandatory attachments)

### 7.1 Full /api/state
- `logs/state-20260120-180633.json`

### 7.2 config.toml snapshot
- `logs/config-20260120-180408.toml`

### 7.3 Last 200 log lines (current run)
- `logs/run-tail200-20260120-180644.log`

### 7.4 Blocker counts (last ~60m)
- Inside `/api/state`:
  - `diagnostics.blocker_counts_60m`
  - `diagnostics.blocker_counts_60m_by_symbol`

### 7.5 Live state
- In `/api/state.runtime`:
  - `dry_run`, `live_trading_enabled`, `live_allowed`, `live_allowed_reason`, `live_trading`

---

## 8) Known Issues & Root-Cause Hypotheses

### “No trades”
Two primary causes to distinguish:
1) **Intentional DRY_RUN**: signals occur as `WOULD_BUY` but no orders are sent.
2) **Gate blocking**: persistent blockers (e.g., `LANE_B_SLOPE`, `VPIN`, `DEPTH`) prevent TRY_BUY.

### Binance -2010 errors
**Unknown / Needs confirmation** for the current run: no -2010 evidence in `logs/run-tail200-20260120-180644.log`.  
Reviewer should audit:
- entry maker price logic
- affordability clamp
- time-exit sell error logging

### Stuck exposure / mismatch
Mitigations exist:
- reconcile loop (REST truth)
- time-exit confirm-cancel + sell-free-only + SAFE_BLOCK
Reviewer should test restart scenarios and WS-drop scenarios.

---

## 9) Improvement Backlog (prioritized)

### Quick wins (hours–1 day)
- Add explicit “LIVE checklist” UI panel (env gates + arming state + dry_run) to remove operator confusion.
- Reduce non-actionable build warnings (dead_code/unused fields) or document them clearly.
- Add a “snapshot exporter” button (writes `/api/state` + tail log) for easy incident evidence.

### Medium (2–7 days)
- Backtest/replay harness (log market frames → strategy decisions) for calibration without risking LIVE.
- Lane B calibration for BTC/ETH:
  - tune slope thresholds and micro sizing
  - verify crash-mode behavior with stress tests

### Big upgrades (2+ weeks)
- Production deployment packaging:
  - Windows service / Linux systemd unit
  - log rotation + retention policy
  - health watchdog (restart on stalled ticks)
- Add performance metrics:
  - realized/unrealized PnL, slippage, win-rate, expectancy, drawdown

---

## 10) Proof of Readiness (24h LIVE runbook)

### Runbook steps
1) Ensure no old process is listening on 8080.
2) Start in DRY_RUN, verify:
   - `GET /api/ping` == `ok`
   - `diagnostics.last_market_tick_age_ms` stays low
   - blockers/decision_log are updating
3) Arm LIVE safely:
   - set env `AURORA_LIVE_OK=YES`
   - in UI: set Live Trading = ARMED, Dry Run = OFF
   - set env `AURORA_LIVE=YES` and restart if needed
4) Monitor:
   - heartbeat logs (`aurora_heartbeat`)
   - decision_log transitions (WOULD_BUY → TRY_BUY → BUY_* → OCO)
   - positions + open orders truth

### KPIs (must be added/verified)
**Needs confirmation**: Some KPIs require additional instrumentation (PnL/slippage). Minimum:
- entry_fills_today / exit_fills_today
- errors/hour
- no-trade longest duration vs blocker breakdown

---

## Unknown / Needs Confirmation
- No `.git` directory found in this workspace → cannot provide commit hash/diff provenance.
- Exact “slippage guard” enforcement during MARKET fallback is not proven by the attached snapshots; requires auditing `try_trade()` logic.
- Full PnL / performance reporting is not present in `/api/state` as of the current evidence set.

