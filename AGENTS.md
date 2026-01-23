# AGENTS.md — AI Agent Instructions for AURORA Spot Nexus

> **Purpose**: This file provides comprehensive instructions for AI agents (like Devin, Claude, Cursor, etc.) working on this project.
> **Last Updated**: January 2026
> **Project**: AURORA Spot Nexus — Professional Binance Spot Trading Bot

---

## 🎯 Project Overview

### What is this project?
AURORA Spot Nexus is a **professional-grade algorithmic trading bot** for Binance Spot markets, written in Rust with a web-based dashboard. It implements institutional-level trading strategies including Order Flow Analysis, Session-Based Trading, and strict Risk Management.

### Core Architecture
```
┌─────────────────────────────────────────────────────────────┐
│                    AURORA SPOT NEXUS                        │
├─────────────────────────────────────────────────────────────┤
│  Backend (Rust)           │  Frontend (React/TypeScript)   │
│  ├── Engine               │  ├── Dashboard                 │
│  ├── Strategy             │  ├── Live Trading View         │
│  ├── Execution            │  ├── Trade History             │
│  ├── Risk Management      │  ├── Analytics                 │
│  ├── WebSocket Handler    │  ├── Risk Monitor              │
│  └── REST API             │  └── Settings                  │
└─────────────────────────────────────────────────────────────┘
```

### Trading Direction
- **Long-only**: BUY with USDT → SELL for profit/loss
- **No shorts, no futures, no margin**
- **Spot trading only**

---

## 📁 Repository Structure

```
aurora-spot-nexus/
├── src/
│   ├── main.rs              # Core engine (5000+ lines) - DO NOT refactor without understanding
│   ├── strategy.rs          # Entry decision logic (Gates system)
│   ├── state.rs             # AppState model (shared state)
│   ├── binance_ws.rs        # WebSocket streams handler
│   ├── binance_rest.rs      # REST API client (signed requests)
│   ├── config.rs            # Configuration parsing (TOML)
│   ├── indicators.rs        # Technical indicators (EMA/RSI/ATR)
│   ├── exchange_rules.rs    # Binance trading rules
│   ├── events.rs            # Event buffer for UI
│   ├── web.rs               # HTTP API routes
│   └── ui.rs                # Simple HTML UI (to be replaced)
├── dashboard/               # NEW: React frontend (to be created)
│   ├── src/
│   ├── package.json
│   └── ...
├── config.toml              # Runtime configuration
├── Cargo.toml               # Rust dependencies
├── AGENTS.md                # This file
├── PRD.md                   # Product Requirements Document
└── README.md                # Project documentation
```

---

## 🔧 Technology Stack

### Backend (Existing)
| Technology | Purpose | Version |
|------------|---------|---------|
| Rust | Core language | 2021 Edition |
| Tokio | Async runtime | 1.37+ |
| Axum | Web framework | 0.7+ |
| tokio-tungstenite | WebSocket client | 0.24+ |
| reqwest | HTTP client | 0.12+ |
| serde | Serialization | 1.0+ |
| rust_decimal | Precision math | 1.35+ |

### Frontend (To Be Built)
| Technology | Purpose | Version |
|------------|---------|---------|
| React | UI framework | 18+ |
| TypeScript | Type safety | 5+ |
| TailwindCSS | Styling | 3+ |
| Recharts | Charts | Latest |
| TradingView Lightweight | Price charts | Latest |
| React Query | Data fetching | Latest |

---

## 🚨 Critical Rules for AI Agents

### DO NOT:
1. ❌ **Never expose API keys** in code, logs, or responses
2. ❌ **Never modify core trading logic** without explicit approval
3. ❌ **Never change risk management parameters** without discussion
4. ❌ **Never deploy to production** without human verification
5. ❌ **Never store secrets in git** - use environment variables
6. ❌ **Never break the existing WebSocket connection logic**

### ALWAYS:
1. ✅ **Preserve backward compatibility** with existing API endpoints
2. ✅ **Write tests** for any new functionality
3. ✅ **Document changes** in code comments and PRD
4. ✅ **Use Rust best practices** (clippy, fmt)
5. ✅ **Handle errors gracefully** - trading systems must not panic
6. ✅ **Log important events** using tracing crate

