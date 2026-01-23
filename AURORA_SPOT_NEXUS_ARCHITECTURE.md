# AURORA Spot Nexus — Handover / Architecture Doc

> **Project**: `aurora-spot-nexus`  
> **Scope**: Binance **Spot** bot + local Web UI + `/api/state` JSON (no auth).  
> **Trading**: **Long-only** (BUY with USDT, then SELL). No shorts, no futures.

---

## 1) تعريف النظام (System Overview)

### ما هو البوت بالضبط؟
- **Binance Spot فقط**: يتعامل مع أسواق مثل `BTCUSDT`, `ETHUSDT`.
- **Long-only**: يدخل شراء عندما تتحقق شروط الجودة/الإشارة، ثم يضع OCO للخروج (TP/SL).
- لا يوجد تسجيل دخول/كلمات مرور/توثيق. الواجهة محلية.

### هدف التشغيل (Trade frequency target) — بدون وعود ربح
- الهدف التشغيلي هو تجنّب “الصمت 20–24 ساعة” قدر الإمكان مع الحفاظ على بوابات الجودة.
- “3–15 صفقة/يوم” هو **هدف معدل نشاط** قابل للضبط وليس ضمان أرباح.

### مكوّنات المشروع (Engine / Strategy / Execution / Risk / State API / UI)
- **Engine**: حلقة async تجمع WS/REST وتدير الحالة المشتركة `AppState`.
- **Market Data**: WebSocket streams (bookTicker / aggTrade / depth / kline 1m + 15m).
- **Indicators**: EMA/RSI/Wilder ATR + VPIN-lite/flow.
- **Strategy (Decision)**: منطق بوابات الدخول + threshold (static أو regime-adaptive) + MTF 15m filter.
- **Execution**: LIMIT_MAKER entry + polling + (اختياري) fallback إلى MARKET + OCO SELL.
- **Risk**: `max_open_positions`, `min_seconds_between_entries`, `max_trades_per_day`, `max_notional_per_trade` + holding awareness.
- **State API**: `/api/state` يبث Snapshot كامل (Markets/Runtime/Positions/Diagnostics).
- **UI**: صفحة واحدة تعتمد على `/api/state` + WebSocket state updates.

---

## 2) خريطة الملفات والموديولات (Repository Map)

| الملف | الدور |
|------|------|
| `src/main.rs` | قلب النظام: seeding، WS handlers، trade loop `try_trade()`، execution reports، risk gates، decision_log |
| `src/strategy.rs` | قرار الدخول (Decision) + ترتيب بوابات الدخول (FIRST blocker) + explain() |
| `src/state.rs` | نموذج الحالة `AppState` الذي يُرسل إلى `/api/state` + MarketTop/Runtime/Position/Diagnostics |
| `src/binance_ws.rs` | اشتراك WS market streams + user stream WS-API، وإرسال أحداث `WsEvent` |
| `src/binance_rest.rs` | REST signing + أوامر/استعلامات: account, exchangeInfo, order, cancel, OCO, klines, MARKET |
| `src/config.rs` | نماذج config + defaults (TOML) |
| `config.toml` | الإعدادات الفعلية (symbols, risk, regime, trend, holding) |
| `src/web.rs` | Router للـAPI: `/api/state`, `/api/control/runtime`, `/api/control/holding`, pause/resume |
| `src/ui.rs` | صفحة UI (single-page) تعرض runtime/markets/why_not/holdings إلخ |
| `src/events.rs` | Event buffer لواجهة UI (غير أساسي لمسار القرار نفسه) |

### أين يحدث “القرار” وأين يحدث “التنفيذ”؟
- **Decision**: `crate::strategy::decide()` في `src/strategy.rs`
- **Execution**: داخل `try_trade()` في `src/main.rs` (place LIMIT_MAKER / fallback / place OCO / update state)

---

## 3) مسار البيانات والأوامر (Data & Order Flow)

### مصادر بيانات السوق (WS)
- يتم الاشتراك عبر `binance_ws::run_market_streams()` في `src/binance_ws.rs`:
  - `@bookTicker`
  - `@aggTrade`
  - `@depth20@100ms`
  - `@kline_1m`
  - `@kline_15m`

