use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum HoldingBlockMode {
    #[serde(alias = "BlockNewBuys", alias = "block_new_buys", alias = "BLOCK_NEW_BUYS", alias = "block")]
    BlockNewBuys,
    #[serde(alias = "WarnOnly", alias = "warn_only", alias = "WARN_ONLY", alias = "warn")]
    WarnOnly,
}

fn default_holding_awareness_enabled() -> bool {
    true
}
fn default_holding_min_usdt_value() -> f64 {
    20.0
}
fn default_holding_block_mode() -> HoldingBlockMode {
    HoldingBlockMode::BlockNewBuys
}

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub app: AppCfg,
    pub binance: BinanceCfg,
    pub bot: BotCfg,
    pub strategy: StrategyCfg,
    pub quality: QualityCfg,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppCfg {
    pub http_addr: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BinanceCfg {
    pub rest_base: String,
    pub market_ws_base: String,
    pub ws_api_base: String,
    pub api_key_env: String,
    pub api_secret_env: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BotCfg {
    pub symbols: Vec<String>,
    pub max_open_positions: u32,
    pub max_trades_per_day: u32,
    pub min_seconds_between_entries: u64,
    pub entry_timeout_ms: u64,
    #[serde(default = "default_entry_fill_timeout_ms")]
    pub entry_fill_timeout_ms: u64,
    pub allow_taker_entry: bool,
    /// Force-close positions after this many minutes (0 disables time-exit).
    #[serde(default = "default_max_hold_minutes")]
    pub max_hold_minutes: u32,
    /// If maker entry doesn't fill within entry_fill_timeout_ms, cancel and fallback to MARKET (guarded).
    #[serde(default = "default_fallback_to_market")]
    pub fallback_to_market: bool,
    /// Slippage guard for fallback MARKET buy (basis points). If current ask is worse than entry*(1+bps), abort.
    #[serde(default = "default_max_slippage_bps")]
    pub max_slippage_bps: f64,
    #[serde(default = "default_dry_run")]
    pub dry_run: bool,
    #[serde(default = "default_live_trading_enabled")]
    pub live_trading_enabled: bool,
    pub max_notional_per_trade: f64,
    pub daily_loss_limit_pct: f64,
    pub paused: bool,

    /// For LIMIT_MAKER entry: nudge price slightly below best bid so Binance doesn't reject
    /// with "Order would immediately match and take" when spread is tiny.
    #[serde(default = "default_maker_nudge_pct")]
    pub maker_nudge_pct: f64,

    /// قفل مهني: إذا true لن يسمح بالتداول LIVE إلا عند وجود env AURORA_LIVE_OK=YES
    #[serde(default)]
    pub live_enabled: bool,

    /// فلتر الجلسات/السيولة (اختياري). OFF افتراضيًا لكن يمكن تشغيله من الداشبورد.
    #[serde(default)]
    pub session_filter_enabled: bool,

    /// recvWindow لطلبات Binance الموقعة (افتراضي 5000ms)
    #[serde(default = "default_recv_window_ms")]
    pub recv_window_ms: u64,

    /// Holding awareness: detect existing Spot holdings and treat them as exposure.
    #[serde(default = "default_holding_awareness_enabled")]
    pub holding_awareness_enabled: bool,
    #[serde(default = "default_holding_min_usdt_value")]
    pub holding_min_usdt_value: f64,
    #[serde(default = "default_holding_block_mode")]
    pub holding_block_mode: HoldingBlockMode,

    /// Session-based trading: UTC hours for each session.
    #[serde(default = "default_session_asia_start")]
    pub session_asia_start_utc: u32,
    #[serde(default = "default_session_asia_end")]
    pub session_asia_end_utc: u32,
    #[serde(default = "default_session_london_start")]
    pub session_london_start_utc: u32,
    #[serde(default = "default_session_london_end")]
    pub session_london_end_utc: u32,
    #[serde(default = "default_session_ny_start")]
    pub session_ny_start_utc: u32,
    #[serde(default = "default_session_ny_end")]
    pub session_ny_end_utc: u32,
    #[serde(default)]
    pub session_allow_weekend: bool,

    /// Risk management: cooldown settings.
    #[serde(default = "default_cooldown_after_loss_secs")]
    pub cooldown_after_loss_secs: u64,
    #[serde(default = "default_cooldown_after_win_secs")]
    pub cooldown_after_win_secs: u64,
    #[serde(default = "default_max_consecutive_losses")]
    pub max_consecutive_losses: u32,
    #[serde(default = "default_circuit_breaker_duration_mins")]
    pub circuit_breaker_duration_mins: u64,
    #[serde(default = "default_max_drawdown_pct")]
    pub max_drawdown_pct: f64,
    #[serde(default = "default_max_exposure_pct")]
    pub max_exposure_pct: f64,

    /// Per-symbol trade cap (default 4).
    #[serde(default = "default_max_trades_per_symbol")]
    pub max_trades_per_symbol: u32,

    /// Minimum hold time in minutes (default 5, unless SL hit).
    #[serde(default = "default_min_hold_minutes")]
    pub min_hold_minutes: u32,

    // =========================================================================
    // UNSTUCK / RECONCILIATION / WS WATCHDOG CONFIG
    // =========================================================================

    /// Reconciliation interval in seconds (default 15). REST source-of-truth polling.
    #[serde(default = "default_reconcile_interval_secs")]
    pub reconcile_interval_secs: u64,

    /// Maximum seconds to wait for a position in CLOSING state before force-closing (default 60).
    #[serde(default = "default_max_close_wait_secs")]
    pub max_close_wait_secs: u64,

    /// Force close mode: "MARKET" or "IOC" (default "MARKET").
    #[serde(default = "default_force_close_mode")]
    pub force_close_mode: String,

    /// WS watchdog timeout in seconds. If no user-stream events for this long, switch to REST_FALLBACK (default 30).
    #[serde(default = "default_ws_watchdog_timeout_secs")]
    pub ws_watchdog_timeout_secs: u64,

    /// Enable auto-import of holdings detected on exchange but missing internally (default true).
    #[serde(default = "default_auto_import_holdings")]
    pub auto_import_holdings: bool,

    /// Market data staleness threshold in milliseconds. Block entries if last tick age > this value (default 10000 = 10s).
    #[serde(default = "default_market_data_stale_ms")]
    pub market_data_stale_ms: i64,
}

fn default_dry_run() -> bool {
    true
}

fn default_live_trading_enabled() -> bool {
    false
}

fn default_maker_nudge_pct() -> f64 {
    0.00005 // 0.005%
}

fn default_recv_window_ms() -> u64 {
    5000
}

fn default_entry_fill_timeout_ms() -> u64 {
    10_000
}

fn default_max_hold_minutes() -> u32 {
    20
}

fn default_fallback_to_market() -> bool {
    true
}

fn default_max_slippage_bps() -> f64 {
    25.0
}

fn default_confirm_ticks() -> u32 {
    2
}

fn default_trend_15m_enabled() -> bool {
    true
}
fn default_trend_15m_ema_period() -> u32 {
    50
}
fn default_trend_15m_min_slope_pct() -> f64 {
    0.0
}

fn default_trend_15m_buffer_pct() -> f64 {
    0.40
}

fn default_ema_pullback_band_pct() -> f64 {
    0.30
}

fn default_reconcile_interval_secs() -> u64 {
    15
}

fn default_max_close_wait_secs() -> u64 {
    60
}

fn default_force_close_mode() -> String {
    "MARKET".to_string()
}

fn default_ws_watchdog_timeout_secs() -> u64 {
    30
}

fn default_auto_import_holdings() -> bool {
    true
}

fn default_market_data_stale_ms() -> i64 {
    10_000 // 10 seconds
}

fn default_max_trades_per_symbol() -> u32 {
    4
}

fn default_min_hold_minutes() -> u32 {
    5
}

#[derive(Debug, Clone, Deserialize)]
pub struct StrategyCfg {
    pub ema_period: u32,
    pub rsi_period: u32,
    pub rsi_buy: f64,
    /// Require N consecutive TryBuy evaluations before firing an entry (anti-fakeout).
    #[serde(default = "default_confirm_ticks")]
    pub confirm_ticks: u32,
    /// Enable 15m trend filter: only buy when macro trend is bullish.
    #[serde(default = "default_trend_15m_enabled")]
    pub trend_15m_enabled: bool,
    #[serde(default = "default_trend_15m_ema_period")]
    pub trend_15m_ema_period: u32,
    /// Minimum EMA slope (percent) for trend to be considered bullish.
    #[serde(default = "default_trend_15m_min_slope_pct")]
    pub trend_15m_min_slope_pct: f64,
    /// Allow trend to be considered OK even if close15m is slightly below ema15m (buffer percent).
    /// Example: 0.20 means allow up to 0.20% below ema15m.
    #[serde(default = "default_trend_15m_buffer_pct")]
    pub trend_15m_buffer_pct: f64,
    /// Trend-Pullback mode: when trend_15m_ok=true, allow entries even if mid is ABOVE EMA,
    /// as long as mid is within this percent band above EMA.
    #[serde(default = "default_ema_pullback_band_pct")]
    pub ema_pullback_band_pct: f64,
    pub min_deviation_pct: f64,
    pub max_deviation_pct: f64,
    pub tp_pct: f64,
    pub sl_stop_pct: f64,
    pub sl_limit_extra_pct: f64,

    /// Enable regime-adaptive threshold (ATR-like from mid-price deltas).
    /// Default false for safety; enable explicitly to change behavior.
    #[serde(default)]
    pub regime_adaptive_enabled: bool,
    #[serde(default = "default_atr_period_u32")]
    #[serde(alias = "atr_period")]
    pub atr_period: u32,
    #[serde(default = "default_atr_mult")]
    #[serde(alias = "atr_mult")]
    pub atr_multiplier: f64,
    #[serde(default = "default_atr_fallback_pct")]
    pub atr_fallback_pct: f64,
    #[serde(default = "default_thr_floor")]
    #[serde(alias = "deviation_floor_pct")]
    pub thr_floor_pct: f64,
    #[serde(default = "default_thr_cap")]
    pub thr_cap_pct: f64,
    #[serde(default = "default_spread_k")]
    pub spread_penalty_k: f64,
    #[serde(default = "default_depth_penalty_pct")]
    pub depth_penalty_pct: f64,
    #[serde(default = "default_liq_k")]
    pub liq_penalty_k: f64,
    #[serde(default = "default_session_boost")]
    pub session_boost_pct: f64,

    /// Regime-adaptive thresholds (percent units, e.g. 0.45 = 0.45%)
    #[serde(default = "default_base_min_deviation_pct")]
    pub base_min_deviation_pct: f64,
    #[serde(default = "default_base_max_deviation_pct")]
    pub base_max_deviation_pct: f64,
    #[serde(default = "default_session_boost_enabled")]
    pub session_boost_enabled: bool,

    /// Lane B: Absorption Reversion (active when trend_15m_ok=false).
    /// Allows carefully-filtered mean-reversion entries during macro downtrends
    /// to avoid very long "no trade" periods.
    #[serde(default = "default_lane_b_enabled")]
    pub lane_b_enabled: bool,
    /// Dislocation threshold: require dev15m >= max(thr*mult, min_dislocation).
    #[serde(default = "default_lane_b_dislocation_mult")]
    pub lane_b_dislocation_mult: f64,
    #[serde(default = "default_lane_b_min_dislocation_pct")]
    pub lane_b_min_dislocation_pct: f64,
    /// Volatility cap: require atr_pct <= cap (percent units).
    #[serde(default = "default_lane_b_atr_cap_pct")]
    pub lane_b_atr_cap_pct: f64,
    /// VPIN strictness: require vpin <= vpin_limit * mult.
    #[serde(default = "default_lane_b_vpin_mult")]
    pub lane_b_vpin_mult: f64,
    /// VPIN soft-zone: if vpin > vpin_limit*soft_mult, only allow when Lane B is STRONG and reduce size.
    #[serde(default = "default_lane_b_vpin_soft_mult")]
    pub lane_b_vpin_soft_mult: f64,
    /// VPIN hard-block: always block when vpin > vpin_limit*hard_mult.
    #[serde(default = "default_lane_b_vpin_hard_mult")]
    pub lane_b_vpin_hard_mult: f64,
    /// Size multiplier when entering in VPIN soft-zone (only allowed in strong conditions).
    #[serde(default = "default_lane_b_vpin_soft_size_factor")]
    pub lane_b_vpin_soft_size_factor: f64,
    /// Sell-pressure cap: require sell_60s <= buy_60s * ratio_max.
    #[serde(default = "default_lane_b_sell_buy_ratio_max")]
    pub lane_b_sell_buy_ratio_max: f64,
    /// Lane B RSI tiers (to avoid buying late bounces):
    /// - Normal: rsi <= rsi_buy
    /// - Micro:  rsi_buy < rsi <= lane_b_rsi_micro_max (only when Lane B is STRONG)
    /// - Block:  rsi > lane_b_rsi_micro_max
    #[serde(default = "default_lane_b_rsi_micro_max")]
    pub lane_b_rsi_micro_max: f64,
    #[serde(default = "default_lane_b_rsi_micro_size_factor")]
    pub lane_b_rsi_micro_size_factor: f64,
    /// Absorption confirmation: require score >= min_score (0..3).
    #[serde(default = "default_lane_b_absorb_min_score")]
    pub lane_b_absorb_min_score: u32,
    /// Percentile gate: require dev15m >= P(p) of recent dev15m samples.
    #[serde(default = "default_lane_b_quantile_enabled")]
    pub lane_b_quantile_enabled: bool,
    #[serde(default = "default_lane_b_quantile_p")]
    pub lane_b_quantile_p: f64,
    /// How many recent 15m closes to keep for percentile computation (e.g. 48 = 12h).
    #[serde(default = "default_lane_b_quantile_window_15m")]
    pub lane_b_quantile_window_15m: usize,
    /// Minimum sample count before enabling percentile gate (warmup).
    #[serde(default = "default_lane_b_quantile_min_samples")]
    pub lane_b_quantile_min_samples: usize,
    /// Slack (fraction) for percentile gate. Example 0.03 allows dev15m >= p85*(1-0.03).
    #[serde(default = "default_lane_b_quantile_slack")]
    pub lane_b_quantile_slack: f64,
    /// Lane B: allow a MICRO entry when dev15m is slightly below the P85 requirement,
    /// as long as absorption confirmation is met (score>=min) and microstructure is strong.
    /// Units: percent points (0.05 means 0.05%).
    #[serde(default = "default_lane_b_p85_nearmiss_gap_pct")]
    pub lane_b_p85_nearmiss_gap_pct: f64,
    /// Hard kill for Lane B when downtrend is too steep (EMA15m slope too negative).
    #[serde(default = "default_lane_b_min_slope_pct")]
    pub lane_b_min_slope_pct: f64,
    /// Hard kill for Lane B when close15m is too far below EMA15m (percent).
    #[serde(default = "default_lane_b_max_ema15m_dist_pct")]
    pub lane_b_max_ema15m_dist_pct: f64,
    /// Optional per-symbol override for Lane B max EMA15m distance (BTCUSDT).
    /// If set, overrides `lane_b_max_ema15m_dist_pct` for BTC only.
    #[serde(default)]
    pub lane_b_max_ema15m_dist_pct_btc: Option<f64>,
    /// Optional per-symbol override for Lane B max EMA15m distance (ETHUSDT).
    /// If set, overrides `lane_b_max_ema15m_dist_pct` for ETH only.
    #[serde(default)]
    pub lane_b_max_ema15m_dist_pct_eth: Option<f64>,
}

fn default_atr_fallback_pct() -> f64 {
    0.25
}
fn default_depth_penalty_pct() -> f64 {
    0.05
}

fn default_base_min_deviation_pct() -> f64 {
    0.45
}
fn default_base_max_deviation_pct() -> f64 {
    1.50
}
fn default_session_boost_enabled() -> bool {
    true
}

// --- Lane B (Absorption Reversion) defaults ---
fn default_lane_b_enabled() -> bool {
    true
}
fn default_lane_b_dislocation_mult() -> f64 {
    1.6
}
fn default_lane_b_min_dislocation_pct() -> f64 {
    0.25
}
fn default_lane_b_atr_cap_pct() -> f64 {
    0.12
}
fn default_lane_b_vpin_mult() -> f64 {
    0.80
}
fn default_lane_b_vpin_soft_mult() -> f64 {
    1.05
}
fn default_lane_b_vpin_hard_mult() -> f64 {
    1.15
}
fn default_lane_b_vpin_soft_size_factor() -> f64 {
    0.50
}
fn default_lane_b_sell_buy_ratio_max() -> f64 {
    1.15
}
fn default_lane_b_rsi_micro_max() -> f64 {
    72.0
}
fn default_lane_b_rsi_micro_size_factor() -> f64 {
    0.30
}
fn default_lane_b_absorb_min_score() -> u32 {
    2
}
fn default_lane_b_quantile_enabled() -> bool {
    true
}
fn default_lane_b_quantile_p() -> f64 {
    0.85
}
fn default_lane_b_quantile_window_15m() -> usize {
    48
}
fn default_lane_b_quantile_min_samples() -> usize {
    16
}
fn default_lane_b_quantile_slack() -> f64 {
    0.03
}
fn default_lane_b_p85_nearmiss_gap_pct() -> f64 {
    // Percent points (e.g. 0.06 means 0.06%).
    // Only used for Lane B MICRO override when dev15m is just below the P85 requirement.
    0.06
}
fn default_lane_b_min_slope_pct() -> f64 {
    -0.06
}
fn default_lane_b_max_ema15m_dist_pct() -> f64 {
    1.20
}

fn default_atr_period_u32() -> u32 {
    14
}
fn default_atr_mult() -> f64 {
    1.2
}
fn default_thr_floor() -> f64 {
    0.35
}
fn default_thr_cap() -> f64 {
    1.50
}
fn default_spread_k() -> f64 {
    8.0
}
fn default_liq_k() -> f64 {
    0.5
}
fn default_session_boost() -> f64 {
    0.10
}

#[derive(Debug, Clone, Deserialize)]
pub struct QualityCfg {
    pub max_spread_pct: f64,
    pub min_depth_usdt: f64,
    #[serde(default)]
    pub min_depth_usdt_btc: Option<f64>,
    #[serde(default)]
    pub min_depth_usdt_eth: Option<f64>,
    pub depth_levels: u32,

    pub vpin_window: usize,
    pub max_vpin: f64,
    /// Enable an adaptive VPIN limit driven by recent flow (buy+sell over ~60s).
    #[serde(default = "default_vpin_adaptive_enabled")]
    pub vpin_adaptive_enabled: bool,
    /// Lower bound for adaptive VPIN limit.
    #[serde(default = "default_vpin_limit_min")]
    pub vpin_limit_min: f64,
    /// Upper bound for adaptive VPIN limit.
    #[serde(default = "default_vpin_limit_max")]
    pub vpin_limit_max: f64,
    /// Flow scale (USDT over ~60s) where adaptive VPIN limit approaches its upper bound.
    #[serde(default = "default_vpin_flow_scale_usdt")]
    pub vpin_flow_scale_usdt: f64,
    /// If allow_taker_entry=true, require ask depth >= min_depth_usdt * multiplier (in addition to bid depth).
    #[serde(default = "default_min_taker_depth_multiplier")]
    pub min_taker_depth_multiplier: f64,
    #[serde(default = "default_min_imbalance")]
    pub min_imbalance: f64,
    #[serde(default = "default_max_vpin_for_entry")]
    pub max_vpin_for_entry: f64,
    #[serde(default = "default_min_flow_usdt_60s")]
    pub min_flow_usdt_60s: f64,
    pub vpin_bucket_usdt_btc: f64,
    pub vpin_bucket_usdt_eth: f64,
}

fn default_min_imbalance() -> f64 {
    0.05
}
fn default_max_vpin_for_entry() -> f64 {
    0.25
}
fn default_min_flow_usdt_60s() -> f64 {
    3000.0
}

fn default_vpin_adaptive_enabled() -> bool {
    true
}
fn default_vpin_limit_min() -> f64 {
    0.55
}
fn default_vpin_limit_max() -> f64 {
    0.75
}
fn default_vpin_flow_scale_usdt() -> f64 {
    20_000.0
}

fn default_min_taker_depth_multiplier() -> f64 {
    0.10
}

// Session defaults (UTC hours)
fn default_session_asia_start() -> u32 { 0 }
fn default_session_asia_end() -> u32 { 9 }
fn default_session_london_start() -> u32 { 7 }
fn default_session_london_end() -> u32 { 16 }
fn default_session_ny_start() -> u32 { 13 }
fn default_session_ny_end() -> u32 { 22 }

// Risk management defaults
fn default_cooldown_after_loss_secs() -> u64 { 300 }
fn default_cooldown_after_win_secs() -> u64 { 60 }
fn default_max_consecutive_losses() -> u32 { 3 }
fn default_circuit_breaker_duration_mins() -> u64 { 60 }
fn default_max_drawdown_pct() -> f64 { 5.0 }
fn default_max_exposure_pct() -> f64 { 30.0 }

pub fn load_config(path: &str) -> anyhow::Result<Config> {
    let raw = std::fs::read_to_string(path)?;
    let cfg: Config = toml::from_str(&raw)?;
    Ok(cfg)
}
