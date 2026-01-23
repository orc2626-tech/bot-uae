# TASKS.md — Development Tasks for Devin.ai

> **Project**: AURORA Spot Nexus  
> **Priority**: High → Medium → Low  
> **Estimated Time**: 6 weeks

---

## 🎯 Mission Statement

Build a professional React/TypeScript dashboard for the existing Rust trading bot backend. The dashboard should provide real-time monitoring, trade history, analytics, and configuration management.

---

## 📋 Task Overview

| Phase | Tasks | Priority | Est. Time |
|-------|-------|----------|-----------|
| 1 | Project Setup & Foundation | 🔴 High | 3 days |
| 2 | Main Dashboard Page | 🔴 High | 4 days |
| 3 | Live Trading Page | 🔴 High | 5 days |
| 4 | Trade History Page | 🟡 Medium | 3 days |
| 5 | Analytics Page | 🟡 Medium | 4 days |
| 6 | Risk Monitor Page | 🟡 Medium | 3 days |
| 7 | Settings Page | 🟡 Medium | 3 days |
| 8 | Testing & Polish | 🟢 Low | 5 days |

---

## 🔴 Phase 1: Project Setup & Foundation

### Task 1.1: Initialize React Project
```bash
# Create new React project with Vite
npm create vite@latest dashboard -- --template react-ts
cd dashboard
npm install
```

**Required packages:**
```json
{
  "dependencies": {
    "react": "^18.2.0",
    "react-dom": "^18.2.0",
    "react-router-dom": "^6.20.0",
    "@tanstack/react-query": "^5.0.0",
    "recharts": "^2.10.0",
    "lightweight-charts": "^4.1.0",
    "lucide-react": "^0.294.0",
    "clsx": "^2.0.0",
    "date-fns": "^2.30.0"
  },
  "devDependencies": {
    "typescript": "^5.3.0",
    "tailwindcss": "^3.3.0",
    "autoprefixer": "^10.4.0",
    "postcss": "^8.4.0",
    "@types/react": "^18.2.0",
    "@types/react-dom": "^18.2.0"
  }
}
```

### Task 1.2: Configure TailwindCSS
```javascript
// tailwind.config.js
module.exports = {
  content: ['./src/**/*.{js,ts,jsx,tsx}'],
  darkMode: 'class',
  theme: {
    extend: {
      colors: {
        primary: {
          50: '#eff6ff',
          500: '#3b82f6',
          600: '#2563eb',
          700: '#1d4ed8',
          900: '#1e3a8a',
        },
        profit: '#10b981',
        loss: '#ef4444',
        warning: '#f59e0b',
      },
    },
  },
  plugins: [],
};
```

### Task 1.3: Create Base Layout
```
dashboard/src/
├── components/
│   ├── layout/
│   │   ├── Sidebar.tsx
│   │   ├── Header.tsx
│   │   └── Layout.tsx
│   └── common/
│       ├── Card.tsx
│       ├── Button.tsx
│       ├── Badge.tsx
│       └── Loading.tsx
├── pages/
│   ├── Dashboard.tsx
│   ├── LiveTrading.tsx
│   ├── TradeHistory.tsx
│   ├── Analytics.tsx
│   ├── RiskMonitor.tsx
│   └── Settings.tsx
├── hooks/
│   ├── useAppState.ts
│   └── useWebSocket.ts
├── types/
│   └── index.ts
├── utils/
│   ├── api.ts
│   └── formatters.ts
├── App.tsx
└── main.tsx
```

