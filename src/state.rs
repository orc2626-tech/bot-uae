use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::sessions::SessionState;
use crate::risk::RiskState;
use crate::order_flow::OrderFlowState;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ManualHolding {
    pub symbol: String,
    pub asset: String,
    pub qty: f64,
    pub value_usdt: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DecisionEntry {
    pub ts_ms: i64,
    pub symbol: String,
    pub decision: String, // NO_TRADE / TRY_BUY / IN_POSITION / BLOCKED
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Diagnostics {
    /// Unique identifier for this running process instance (to avoid mixing multiple running bots).
    /// Format: "pid=<n> start=<utc> addr=<host:port>".
    #[serde(default)]
    pub instance_id: String,
    #[serde(default)]
    pub start_time_utc: String,
    #[serde(default)]
    pub http_listen_addr: String,
    pub server_time_utc: String,
    pub last_market_tick_ms: i64,
    pub last_user_event_ms: i64,
    pub last_market_tick_age_ms: i64,
    pub last_user_event_age_ms: i64,
    /// Market WS connection status (Binance market streams).
    #[serde(default)]
    pub market_ws_connected: bool,
    /// Number of times we've reconnected the market WS stream in this process lifetime.
    #[serde(default)]
    pub market_ws_reconnects: u64,
    /// Last market WS connect time (ms since epoch).
    #[serde(default)]
    pub last_market_ws_connect_ms: i64,
    /// Last market WS error (best-effort, no secrets).
    #[serde(default)]
    pub last_market_ws_error: String,
    /// REST time sync offset (serverTime - localTime), ms. Applied to signed requests.
    #[serde(default)]
    pub rest_time_offset_ms: i64,
    /// Last time we successfully synced server time via REST (/api/v3/time), ms since epoch.
    #[serde(default)]
    pub rest_last_time_sync_ms: i64,
    pub heartbeat_seq: u64,
    pub decision_log: Vec<DecisionEntry>, // last N
    /// Rolling blocker counts for the last ~60 minutes (aggregated across symbols).
    /// Keys are short reason categories like ABOVE_EMA / TREND15M_BLOCK / RSI / DEV_LT_THR.
    #[serde(default)]
    pub blocker_counts_60m: HashMap<String, u32>,
    /// Rolling blocker counts for the last ~60 minutes, per symbol.
    #[serde(default)]
    pub blocker_counts_60m_by_symbol: HashMap<String, HashMap<String, u32>>,
    /// Internal buckets keyed by UTC minute; not exposed to API (keeps JSON small).
    #[serde(skip, default)]
    pub _blocker_buckets_by_minute: HashMap<i64, HashMap<String, u32>>,
    /// Internal per-symbol buckets keyed by UTC minute; not exposed to API (keeps JSON small).
    #[serde(skip, default)]
    pub _blocker_buckets_by_minute_symbol: HashMap<i64, HashMap<String, HashMap<String, u32>>>,

    /// Internal rolling samples for 15m dislocation (dev below EMA15m, percent).
    /// Used for percentile gates (e.g. P85) to avoid "normal downtrend noise" entries.
    #[serde(skip, default)]
    pub _dev15m_samples: HashMap<String, Vec<f64>>,

    // =========================================================================
    // WS WATCHDOG + RECONCILIATION STATE
    // =========================================================================

    /// User-stream WS connection status (Binance user data stream).
    #[serde(default)]
    pub ws_user_connected: bool,

    /// Last user-stream WS event timestamp (ms since epoch).
    #[serde(default)]
    pub last_ws_user_event_ms: i64,

    /// WS mode: "WS" (normal) or "REST_FALLBACK" (degraded, WS unavailable).
    #[serde(default = "default_ws_mode")]
    pub ws_mode: String,

    /// Last successful reconciliation timestamp (ms since epoch).
    #[serde(default)]
    pub reconcile_last_ok_ms: i64,

    /// Last reconciliation error (if any).
    #[serde(default)]
    pub reconcile_last_error: String,

    /// Number of forced unstuck exits triggered in this session.
    #[serde(default)]
    pub force_close_count: u64,

    /// Per-symbol position state summary for UI clarity.
    #[serde(default)]
    pub position_states: HashMap<String, PositionStateInfo>,

    /// Number of ghost positions auto-healed in this session.
    #[serde(default)]
    pub ghost_positions_cleared: u64,

    /// Last auto-heal watchdog run timestamp (ms since epoch).
    #[serde(default)]
    pub auto_heal_last_run_ms: i64,

    /// Last auto-heal action taken (if any).
    #[serde(default)]
    pub auto_heal_last_action: String,
}

fn default_ws_mode() -> String {
    "WS".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PositionStateInfo {
    /// Position state: "NONE", "OPEN", "CLOSING", "CLOSED"
    pub state: String,
    /// Age of position in milliseconds (0 if NONE).
    pub age_ms: i64,
    /// Number of exit attempts for this position.
    pub exit_attempts: u32,
    /// Last action taken on this position.
    pub last_action: String,
    /// Last error encountered (if any).
    pub last_error: String,
    /// Timestamp of last state change (ms since epoch).
    pub last_state_change_ms: i64,
    /// If in CLOSING state, how long it's been closing (ms).
    pub closing_duration_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExposureSummary {
    pub exposures: usize,
    pub bot_positions: usize,
    pub manual_holdings: usize,
    pub max_open_positions: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MarketTop {
    pub symbol: String,

    pub bid: f64,
    pub ask: f64,
    pub bid_qty: f64,
    pub ask_qty: f64,
    pub spread_pct: f64,

    // depth20 snapshots
    pub depth_bid_usdt: f64,
    pub depth_ask_usdt: f64,
    pub imbalance: f64, // (bid-ask)/(bid+ask)

    // flow
    pub buy_usdt_60s: f64,
    pub sell_usdt_60s: f64,
    pub vpin: f64,
    /// Effective VPIN limit used by the strategy (may be adaptive).
    #[serde(default)]
    pub vpin_limit: f64,
    /// Internal timestamp for exponential-decay "last 60s" flow approximation.
    /// Not required by UI, but keeps buy/sell_usdt_60s meaningful as a rolling window.
    #[serde(default)]
    pub flow_last_ms: i64,
    /// Per-symbol consecutive confirmation ticks for entry (anti-fakeout).
    #[serde(default)]
    pub confirm_buy_ticks: u32,

    // indicators
    pub ema: f64,
    /// 15m EMA used for trend filter (macro direction).
    #[serde(default)]
    pub ema_15m: f64,
    /// 15m EMA slope (percent) between the last two closed 15m candles.
    #[serde(default)]
    pub ema_15m_slope_pct: f64,
    /// Last closed 15m kline open time (ms).
    #[serde(default)]
    pub last_kline_15m_close_ms: u64,
    /// Last closed 15m candle close price (for transparency / debugging).
    #[serde(default)]
    pub last_15m_close: f64,
    /// Derived trend flag (true when 15m trend is considered bullish).
    #[serde(default)]
    pub trend_15m_ok: bool,
    /// 15m directional deviation below EMA15m (percent). Example: 0.80 means 0.80% below EMA15m.
    #[serde(default)]
    pub dev_below_ema15m_pct: f64,
    /// Rolling P85 (85th percentile) of dev_below_ema15m_pct for this symbol (computed from recent 15m closes).
    #[serde(default)]
    pub dev15m_p85: f64,
    /// Regime lane: "A" = trend/pullback, "B" = absorption-reversion (when trend is not OK).
    #[serde(default)]
    pub lane: String,
    /// Lane B: absorption confirmation score (0..3).
    #[serde(default)]
    pub lane_b_absorb_score: u32,
    #[serde(default)]
    pub lane_b_flow_flip: bool,
    #[serde(default)]
    pub lane_b_price_reclaim: bool,
    #[serde(default)]
    pub lane_b_bid_depth_strong: bool,
    pub rsi: f64,
    #[serde(default)]
    pub indicators_ready: bool,
    #[serde(default)]
    pub seeded_candles: u32,
    #[serde(default)]
    pub last_kline_close_ms: u64,
    /// Long-only directional deviation (percent number). Example: 0.07 means 0.07% below EMA.
    #[serde(default)]
    pub dev_below_ema_pct: f64,
    #[serde(default)]
    pub atr_pct: f64, // percent, e.g. 0.32 means 0.32%
    #[serde(default)]
    pub dynamic_threshold_pct: f64, // percent (pre-clamp / before policy), for debugging
    #[serde(default)]
    pub final_threshold_pct: f64, // percent, e.g. 0.62 means 0.62%
    #[serde(default)]
    pub deviation_pct_fraction: f64, // fraction, e.g. 0.0013 means 0.13%
    #[serde(default)]
    pub final_threshold_pct_percent: f64, // percent copy for explicit units
    #[serde(default)]
    pub why_not: String, // per-symbol debug reason
    /// Primary blocker category for this symbol (derived from the real strategy gate order).
    /// Examples: "TREND15M_BLOCK", "ABOVE_EMA", "DEV_LT_THR", "RSI", "PASS".
    #[serde(default)]
    pub primary_blocker: String,
    /// Optional additional blockers/hints (not guaranteed exhaustive).
    #[serde(default)]
    pub secondary_blockers: Vec<String>,

    /// Spot balance truth for the base asset of this symbol (from REST /api/v3/account).
    #[serde(default)]
    pub base_free: f64,
    #[serde(default)]
    pub base_locked: f64,
    #[serde(default)]
    pub base_total: f64,

    /// Open orders truth for this symbol (from REST /api/v3/openOrders).
    #[serde(default)]
    pub open_orders_count: u32,
    #[serde(default)]
    pub open_sell_orders_count: u32,
    /// If the last openOrders REST call failed, store the error string here (best-effort).
    #[serde(default)]
    pub open_orders_last_error: String,
    pub last_price: f64,
    pub deviation_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Position {
    pub symbol: String,
    pub side: String, // "LONG" (Spot long-only)

    // sizing
    pub qty: f64,
    pub entry_price: f64,

    // exits
    pub tp_price: f64,
    pub sl_stop: f64,
    pub sl_limit: f64,

    // lifecycle
    pub opened_at_ms: i64,
    pub stage: String, // "WORKING" | "ENTRY_FILLED" | "CLOSED" | "CANCELED"

    // client ids (so we can match executionReport reliably)
    pub list_client_order_id: String,
    pub working_client_order_id: String,
    pub tp_client_order_id: String,
    pub sl_client_order_id: String,
    /// Optional client id for time-exit (market sell) so we can mark CLOSED_TIME on executionReport.
    #[serde(default)]
    pub time_exit_client_order_id: Option<String>,

    // exchange ids (optional)
    pub oco_list_id: Option<i64>,

    /// If true, this position was adopted from an existing Spot holding (not opened by the bot).
    #[serde(default)]
    pub adopted: bool,
    /// Whether the bot has placed/confirmed an OCO (TP/SL) for this position.
    #[serde(default)]
    pub oco_active: bool,
    /// Whether this entry fill has already been counted into runtime counters (prevents double-counting).
    #[serde(default)]
    pub entry_counted: bool,
    /// Human-readable note (e.g., "adopted: live not allowed, no OCO placed").
    #[serde(default)]
    pub note: String,
    /// Throttle for OCO backfill attempts (ms since epoch). Prevents repeated REST calls/spam.
    #[serde(default)]
    pub last_oco_attempt_ms: i64,

    // =========================================================================
    // UNSTUCK / CLOSING STATE TRACKING
    // =========================================================================

    /// When the position entered CLOSING state (ms since epoch). 0 if not closing.
    #[serde(default)]
    pub closing_started_ms: i64,

    /// Number of exit attempts for this position (incremented on each close/force-close attempt).
    #[serde(default)]
    pub exit_attempts: u32,

    /// Last exit action taken (e.g., "OCO_PLACED", "TIME_EXIT", "FORCE_CLOSE_MARKET").
    #[serde(default)]
    pub last_exit_action: String,

    /// Last exit error encountered (if any).
    #[serde(default)]
    pub last_exit_error: String,

    /// Whether this position was force-closed due to timeout.
    #[serde(default)]
    pub force_closed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdoptRequest {
    pub symbol: String,
    #[serde(default)]
    pub place_oco: bool,
    #[serde(default)]
    pub ts_ms: i64,
}

impl Default for AdoptRequest {
    fn default() -> Self {
        Self {
            symbol: "".into(),
            place_oco: true,
            ts_ms: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloseRequest {
    pub symbol: String,
    #[serde(default)]
    pub ts_ms: i64,
}

impl Default for CloseRequest {
    fn default() -> Self {
        Self {
            symbol: "".into(),
            ts_ms: 0,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BotRuntime {
    pub paused: bool,
    pub kill_switch: bool,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub live_trading_enabled: bool,
    #[serde(default)]
    pub live_env_ok: bool,
    /// "DISARMED" | "ARMED"
    #[serde(default)]
    pub live_trading: String,
    #[serde(default)]
    pub live_allowed: bool,
    #[serde(default)]
    pub live_allowed_reason: String,
    pub trades_today: u32,
    #[serde(default)]
    pub signals_today: u32,
    /// Filled entry BUY count today (real fills only).
    #[serde(default)]
    pub entry_fills_today: u32,
    /// Filled exit SELL count today (real fills only: TP/SL/time-exit/manual-exit).
    #[serde(default)]
    pub exit_fills_today: u32,
    pub last_entry_ms: i64,
    pub last_decision: String,
    pub last_reason: String,

    // عرض إعدادات مباشرة في المنصة (mirror)
    pub max_trades_per_day: u32,
    pub min_seconds_between_entries: u64,
    pub max_open_positions: u32,

    // Holding awareness runtime settings (mutable via UI)
    #[serde(default)]
    pub holding_awareness_enabled: bool,
    #[serde(default)]
    pub holding_min_usdt_value: f64,
    /// "block" | "warn"
    #[serde(default)]
    pub holding_policy: String,

    // 내부적으로 فقط: نستخدمه لإعادة تعيين trades_today يوميًا بدون العبث بـ last_decision
    #[serde(default)]
    pub last_reset_day_utc: String,

    // Per-symbol trade counts today (for per-symbol cap enforcement).
    #[serde(default)]
    pub trades_today_by_symbol: HashMap<String, u32>,

    // Trades remaining until daily cap (account-wide).
    #[serde(default)]
    pub trades_remaining: u32,

    // Per-symbol cap (default 4).
    #[serde(default)]
    pub max_trades_per_symbol: u32,

    // Cooldown state (exposed for UI).
    #[serde(default)]
    pub cooldown_active: bool,
    #[serde(default)]
    pub cooldown_until_ms: i64,

    // Current blocked reason (why no trade right now).
    #[serde(default)]
    pub blocked_reason: String,

    // Hold time constraints (minutes).
    #[serde(default)]
    pub min_hold_minutes: u32,
    #[serde(default)]
    pub max_hold_minutes: u32,

    // Configured symbols (fixed basket for stability).
    #[serde(default)]
    pub configured_symbols: Vec<String>,

    // Operator control: request force close for a specific symbol (set via /api/control/force_close_market).
    #[serde(default)]
    pub force_close_symbol: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AccountSnap {
    pub usdt_free: f64,
    pub btc_free: f64,
    pub eth_free: f64,
    #[serde(default)]
    pub balances_free: HashMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppState {
    pub markets: HashMap<String, MarketTop>,
    pub positions: Vec<Position>,
    pub runtime: BotRuntime,
    pub account: AccountSnap,
    #[serde(default)]
    pub manual_holdings: Vec<ManualHolding>,
    #[serde(default)]
    pub per_symbol_debug: HashMap<String, String>,
    #[serde(default)]
    pub diagnostics: Diagnostics,
    #[serde(default)]
    pub exposure_summary: ExposureSummary,

    /// Session-based trading state (Asia/London/NY UTC sessions).
    #[serde(default)]
    pub session: SessionState,

    /// Risk management state (daily loss, cooldown, circuit breakers).
    #[serde(default)]
    pub risk: RiskState,

    /// Order flow state per symbol (CVD/Delta rolling windows).
    #[serde(default)]
    pub order_flow: HashMap<String, OrderFlowState>,

    /// Control-plane queue for "Adopt & Manage" requests.
    /// Internal only: not exposed in /api/state.
    #[serde(default, skip_serializing, skip_deserializing)]
    pub adopt_queue: Vec<AdoptRequest>,
    /// Control-plane queue for manual close requests.
    /// Internal only: not exposed in /api/state.
    #[serde(default, skip_serializing, skip_deserializing)]
    pub close_queue: Vec<CloseRequest>,

    /// Control-plane: request an immediate REST reconciliation (helps clear stuck exposure quickly).
    /// Internal only: not exposed in /api/state.
    #[serde(default, skip_serializing, skip_deserializing)]
    pub reconcile_requested: bool,

    /// Control-plane: request to forget a stale internal position (ONLY if Binance truth says it's closed).
    /// Internal only: not exposed in /api/state.
    #[serde(default, skip_serializing, skip_deserializing)]
    pub forget_queue: Vec<ForgetRequest>,

    /// Control-plane: panic button (cancel orders, optionally flatten).
    /// Internal only: not exposed in /api/state.
    #[serde(default, skip_serializing, skip_deserializing)]
    pub panic_queue: Vec<PanicRequest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForgetRequest {
    pub symbol: String,
    pub ts_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanicRequest {
    pub mode: String,           // "cancel" | "flatten"
    pub include_manual: bool,   // if true, also sell manual holdings for tracked symbols
    pub ts_ms: i64,
}

/// Response from reconcile endpoint with detailed actions taken.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReconcileResponse {
    /// Whether any changes were applied.
    pub applied: bool,
    /// List of actions taken during reconciliation.
    pub actions: Vec<String>,
    /// Reasons for each action.
    pub reasons: Vec<String>,
    /// Number of ghost positions cleared.
    pub ghost_positions_cleared: u32,
    /// Number of positions synced.
    pub positions_synced: u32,
    /// Timestamp of reconciliation (ms since epoch).
    pub ts_ms: i64,
    /// Any errors encountered (non-fatal).
    pub errors: Vec<String>,
}

/// Exchange snapshot for debugging (no secrets).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExchangeSnapshot {
    /// Number of open orders across all symbols.
    pub open_orders_count: u32,
    /// Number of OCO order lists.
    pub oco_orders_count: u32,
    /// Balances for configured symbols (base asset -> {free, locked, total}).
    pub balances: HashMap<String, BalanceInfo>,
    /// Latest trade timestamps per symbol.
    pub latest_trade_ms: HashMap<String, i64>,
    /// Current WS mode ("WS" or "REST_FALLBACK").
    pub ws_mode: String,
    /// Last successful reconcile timestamp.
    pub reconcile_last_ok_ms: i64,
    /// Last reconcile error (if any).
    pub reconcile_last_error: String,
    /// Number of local positions.
    pub local_positions_count: u32,
    /// Local position symbols.
    pub local_position_symbols: Vec<String>,
    /// Timestamp of this snapshot.
    pub snapshot_ts_ms: i64,
    /// Ghost position candidates (local position but no Binance holding).
    pub ghost_candidates: Vec<String>,
}

/// Balance info for a single asset.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BalanceInfo {
    pub free: f64,
    pub locked: f64,
    pub total: f64,
}