### حساب المؤشرات (EMA/RSI/ATR/VPIN)
- تحديث المؤشرات يحدث في `handle_market()` (`src/main.rs`):
  - **bookTicker**: تحديث bid/ask/spread + حساب `dev_below_ema_pct` + `update_regime_fields()`
  - **kline 1m**: تحديث EMA/RSI/Wilder ATR **فقط عند candle close** (`k.x == true`)
  - **kline 15m**: تحديث EMA_15m + slope + trend flag **فقط عند candle close**
  - **aggTrade**: يحدّث flow وVPIN-lite
  - **depth20**: يحدّث depth_bid_usdt/depth_ask_usdt/imbalance

### بوابات الدخول (Gates) بالترتيب الحقيقي كما في الكود
الترتيب الأساسي موجود في `strategy::decide()`:
1) `KILL_SWITCH`
2) `PAUSED`
3) `NO_BOOKTICKER`
4) `WARMUP` (EMA/indicators)
5) **MTF Trend 15m** (إذا enabled): `TREND15M_WARMUP` / `TREND15M_BLOCK` / `TREND15M_SLOPE`
6) `ABOVE_EMA` (long-only: لا شراء إذا mid >= EMA)
7) `SPREAD`
8) `DEPTH_BID` و (إذا allow_taker_entry) `DEPTH_ASK`
9) `FLOW` (min flow)
10) `VPIN` (مع limit adaptive)
11) `DEV < THR` (static أو regime)
12) `RSI` (rsi > rsi_buy)
13) sanity check: `TP too small vs costs`
ثم `TryBuy`.

### بناء أمر الدخول (Entry Construction)
داخل `try_trade()` (`src/main.rs`):
1) حساب `entry_price` كـ LIMIT_MAKER على bid مع `maker_nudge_pct` + ضمان عدم crossing للـask.
2) حساب `qty`:
   - cap: `max_notional_per_trade`
   - clamp afford: `usdt_free * 0.995`
   - quantize وفق tick/step size من `SymbolRules`
   - min_qty + min_notional adjustments

### Maker → fallback
إذا `allow_taker_entry=true`:
1) place `LIMIT_MAKER BUY`
2) poll عبر `get_order()` حتى `entry_fill_timeout_ms`
3) إذا لم يكتمل:
   - cancel maker order
   - إن `fallback_to_market=false` → `BUY_ABORT` ويزال الـWORKING position
   - إن `fallback_to_market=true`:
     - **slippage guard**: إن `ask > entry_price*(1+bps)` → `BUY_ABORT` ويزال الـWORKING position
     - وإلا place `MARKET BUY` للكمية المتبقية
4) بعد ذلك: place OCO SELL (TP/SL)

### بعد BUY fill + وضع OCO
- الـOCO يوضع مباشرة في نفس `try_trade()` بعد الدخول (أو fallback).
- **Counters** والتتبع الدقيق للـfills يتم عبر WS user `executionReport` داخل `handle_user()`.

### كيف يتم تحديث state + decision_log + counters؟
- `push_state()` يبث snapshot على WebSocket UI + `/api/state`.
- `decision_log` (آخر 20) يتم تحديثه عبر `push_decision_log()` لتجنب spam.
- `signals_today`: يزيد فقط في DRY_RUN عندما القرار `WOULD_BUY`.
- `trades_today` و`entry_fills_today`: يزيدان فقط عند `executionReport` لــ entry order **FILLED**.
- `exit_fills_today`: يزيد عند TP/SL/time-exit SELL **FILLED**.

---

## 4) حالة الـLive/Dry-run Locks (Trading Enablement)

### شروط live allowed (إجابة قاطعة)
لكي يتم إرسال أوامر حقيقية يجب تحقق:
1) **armed**: `runtime.live_trading_enabled == true` أو `bot.live_trading_enabled == true`
2) **env gate**: `runtime.live_env_ok == true` (يعكس `AURORA_LIVE=YES`)
3) **ليس dry_run**: `runtime.dry_run == false` و `bot.dry_run == false`
4) **safe-arming gate**: عند محاولة تفعيل `live_trading_enabled` من UI يجب وجود `AURORA_LIVE_OK=YES` (وإلا يرفض)