---

## 📊 Existing API Endpoints

### GET Endpoints
```
GET /api/ping              → Health check
GET /api/state             → Full application state (JSON)
GET /api/events            → Recent events buffer
```

### POST Endpoints
```
POST /api/control/runtime  → Update runtime settings
POST /api/control/holding  → Manage holding awareness
POST /api/control/pause    → Pause bot
POST /api/control/resume   → Resume bot
POST /api/control/adopt    → Adopt manual holding
POST /api/control/close    → Close position
POST /api/control/forget   → Forget stale position
POST /api/control/panic    → Emergency stop
```

### WebSocket
```
WS /ws                     → Real-time state updates
```

---

## 🎯 Current Task: Build Professional Dashboard

### Priority 1: Dashboard Pages (React + TypeScript)

#### Page 1: Main Dashboard
```typescript
// Components needed:
- PnLCard (today/week/month/total)
- WinRateCard with chart
- OpenPositionsTable
- RecentSignalsTable
- RiskMeter (drawdown/exposure)
- SessionIndicator (Asia/London/NY)
```

#### Page 2: Live Trading
```typescript
// Components needed:
- PriceChart (TradingView Lightweight)
- OrderFlowPanel (CVD, Delta, Imbalance)
- DepthChart (bid/ask visualization)
- SignalConditionsGrid
- ActiveSessionBadge
```

#### Page 3: Trade History
```typescript
// Components needed:
- TradesTable (filterable, sortable)
- DateRangePicker
- SymbolFilter
- ExportButton (CSV)
- TradeDetailModal
```

#### Page 4: Analytics
```typescript
// Components needed:
- PerformanceChart (equity curve)
- WinLossDistribution (histogram)
- BySymbolBreakdown (pie chart)
- BySessionBreakdown (bar chart)
- HeatmapCalendar (daily P&L)
```

#### Page 5: Risk Monitor
```typescript
// Components needed:
- CircuitBreakerStatus
- DrawdownMeter
- DailyLossLimitBar
- ConsecutiveLossesCounter
- ExposureTable
- RiskEventLog
```

#### Page 6: Settings
```typescript
// Components needed:
- TradingParametersForm
- RiskManagementForm
- SessionConfigForm
- HoldingAwarenessForm
- ApiStatusIndicator
```

---

## 🔌 Data Flow for Dashboard

### Fetching State
```typescript
// Recommended approach
const { data, isLoading, error } = useQuery({
  queryKey: ['state'],
  queryFn: () => fetch('/api/state').then(res => res.json()),
  refetchInterval: 1000, // 1 second polling
});

// Or use WebSocket for real-time
const ws = new WebSocket('ws://localhost:8080/ws');
ws.onmessage = (event) => {
  const state = JSON.parse(event.data);
  updateDashboard(state);
};
```

### State Structure (from /api/state)
```typescript
interface AppState {
  markets: Record<string, MarketTop>;
  positions: Position[];
  runtime: BotRuntime;
  account: AccountSnap;
  manual_holdings: ManualHolding[];
  diagnostics: Diagnostics;
  exposure_summary: ExposureSummary;
}

interface MarketTop {
  symbol: string;
  bid: number;
  ask: number;
  spread_pct: number;
  depth_bid_usdt: number;
  depth_ask_usdt: number;
  imbalance: number;
  buy_usdt_60s: number;
  sell_usdt_60s: number;
  vpin: number;
  vpin_limit: number;
  ema: number;
  ema_15m: number;
  rsi: number;
  atr_pct: number;
  trend_15m_ok: boolean;
  lane: string; // "A" or "B"
  primary_blocker: string;
  // ... more fields
}

interface BotRuntime {
  paused: boolean;
  kill_switch: boolean;
  dry_run: boolean;
  live_trading_enabled: boolean;
  live_allowed: boolean;
  trades_today: number;
  signals_today: number;
  entry_fills_today: number;
  exit_fills_today: number;
  // ... more fields
}
```

---

## 🛠️ Development Commands

### Backend (Rust)
```bash
# Development
cargo run

# Release build
cargo run --release

# With logging
RUST_LOG=info cargo run --release

# Check code
cargo clippy
cargo fmt --check
```

