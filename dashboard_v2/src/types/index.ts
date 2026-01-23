export interface MarketTop {
  symbol: string;
  bid: number;
  ask: number;
  bid_qty: number;
  ask_qty: number;
  spread_pct: number;
  depth_bid_usdt: number;
  depth_ask_usdt: number;
  imbalance: number;
  buy_usdt_60s: number;
  sell_usdt_60s: number;
  vpin: number;
  vpin_limit: number;
  flow_last_ms: number;
  confirm_buy_ticks: number;
  ema: number;
  ema_15m: number;
  ema_15m_slope_pct: number;
  last_kline_15m_close_ms: number;
  last_15m_close: number;
  trend_15m_ok: boolean;
  dev_below_ema15m_pct: number;
  dev15m_p85: number;
  lane: string;
  lane_b_absorb_score: number;
  lane_b_flow_flip: boolean;
  lane_b_price_reclaim: boolean;
  lane_b_bid_depth_strong: boolean;
  rsi: number;
  indicators_ready: boolean;
  seeded_candles: number;
  last_kline_close_ms: number;
  dev_below_ema_pct: number;
  atr_pct: number;
  dynamic_threshold_pct: number;
  final_threshold_pct: number;
  deviation_pct_fraction: number;
  final_threshold_pct_percent: number;
  why_not: string;
  primary_blocker: string;
  secondary_blockers: string[];
  base_free: number;
  base_locked: number;
  base_total: number;
  open_orders_count: number;
  open_sell_orders_count: number;
  open_orders_last_error: string;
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
  working_client_order_id: string;
  tp_client_order_id: string;
  sl_client_order_id: string;
  time_exit_client_order_id?: string;
  oco_list_id?: number;
  adopted: boolean;
  oco_active: boolean;
  entry_counted: boolean;
  note: string;
  last_oco_attempt_ms: number;
}

export interface BotRuntime {
  paused: boolean;
  kill_switch: boolean;
  dry_run: boolean;
  live_trading_enabled: boolean;
  live_env_ok: boolean;
  live_trading: string;
  live_allowed: boolean;
  live_allowed_reason: string;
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
  last_reset_day_utc: string;
  // New fields from PR2
  trades_today_by_symbol: Record<string, number>;
  trades_remaining: number;
  max_trades_per_symbol: number;
  cooldown_active: boolean;
  cooldown_until_ms: number;
  blocked_reason: string;
  min_hold_minutes: number;
  max_hold_minutes: number;
  configured_symbols: string[];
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
  last_market_ws_connect_ms: number;
  last_market_ws_error: string;
  rest_time_offset_ms: number;
  rest_last_time_sync_ms: number;
  heartbeat_seq: number;
  decision_log: DecisionEntry[];
  blocker_counts_60m: Record<string, number>;
  blocker_counts_60m_by_symbol: Record<string, Record<string, number>>;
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
  per_symbol_debug: Record<string, string>;
  diagnostics: Diagnostics;
  exposure_summary: ExposureSummary;
}

export type TradingSession = 'asia' | 'london' | 'newyork' | 'overlap' | 'off';

export interface SessionInfo {
  current: TradingSession;
  name: string;
  startHour: number;
  endHour: number;
  nextSession: TradingSession;
  minutesUntilNext: number;
}
