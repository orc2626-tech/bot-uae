# 🤖 DEVIN - START HERE

## Mission
Build a **professional React/TypeScript dashboard** for the existing Rust trading bot backend.

---

## 📁 Files You Must Read First

1. **AGENTS.md** - Guidelines and rules
2. **PRD.md** - Full product requirements
3. **TASKS.md** - Detailed task breakdown

---

## 🎯 Your Primary Goal

Create a 6-page dashboard that connects to the existing `/api/state` endpoint and displays real-time trading data.

---

## ⚡ Quick Reference

### Backend API (Already Working)
```
Base URL: http://localhost:8080

GET  /api/state    → Full application state (JSON)
GET  /api/ping     → Health check
WS   /ws           → Real-time state updates
POST /api/control/runtime → Update settings
```

### Dashboard Tech Stack
```
- React 18
- TypeScript 5
- Vite
- TailwindCSS
- Recharts (charts)
- TradingView Lightweight Charts (price chart)
- React Query (data fetching)
```

### Dashboard Pages to Build
```
1. / (Dashboard)      - Main overview
2. /live              - Live trading view
3. /history           - Trade history
4. /analytics         - Performance charts
5. /risk              - Risk monitoring
6. /settings          - Configuration
```

---

## 🚫 Critical Rules

1. **DO NOT** modify any Rust backend files
2. **DO NOT** expose API keys in code
3. **DO NOT** break existing API endpoints
4. **DO** use dark mode as default
5. **DO** make it responsive
6. **DO** handle errors gracefully

---

## 📊 Main Data Structure

```typescript
interface AppState {
  markets: Record<string, MarketTop>;  // Per-symbol market data
  positions: Position[];                // Open positions
  runtime: BotRuntime;                  // Bot status & counters
  account: AccountSnap;                 // Account balances
  diagnostics: Diagnostics;             // System health
  exposure_summary: ExposureSummary;    // Risk summary
}
```

See `TASKS.md` for complete TypeScript interfaces.

---

## 🎨 Design Guidelines

### Colors
```
Primary:  #1a365d (dark blue)
Profit:   #10b981 (green)
Loss:     #ef4444 (red)
Warning:  #f59e0b (yellow)
Background: #111827 (dark)
Card:     #1f2937 (slightly lighter)
```

### Style
- Dark mode default
- Rounded corners (rounded-lg)
- Subtle shadows
- Smooth transitions
- Professional, clean look

---

## 🚀 Start Command

```bash
# Create dashboard folder
mkdir dashboard && cd dashboard

# Initialize React + TypeScript + Vite
npm create vite@latest . -- --template react-ts

# Install dependencies
npm install @tanstack/react-query recharts lightweight-charts lucide-react date-fns
npm install -D tailwindcss postcss autoprefixer
npx tailwindcss init -p

# Start development
npm run dev
```

---

## ✅ Acceptance Criteria

- [ ] All 6 pages implemented
- [ ] Real-time data updates (1 second)
- [ ] Responsive design (mobile + desktop)
- [ ] No TypeScript errors
- [ ] No console errors
- [ ] Dark mode default
- [ ] Charts work correctly
- [ ] Forms submit correctly

---

## 📞 Need Help?

1. Check `PRD.md` for detailed requirements
2. Check `TASKS.md` for implementation details
3. Check `AGENTS.md` for code guidelines
4. Look at existing backend code for API structure

---

**Good luck! Build something amazing! 🚀**