### Task 1.4: Create TypeScript Types
```typescript
// src/types/index.ts

export interface MarketTop {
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
  ema_15m_slope_pct: number;
  rsi: number;
  atr_pct: number;
  trend_15m_ok: boolean;
  lane: 'A' | 'B';
  primary_blocker: string;
  secondary_blockers: string[];
  dev_below_ema_pct: number;
  final_threshold_pct: number;
  last_price: number;
  deviation_pct: number;
}

export interface Position {
  symbol: string;
  side: string;
  qty: number;
  entry_price: number;
  tp_price: number;
  sl_stop: number;
  sl_limit: number;
  opened_at_ms: number;
  stage: string;
  list_client_order_id: string;
  adopted: boolean;
  oco_active: boolean;
  note: string;
}

export interface BotRuntime {
  paused: boolean;
  kill_switch: boolean;
  dry_run: boolean;
  live_trading_enabled: boolean;
  live_env_ok: boolean;
  live_allowed: boolean;
  live_allowed_reason: string;
  live_trading: string;
  trades_today: number;
  signals_today: number;
  entry_fills_today: number;
  exit_fills_today: number;
  last_entry_ms: number;
  last_decision: string;
  last_reason: string;
  max_trades_per_day: number;
  min_seconds_between_entries: number;
  max_open_positions: number;
  holding_awareness_enabled: boolean;
  holding_min_usdt_value: number;
  holding_policy: string;
}

export interface AccountSnap {
  usdt_free: number;
  btc_free: number;
  eth_free: number;
  balances_free: Record<string, number>;
}

export interface ManualHolding {
  symbol: string;
  asset: string;
  qty: number;
  value_usdt: number;
}

export interface DecisionEntry {
  ts_ms: number;
  symbol: string;
  decision: string;
  reason: string;
}

export interface Diagnostics {
  instance_id: string;
  start_time_utc: string;
  http_listen_addr: string;
  server_time_utc: string;
  last_market_tick_ms: number;
  last_user_event_ms: number;
  last_market_tick_age_ms: number;
  last_user_event_age_ms: number;
  market_ws_connected: boolean;
  market_ws_reconnects: number;
  heartbeat_seq: number;
  decision_log: DecisionEntry[];
  blocker_counts_60m: Record<string, number>;
}

export interface ExposureSummary {
  exposures: number;
  bot_positions: number;
  manual_holdings: number;
  max_open_positions: number;
}

export interface AppState {
  markets: Record<string, MarketTop>;
  positions: Position[];
  runtime: BotRuntime;
  account: AccountSnap;
  manual_holdings: ManualHolding[];
  diagnostics: Diagnostics;
  exposure_summary: ExposureSummary;
}
```

### Task 1.5: Create API Hooks
```typescript
// src/hooks/useAppState.ts
import { useQuery } from '@tanstack/react-query';
import type { AppState } from '../types';

const API_BASE = 'http://localhost:8080';

export function useAppState() {
  return useQuery<AppState>({
    queryKey: ['appState'],
    queryFn: async () => {
      const response = await fetch(`${API_BASE}/api/state`);
      if (!response.ok) throw new Error('Failed to fetch state');
      return response.json();
    },
    refetchInterval: 1000,
  });
}

// src/hooks/useWebSocket.ts
import { useEffect, useRef, useState } from 'react';
import type { AppState } from '../types';

export function useWebSocket() {
  const [state, setState] = useState<AppState | null>(null);
  const [connected, setConnected] = useState(false);
  const wsRef = useRef<WebSocket | null>(null);

  useEffect(() => {
    const ws = new WebSocket('ws://localhost:8080/ws');
    
    ws.onopen = () => setConnected(true);
    ws.onclose = () => setConnected(false);
    ws.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data);
        setState(data);
      } catch (e) {
        console.error('Failed to parse WebSocket message:', e);
      }
    };

    wsRef.current = ws;
    return () => ws.close();
  }, []);

  return { state, connected };
}
```

---

## 🔴 Phase 2: Main Dashboard Page

### Task 2.1: Create PnL Card Component
```typescript
// src/components/dashboard/PnLCard.tsx
interface PnLCardProps {
  title: string;
  value: number;
  percentage?: number;
  trend?: 'up' | 'down' | 'neutral';
}

export function PnLCard({ title, value, percentage, trend }: PnLCardProps) {
  // Implementation
}
```

**Requirements:**
- Show value in USDT with 2 decimal places
- Show percentage change with color coding
- Green for profit, red for loss
- Arrow indicator for trend

### Task 2.2: Create Win Rate Card Component
```typescript
// src/components/dashboard/WinRateCard.tsx
interface WinRateCardProps {
  wins: number;
  losses: number;
}
```

**Requirements:**
- Calculate win rate percentage
- Circular progress indicator
- Color gradient based on rate

### Task 2.3: Create Open Positions Table
```typescript
// src/components/dashboard/OpenPositionsTable.tsx
```

**Requirements:**
- Show all open positions
- Real-time P&L calculation
- Color coding for profit/loss
- Entry price, current price, TP/SL levels
- Time since entry

### Task 2.4: Create Recent Signals List
```typescript
// src/components/dashboard/RecentSignals.tsx
```

**Requirements:**
- Last 10 decision log entries
- Time stamp formatting
- Color coding by decision type
- Symbol badge

### Task 2.5: Create Risk Meter Component
```typescript
// src/components/dashboard/RiskMeter.tsx
```

**Requirements:**
- Drawdown progress bar
- Exposure indicator
- Daily P&L indicator
- Warning states

### Task 2.6: Create Session Indicator
```typescript
// src/components/dashboard/SessionIndicator.tsx
```