### أين يتم فحصها في الكود؟
- Gate arming عبر API: `src/web.rs` داخل `/api/control/runtime` (يفحص `AURORA_LIVE_OK=YES`)
- Gate execution (هل سنضع أوامر فعلياً): داخل `try_trade()` في `src/main.rs` (`can_place_orders`)

### كيف يظهر ذلك في `/api/state`؟
في `runtime`:
- `dry_run`
- `live_trading_enabled`
- `live_env_ok`
- `live_allowed`
- `live_allowed_reason`
- `live_trading` ("ARMED"/"DISARMED")

---

## 5) إدارة المراكز والتعرّض (Position/Exposure Model)

### كيف يمثل البوت position؟
`Position` في `src/state.rs`:
- symbol/qty/entry_price
- tp/sl prices
- opened_at_ms + stage
- client order ids: list/working/tp/sl + optional `time_exit_client_order_id`
- optional `oco_list_id`

### ما معنى `max_open_positions=1` فعليًا؟
في `try_trade()`:
- يتم حساب `exposure_count = bot_positions + manual_holdings` (حسب policy)
- إذا وصل العدد إلى `max_open_positions` يتم `BLOCKED_EXPOSURE` مبكرًا ويُسجل في `decision_log`.

### manual holdings و holding_policy
- كل loop يتم حساب `manual_holdings` من `account.balances_free` × mid price **إذا**:
  - `holding_awareness_enabled=true`
  - `value_usdt >= holding_min_usdt_value`
  - ولا يوجد bot position لنفس الرمز
- policy:
  - `block`: يمنع BUY لذلك الرمز (ويؤثر على exposure_count)
  - `warn`: لا يمنع، لكن يظهر في UI/state

---

## 6) Time-Exit — تأكيد وجوده وسلامته

### هل يوجد `max_hold_minutes` الآن؟
**نعم**.
- في config model: `bot.max_hold_minutes` (`src/config.rs`)
- في `config.toml`: `max_hold_minutes = 20`
- في التنفيذ: بداية `try_trade()` (`src/main.rs`)

### آلية الخروج الزمني
1) لكل position `stage == ENTRY_FILLED || WORKING` إذا تجاوز `now - opened_at_ms > max_hold_minutes`:
2) **إلغاء OCO**: `cancel_order_list(symbol, list_client_order_id)` (Best-effort)
3) **Market SELL**: `place_market_sell(symbol, qty, client_id)`
4) تحديث position: `stage="CLOSING_TIME"` و `time_exit_client_order_id=Some(cid)`
5) عند وصول `executionReport` لنفس cid و`status=FILLED` يتم `CLOSED_TIME` + remove position + `exit_fills_today++`

### هل يتم إلغاء OCO “مؤكد” قبل البيع؟
**لا** (حاليًا Best-effort).
- يوجد نداء `cancel_order_list()` قبل Market SELL، لكنه **لا يقوم بخطوة تأكيد** (confirm-cancel via REST `get_order_list` / `queryOpenOrders`) قبل البيع.
- هذا يعني وجود احتمال race condition: إذا لم يُلغَ OCO فورًا، قد يبقى جزء من الرصيد “مقفل” أو قد يحدث تضارب مع أوامر الـOCO.

### حماية race conditions الحالية
- يوجد `time_exit_client_order_id` في position لتتبع SELL الناتج عن time-exit عبر `executionReport`.
- لكن **لا توجد state-machine قاطعة** تمنع تنفيذ time-exit أثناء وجود OCO فعال (غير مؤكد الإلغاء).

### دليل من decision_log (مثال)
- ستجد في `/api/state.diagnostics.decision_log` مدخل:
  - `decision="TIME_EXIT"`
  - `reason="max_hold_minutes=... qty=..."`

---

## 7) OCO Safety & Order State Machine