### Frontend (React)
```bash
# Install dependencies
cd dashboard && npm install

# Development server
npm run dev

# Production build
npm run build

# Type checking
npm run type-check
```

---

## 🎨 UI/UX Guidelines

### Color Scheme
```css
/* Primary colors */
--primary-blue: #1a365d;
--primary-dark: #0d1b2a;

/* Status colors */
--profit-green: #10b981;
--loss-red: #ef4444;
--warning-yellow: #f59e0b;
--neutral-gray: #6b7280;

/* Background */
--bg-dark: #111827;
--bg-card: #1f2937;
--bg-hover: #374151;
```

### Typography
```css
/* Fonts */
font-family: 'Inter', 'SF Pro', -apple-system, sans-serif;

/* Sizes */
--text-xs: 0.75rem;
--text-sm: 0.875rem;
--text-base: 1rem;
--text-lg: 1.125rem;
--text-xl: 1.25rem;
--text-2xl: 1.5rem;
```

### Component Style
- Use dark mode as default
- Cards with subtle borders and shadows
- Consistent padding (p-4 or p-6)
- Rounded corners (rounded-lg)
- Smooth transitions (transition-all duration-200)

---

## 🔒 Security Considerations

### Environment Variables (NEVER commit these)
```bash
# Required for live trading
BINANCE_API_KEY=xxx
BINANCE_API_SECRET=xxx
AURORA_LIVE=YES           # Enables live mode
AURORA_LIVE_OK=YES        # Confirms live arming
AURORA_HTTP_ADDR=127.0.0.1:8080
```

### Safe Defaults
- `dry_run: true` - No real orders by default
- `live_trading_enabled: false` - Must be explicitly enabled
- `max_open_positions: 1` - Conservative default

---

## 🧪 Testing Strategy

### Backend Tests
```rust
#[cfg(test)]
mod tests {
    // Unit tests for indicators
    // Unit tests for strategy logic
    // Integration tests for API endpoints
}
```

### Frontend Tests
```typescript
// Component tests with React Testing Library
// E2E tests with Playwright (optional)
```

---

## 📝 Code Style

### Rust
```rust
// Use descriptive variable names
let order_flow_imbalance = (bid_depth - ask_depth) / (bid_depth + ask_depth);

// Document complex logic
/// Calculates the adaptive VPIN limit based on recent flow.
/// Returns a value between vpin_limit_min and vpin_limit_max.
fn calculate_adaptive_vpin_limit(flow: f64, config: &QualityCfg) -> f64 {
    // ...
}

// Handle errors properly
match rest.place_order(&params).await {
    Ok(response) => process_response(response),
    Err(e) => {
        tracing::error!("Order placement failed: {:#}", e);
        return Err(e.into());
    }
}
```

### TypeScript
```typescript
// Use explicit types
interface TradeRow {
  id: string;
  symbol: string;
  side: 'BUY' | 'SELL';
  qty: number;
  price: number;
  pnl?: number;
  timestamp: number;
}

// Use functional components with hooks
const TradeHistory: React.FC = () => {
  const [trades, setTrades] = useState<TradeRow[]>([]);
  // ...
};
```

---

## 🚀 Deployment Notes

### Local Development
```bash
# Start backend
cd aurora-spot-nexus && cargo run --release

# Start frontend (separate terminal)
cd dashboard && npm run dev
```

### Production
- Backend: Compile with `--release`, run on VPS/dedicated server
- Frontend: Build static files, serve via Nginx or from Rust backend
- **Never expose to public internet without authentication**

---

## 📞 Support & Questions

When working on this project:
1. Read the PRD.md for detailed requirements
2. Check existing code patterns before adding new features
3. Test thoroughly in dry_run mode before enabling live trading
4. Document any significant changes

---

## ✅ Completion Checklist

Before marking any task as complete:
- [ ] Code compiles without warnings
- [ ] All tests pass
- [ ] Changes are documented
- [ ] No secrets exposed
- [ ] UI is responsive and accessible
- [ ] Error handling is comprehensive
- [ ] Logging is appropriate

---

*This file should be updated when project structure or guidelines change.*