**Requirements:**
- Show current session (Asia/London/NY/Overlap)
- Time until next session
- Session activity indicator

### Task 2.7: Assemble Dashboard Page
```typescript
// src/pages/Dashboard.tsx
```

**Layout:**
- 4 stat cards at top
- Open positions table
- 2-column layout: Signals | Risk
- Responsive design

---

## 🔴 Phase 3: Live Trading Page

### Task 3.1: Integrate TradingView Lightweight Charts
```typescript
// src/components/live/PriceChart.tsx
import { createChart, IChartApi } from 'lightweight-charts';
```

**Requirements:**
- Real-time price updates
- Candlestick chart
- EMA overlay
- TP/SL levels marked
- Volume histogram

### Task 3.2: Create Order Flow Panel
```typescript
// src/components/live/OrderFlowPanel.tsx
```

**Requirements:**
- CVD (Cumulative Volume Delta) card
- Delta indicator with arrow
- Imbalance gauge
- VPIN meter with limit indicator
- Flow bars (buy/sell 60s)

### Task 3.3: Create Depth Chart
```typescript
// src/components/live/DepthChart.tsx
```

**Requirements:**
- Bid/Ask visualization
- Color-coded areas
- Min depth threshold line
- Imbalance indicator

### Task 3.4: Create Signal Conditions Grid
```typescript
// src/components/live/SignalConditions.tsx
```

**Requirements:**
- Grid of all entry conditions
- Checkbox style indicators
- Green = pass, Red = fail, Yellow = warning
- Show actual vs required values

### Task 3.5: Create Symbol Selector
```typescript
// src/components/live/SymbolSelector.tsx
```

**Requirements:**
- Tabs for each symbol
- Price and change indicator
- Active position indicator

### Task 3.6: Assemble Live Trading Page
```typescript
// src/pages/LiveTrading.tsx
```

**Layout:**
- Symbol selector at top
- Large price chart (60% height)
- Order flow panel below chart
- Signal conditions sidebar

---

## 🟡 Phase 4: Trade History Page

### Task 4.1: Create Trades Table Component
```typescript
// src/components/history/TradesTable.tsx
```

**Requirements:**
- Sortable columns
- Pagination
- Row click for details
- Color-coded P&L

### Task 4.2: Create Filter Controls
```typescript
// src/components/history/FilterControls.tsx
```

**Requirements:**
- Date range picker
- Symbol multi-select
- Side filter (BUY/SELL)
- Status filter

### Task 4.3: Create Trade Detail Modal
```typescript
// src/components/history/TradeDetailModal.tsx
```

**Requirements:**
- Full trade details
- Entry/exit prices
- Timeline of events
- P&L breakdown

### Task 4.4: Create Export Function
```typescript
// src/utils/export.ts
export function exportToCSV(trades: Trade[]): void {
  // Generate CSV and download
}
```

### Task 4.5: Assemble Trade History Page
```typescript
// src/pages/TradeHistory.tsx
```

---

## 🟡 Phase 5: Analytics Page

### Task 5.1: Create Equity Curve Chart
```typescript
// src/components/analytics/EquityCurve.tsx
```

**Requirements:**
- Line chart of cumulative P&L
- Date range selector
- Drawdown shading
- Benchmark comparison (optional)

### Task 5.2: Create Win/Loss Distribution
```typescript
// src/components/analytics/WinLossDistribution.tsx
```

**Requirements:**
- Histogram of P&L values
- Separate win/loss colors
- Average win/loss lines
- Statistics overlay

### Task 5.3: Create Performance by Symbol
```typescript
// src/components/analytics/BySymbol.tsx
```

**Requirements:**
- Pie chart of profit contribution
- Table with detailed stats
- Win rate per symbol

### Task 5.4: Create Performance by Session
```typescript
// src/components/analytics/BySession.tsx
```

**Requirements:**
- Bar chart by session
- Best/worst session highlight
- Trade count per session

### Task 5.5: Create Calendar Heatmap
```typescript
// src/components/analytics/CalendarHeatmap.tsx
```

**Requirements:**
- GitHub-style heatmap
- Daily P&L coloring
- Click for daily details

### Task 5.6: Assemble Analytics Page
```typescript
// src/pages/Analytics.tsx
```

---

## 🟡 Phase 6: Risk Monitor Page

### Task 6.1: Create Circuit Breaker Cards
```typescript
// src/components/risk/CircuitBreakerCard.tsx
```

**Requirements:**
- Status indicator (OK/Warning/Triggered)
- Current value vs limit
- Time since last trigger

### Task 6.2: Create Drawdown Meter
```typescript
// src/components/risk/DrawdownMeter.tsx
```