### كيف يتم تتبع open orders؟
- التتبع الأساسي يعتمد على:
  - `positions[]` مع clientOrderIds: `working_client_order_id`, `tp_client_order_id`, `sl_client_order_id`
  - ثم WS user `executionReport` لتحديث stage وإزالة الـposition عند FILLED.

### هل يتم التأكد أن OCO أُلغي فعليًا قبل أي Market sell؟
**لا**. الإلغاء يتم “best-effort” ثم يتم Market SELL مباشرة (في time-exit).

### هل توجد خطوة “confirm cancel via REST”؟
**لا** حاليًا.
- لتحويلها إلى “مؤكد”، يلزم إضافة:
  - poll على `get_order_list` أو `openOrders` حتى يتحول status إلى `ALL_DONE/ CANCELED` قبل Market SELL،
  - أو تنفيذ SELL بنوع لا يتطلب تحرير كامل (لكن Spot غالبًا يقفل الكمية في OCO).

### partial fills / dust / rounding / LOT_SIZE / MIN_NOTIONAL
- sizing في `try_trade()` يقوم بـ:
  - quantize price/qty إلى tick/step
  - enforcing min_qty/min_notional من exchange rules
  - affordability clamp باستخدام `usdt_free * 0.995`
- لكن time-exit SELL يستخدم `p.qty` كما هو (قد يتأثر بالجزئيات/fees/partial fill)؛ في حالة اختلاف الكمية الفعلية المتاحة قد يسبب رفض (Binance error).

---

## 8) -2010 Errors (إلزامي)

### رسالة -2010 كاملة من logs
**غير متوفرة حاليًا داخل بيئة Cursor/هذا الـworkspace** لأن:
- مجلد terminals في بيئة Cursor كان فارغًا أثناء الفحص.
- لا يوجد ملف logs محفوظ داخل repo.

### ماذا نعرف عن -2010 في Binance؟
`-2010` هو “Generic rejected order” وقد يكون سببه (أمثلة شائعة):
- `Account has insufficient balance for requested action.`
- `Filter failure: LOT_SIZE / MIN_NOTIONAL / PRICE_FILTER`
- `Order would immediately match and take.` (LIMIT_MAKER)
- `The relationship of the prices for the orders is not correct.` (OCO invalid)
- أو محاولات SELL والكمية مقفلة في OCO.

### أين قد يظهر السبب في كودنا؟
- REST errors ستظهر عند:
  - `place_limit_maker()` / `place_market_buy()` / `place_oco_sell()` / `place_market_sell()`
  - وتظهر في logs/DecisionLog كـ `trade loop err: ...` (في `main.rs` عند try_trade errors)

### هل slippage guard يعالج -2010 فعلًا؟
**يعالج جزءًا محددًا فقط**:
- slippage guard يمنع fallback MARKET عندما يتحرك السعر ضدنا أكثر من `max_slippage_bps`.
- لكنه **لا يعالج** أسباب -2010 الأخرى (filters/balance/OCO race).

### كيف تلتقط رسالة -2010 كاملة مع timestamp (مطلوب للـaudit)
شغّل:
```powershell
$env:RUST_LOG="info"
cargo run --release
```
ثم عند حدوث الخطأ، انسخ السطر الكامل الذي يحتوي:
- timestamp
- endpoint (BUY/SELL/OCO)
- Binance message (النص الكامل)

---

## 9) Counters/Resets (Signals & Trades)

### تعريف العداد
- `signals_today`: يزيد فقط عند `WOULD_BUY` (DRY_RUN) داخل `try_trade()`.
- `trades_today`: يزيد عند **BUY entry FILLED** عبر WS `executionReport`.
- `entry_fills_today`: مثل `trades_today` (مقياس واضح لدخولات FILLED).
- `exit_fills_today`: يزيد عند **SELL FILLED** (TP/SL/time-exit) عبر `executionReport`.

### reset اليوم
- reset يتم في `try_trade()` مرة واحدة عند تغير `runtime.last_reset_day_utc`:
  - اليوم محسوب بـ UTC: `Utc::now().format("%Y-%m-%d")`

---

## 10) MTF 15m Trend Filter (إن وُجد)

### هل اشتراك `kline_15m` موجود؟
**نعم** في `src/binance_ws.rs` ضمن `run_market_streams()`.

### هل seeding عبر REST موجود؟
**نعم** داخل `main.rs` قبل WS start:
- REST `get_klines(sym, "15m", limit)` لتسخين EMA15m.

### ما rule الافتراضي؟
- الافتراضي:
  - `trend_15m_enabled=true`
  - `trend_15m_ok = (last_15m_close >= ema_15m)`
  - slope optional فقط إذا `trend_15m_min_slope_pct > 0`

### كيف يظهر في `/api/state` + why_not؟
- في `markets.<SYMBOL>`:
  - `ema_15m`, `ema_15m_slope_pct`, `last_15m_close`, `trend_15m_ok`
- وفي `per_symbol_debug` / `last_reason` قد يظهر:
  - `TREND15M_BLOCK close15m=... < ema15m=...`

---

## 11) نقاط ضبط للوصول 3–15 صفقة/يوم (بدون كسر المخاطر)

**بدون وعود أرباح** — أهم 5 knobs تتحكم بمعدل الإشارات:
1) `bot.max_hold_minutes` (يزيد churn ويزيد عدد الصفقات، لكن قد يضر متوسط R/R)
2) `strategy.thr_floor_pct / thr_cap_pct / atr_multiplier` (regime threshold)
3) `strategy.rsi_buy` (كلما رفعته زادت فرص الدخول لكن قد يزيد noise)
4) `quality.min_depth_usdt_(btc/eth)` و `quality.max_spread_pct` (بوابات السيولة/التكلفة)
5) `quality.vpin_adaptive_enabled` + `vpin_limit_min/max` + `min_flow_usdt_60s`

**ملاحظة عملية**: “Top blockers” تُستخرج من `markets.<sym>.why_not` و `per_symbol_debug`.

---

## 12) Verification Checklist

### تشغيل
```powershell
cd "C:\New folder bot\aurora-spot-nexus_trade_ui_fix\aurora-spot-nexus_trade_ui_fix\aurora-spot-nexus"
$env:RUST_LOG="info"
cargo run --release
```

### التأكد من live allowed
- افتح `/api/state` وابحث عن:
  - `runtime.live_allowed`
  - `runtime.live_allowed_reason`
  - `runtime.live_env_ok`

### endpoints مفيدة
- `/api/ping`
- `/api/state`
- `/api/control/runtime` (POST)
- `/api/control/holding` (POST)

### مثال state “قبل صفقة”
- `positions: []`
- `runtime.last_decision: "NO_TRADE"` أو `WOULD_BUY ...`

### مثال state “بعد صفقة”
- `positions: [{ stage: "WORKING" ... }]` ثم لاحقًا `ENTRY_FILLED`
- `decision_log` يحتوي `TRY_BUY`, `BUY_PLACED`, `SELL_OCO_PLACED`...

### مثال TIME_EXIT (إذا حصل)
- `decision_log` يحتوي `TIME_EXIT` ثم لاحقًا `executionReport ... FILLED` لبيع time-exit.

---

## Deliverables المطلوبة في هذه التذكرة

1) هذا الملف: `AURORA_SPOT_NEXUS_ARCHITECTURE.md`
2) **-2010 logs**: غير متوفرة في هذا الـworkspace (لا توجد ملفات logs هنا). يلزم التقاطها من console عند تكرارها.
3) تأكيد صريح للمخاطر الثلاثة:
   - **(A)** نعم: slippage guard لا يمكن اعتباره حلًا عامًا لـ -2010 بدون نص سبب Binance.
   - **(B)** نعم: time-exit يبيع بعد cancel OCO “best-effort” بدون confirm-cancel ⇒ يوجد risk race/locked balance.
   - **(C)** محتمل: `max_hold_minutes=20` (حاليًا) قد يزيد churn؛ هو قابل للضبط وقد يؤثر سلبًا على الربحية حسب السوق.