**Requirements:**
- Progress bar to max drawdown
- Color gradient
- Current vs max historical

### Task 6.3: Create Exposure Table
```typescript
// src/components/risk/ExposureTable.tsx
```

**Requirements:**
- List of all exposures
- Bot positions vs manual holdings
- Value and percentage of capital

### Task 6.4: Create Risk Event Log
```typescript
// src/components/risk/RiskEventLog.tsx
```

**Requirements:**
- Scrollable log
- Filter by event type
- Color-coded severity

### Task 6.5: Assemble Risk Monitor Page
```typescript
// src/pages/RiskMonitor.tsx
```

---

## 🟡 Phase 7: Settings Page

### Task 7.1: Create Trading Parameters Form
```typescript
// src/components/settings/TradingParametersForm.tsx
```

**Fields:**
- Position size (USDT)
- Take profit %
- Stop loss %
- Max hold time
- Confirm ticks

### Task 7.2: Create Risk Management Form
```typescript
// src/components/settings/RiskManagementForm.tsx
```

**Fields:**
- Max open positions
- Max trades per day
- Daily loss limit %
- Entry cooldown

### Task 7.3: Create Session Config Form
```typescript
// src/components/settings/SessionConfigForm.tsx
```

**Fields:**
- Session filter enabled
- Session boost enabled
- Session boost percentage

### Task 7.4: Create Mode Toggle
```typescript
// src/components/settings/ModeToggle.tsx
```

**Requirements:**
- Dry run / Live toggle
- Confirmation modal for live
- Warning about requirements

### Task 7.5: Create API Control Hooks
```typescript
// src/hooks/useControls.ts
export function usePauseBot() { ... }
export function useResumeBot() { ... }
export function useUpdateRuntime() { ... }
```

### Task 7.6: Assemble Settings Page
```typescript
// src/pages/Settings.tsx
```

---

## 🟢 Phase 8: Testing & Polish

### Task 8.1: Responsive Design
- Test on mobile, tablet, desktop
- Fix any layout issues
- Ensure touch-friendly on mobile

### Task 8.2: Error Handling
- Add error boundaries
- Show user-friendly error messages
- Retry mechanisms for API failures

### Task 8.3: Loading States
- Skeleton loaders
- Smooth transitions
- Progress indicators

### Task 8.4: Performance Optimization
- Memoize expensive calculations
- Lazy load pages
- Optimize re-renders

### Task 8.5: Accessibility
- Keyboard navigation
- Screen reader support
- Color contrast compliance

### Task 8.6: Documentation
- Update README
- Add code comments
- Create user guide

---

## 🔧 Development Notes

### API Base URL
```typescript
const API_BASE = process.env.VITE_API_URL || 'http://localhost:8080';
```

### Proxy Configuration (Vite)
```typescript
// vite.config.ts
export default defineConfig({
  server: {
    proxy: {
      '/api': 'http://localhost:8080',
      '/ws': {
        target: 'ws://localhost:8080',
        ws: true,
      },
    },
  },
});
```

### Color Coding Convention
```typescript
const colors = {
  profit: 'text-green-500 bg-green-500/10',
  loss: 'text-red-500 bg-red-500/10',
  warning: 'text-yellow-500 bg-yellow-500/10',
  neutral: 'text-gray-400 bg-gray-400/10',
};
```

### Number Formatting
```typescript
export const formatUSD = (value: number) => 
  new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency: 'USD',
    minimumFractionDigits: 2,
  }).format(value);

export const formatPercent = (value: number) =>
  new Intl.NumberFormat('en-US', {
    style: 'percent',
    minimumFractionDigits: 2,
  }).format(value / 100);
```

---

## ✅ Acceptance Criteria

### Per-Page Criteria

| Page | Criteria |
|------|----------|
| Dashboard | All cards update in real-time, positions table accurate |
| Live Trading | Chart updates smoothly, all conditions visible |
| Trade History | Pagination works, filters apply correctly |
| Analytics | Charts render correctly, calculations accurate |
| Risk Monitor | All circuit breakers shown, accurate status |
| Settings | Forms submit successfully, changes persist |

### Overall Criteria
- [ ] All pages load without errors
- [ ] WebSocket reconnects automatically
- [ ] Dark mode is default
- [ ] Mobile responsive
- [ ] No TypeScript errors
- [ ] Build succeeds without warnings

---

## 📞 Questions?

If you encounter any issues or need clarification:
1. Check AGENTS.md for guidelines
2. Check PRD.md for requirements
3. Check existing backend code for API structure
4. Ask for clarification before making assumptions

---

*Last updated: January 2026*
