use crate::config::Config;
use crate::state::{BotRuntime, MarketTop};
use crate::sessions::SessionState;
use crate::risk::RiskState;
use crate::order_flow::OrderFlowState;

#[derive(Debug, Clone)]
pub struct Signal {
    pub symbol: String,
    pub entry_price: f64,
    pub reason: String,
    /// Multiplier applied to max_notional_per_trade for micro entries (Lane B soft-override).
    pub notional_factor: f64,
}

#[derive(Debug, Clone)]
pub enum Decision {
    NoTrade { reason: String },
    TryBuy(Signal),
}

/// Check session-based trading gate. Returns Err with reason if blocked.
pub fn check_session_gate(session: &SessionState) -> Result<(), String> {
    if !session.is_trading_allowed {
        return Err(format!(
            "SESSION_BLOCKED current={:?} weekend={}",
            session.current_session, session.is_weekend
        ));
    }
    Ok(())
}

/// Check risk management gates. Returns Err with reason if blocked.
pub fn check_risk_gate(risk: &RiskState) -> Result<(), String> {
    use crate::risk::CircuitBreakerStatus;
    
    if risk.circuit_breaker_status == CircuitBreakerStatus::Tripped {
        return Err(format!(
            "CIRCUIT_BREAKER_TRIPPED daily_pnl={:.2}% reason={}",
            risk.daily_pnl_pct, risk.circuit_breaker_reason
        ));
    }
    if risk.in_cooldown {
        return Err(format!(
            "COOLDOWN_ACTIVE until={} consecutive_losses={}",
            risk.cooldown_until_ms, risk.consecutive_losses
        ));
    }
    if risk.daily_loss_limit_hit {
        return Err(format!(
            "DAILY_LOSS_LIMIT daily_pnl={:.2}%",
            risk.daily_pnl_pct
        ));
    }
    if risk.exposure_limit_hit {
        return Err(format!(
            "EXPOSURE_LIMIT exposure={:.1}%",
            risk.current_exposure_pct
        ));
    }
    Ok(())
}

/// Check order flow gates. Returns Err with reason if blocked.
pub fn check_order_flow_gate(of: &OrderFlowState, max_vpin: f64) -> Result<(), String> {
    if of.vpin > max_vpin && of.flow_toxicity == "HIGH" {
        return Err(format!(
            "ORDER_FLOW_TOXIC vpin={:.3} > {:.3} toxicity={}",
            of.vpin, max_vpin, of.flow_toxicity
        ));
    }
    Ok(())
}

/// Check spread gate. Returns Err with reason if spread is too wide.
pub fn check_spread_gate(m: &MarketTop, max_spread_pct: f64) -> Result<(), String> {
    if m.bid <= 0.0 || m.ask <= 0.0 {
        return Err("SPREAD_BLOCKED no_quotes".to_string());
    }
    let mid = (m.bid + m.ask) * 0.5;
    if mid <= 0.0 {
        return Err("SPREAD_BLOCKED invalid_mid".to_string());
    }
    let spread_pct = (m.ask - m.bid) / mid;
    if spread_pct > max_spread_pct {
        return Err(format!(
            "SPREAD_BLOCKED spread={:.4}% > max={:.4}%",
            spread_pct * 100.0, max_spread_pct * 100.0
        ));
    }
    Ok(())
}

/// Check market data staleness gate. Returns Err with reason if market data is stale.
/// Blocks new entries when market WS is disconnected OR last tick age > max_stale_ms.
pub fn check_market_data_gate(
    market_ws_connected: bool,
    last_market_tick_ms: i64,
    now_ms: i64,
    max_stale_ms: i64,
) -> Result<(), String> {
    if !market_ws_connected {
        return Err("MARKET_DATA_STALE ws_disconnected".to_string());
    }
    if last_market_tick_ms > 0 {
        let age_ms = now_ms - last_market_tick_ms;
        if age_ms > max_stale_ms {
            return Err(format!(
                "MARKET_DATA_STALE age={}ms > max={}ms",
                age_ms, max_stale_ms
            ));
        }
    }
    Ok(())
}

/// Check exposure limit gate. Returns Err with reason if at max positions.
/// Counts BOTH OPEN and CLOSING positions (positions in CLOSING still block new entries).
pub fn check_exposure_gate(
    open_positions: usize,
    closing_positions: usize,
    max_open_positions: u32,
) -> Result<(), String> {
    let total = open_positions + closing_positions;
    if total >= max_open_positions as usize {
        return Err(format!(
            "EXPOSURE_LIMIT positions={} (open={} closing={}) >= max={}",
            total, open_positions, closing_positions, max_open_positions
        ));
    }
    Ok(())
}

/// Check per-symbol trade cap. Returns Err with reason if blocked.
pub fn check_symbol_trade_cap(
    rt: &BotRuntime,
    symbol: &str,
) -> Result<(), String> {
    let max_per_symbol = if rt.max_trades_per_symbol > 0 {
        rt.max_trades_per_symbol
    } else {
        4 // default per-symbol cap
    };
    let symbol_trades = rt.trades_today_by_symbol.get(symbol).copied().unwrap_or(0);
    if symbol_trades >= max_per_symbol {
        return Err(format!(
            "SYMBOL_CAP_REACHED {} trades={}/{} today",
            symbol, symbol_trades, max_per_symbol
        ));
    }
    Ok(())
}

/// Check account-wide daily trade cap. Returns Err with reason if blocked.
pub fn check_daily_trade_cap(rt: &BotRuntime) -> Result<(), String> {
    if rt.trades_today >= rt.max_trades_per_day {
        return Err(format!(
            "DAILY_CAP_REACHED trades={}/{} remaining=0",
            rt.trades_today, rt.max_trades_per_day
        ));
    }
    Ok(())
}

/// Check cooldown between entries. Returns Err with reason if blocked.
pub fn check_entry_cooldown(rt: &BotRuntime, now_ms: i64) -> Result<(), String> {
    if rt.cooldown_active && now_ms < rt.cooldown_until_ms {
        let remaining_secs = (rt.cooldown_until_ms - now_ms) / 1000;
        return Err(format!(
            "ENTRY_COOLDOWN remaining={}s",
            remaining_secs
        ));
    }
    let min_gap_ms = (rt.min_seconds_between_entries * 1000) as i64;
    if rt.last_entry_ms > 0 && now_ms - rt.last_entry_ms < min_gap_ms {
        let remaining_secs = (min_gap_ms - (now_ms - rt.last_entry_ms)) / 1000;
        return Err(format!(
            "MIN_ENTRY_GAP remaining={}s min={}s",
            remaining_secs, rt.min_seconds_between_entries
        ));
    }
    Ok(())
}

fn min_depth(cfg: &Config, symbol: &str) -> f64 {
    match symbol {
        "BTCUSDT" => cfg.quality.min_depth_usdt_btc.unwrap_or(cfg.quality.min_depth_usdt),
        "ETHUSDT" => cfg.quality.min_depth_usdt_eth.unwrap_or(cfg.quality.min_depth_usdt),
        _ => cfg.quality.min_depth_usdt,
    }
}

fn lane_b_max_ema15m_dist_pct(cfg: &Config, symbol: &str) -> f64 {
    match symbol {
        "BTCUSDT" => cfg
            .strategy
            .lane_b_max_ema15m_dist_pct_btc
            .unwrap_or(cfg.strategy.lane_b_max_ema15m_dist_pct),
        "ETHUSDT" => cfg
            .strategy
            .lane_b_max_ema15m_dist_pct_eth
            .unwrap_or(cfg.strategy.lane_b_max_ema15m_dist_pct),
        _ => cfg.strategy.lane_b_max_ema15m_dist_pct,
    }
}

fn effective_vpin_limit(cfg: &Config, m: &MarketTop) -> f64 {
    let flow = (m.buy_usdt_60s + m.sell_usdt_60s).max(0.0);
    if !cfg.quality.vpin_adaptive_enabled {
        return cfg.quality.max_vpin;
    }
    let min_l = cfg.quality.vpin_limit_min;
    let max_l = cfg.quality.vpin_limit_max.max(min_l);
    let scale = cfg.quality.vpin_flow_scale_usdt.max(1.0);
    let x = (flow / scale).max(0.0);
    let t = x / (1.0 + x);
    (min_l + (max_l - min_l) * t).clamp(0.0, 1.0)
}

fn lane_b_strong(cfg: &Config, m: &MarketTop) -> bool {
    let mid = (m.bid + m.ask) * 0.5;
    let buy = m.buy_usdt_60s.max(0.0);
    let sell = m.sell_usdt_60s.max(0.0);
    let flow_flip = buy >= sell;
    let price_reclaim = m.ema > 0.0 && mid >= m.ema;
    let depth_req = min_depth(cfg, &m.symbol);
    let bid_depth_strong = m.depth_bid_usdt >= (depth_req * 1.25);
    (flow_flip as u32) + (price_reclaim as u32) + (bid_depth_strong as u32) >= 3
}

pub fn confirm_required(cfg: &Config, m: &MarketTop) -> u32 {
    // Note: even if `trend_15m_enabled=false`, we still may run Lane B logic based on `trend_15m_ok` computed from data.
    // The confirm requirement should reflect what we see in-state, not a toggle.
    if cfg.strategy.lane_b_enabled && !m.trend_15m_ok && lane_b_strong(cfg, m) {
        1
    } else {
        cfg.strategy.confirm_ticks.max(1)
    }
}

/// Full decision function with session, risk, and order flow gates.
/// This is the main entry point for strategy decisions with all gates enforced.
pub fn decide_with_gates(
    cfg: &Config,
    rt: &BotRuntime,
    m: &MarketTop,
    session: &SessionState,
    risk: &RiskState,
    order_flow: Option<&OrderFlowState>,
    now_ms: i64,
) -> Decision {
    // Use extended version with default market data params (backward compatible)
    decide_with_gates_extended(
        cfg, rt, m, session, risk, order_flow, now_ms,
        true,  // market_ws_connected (assume connected for backward compat)
        now_ms, // last_market_tick_ms (assume fresh)
        0, 0,  // open_positions, closing_positions (will be checked elsewhere)
    )
}

/// Extended decision function with all gates including market data staleness and exposure.
pub fn decide_with_gates_extended(
    cfg: &Config,
    rt: &BotRuntime,
    m: &MarketTop,
    session: &SessionState,
    risk: &RiskState,
    order_flow: Option<&OrderFlowState>,
    now_ms: i64,
    market_ws_connected: bool,
    last_market_tick_ms: i64,
    open_positions: usize,
    closing_positions: usize,
) -> Decision {
    // === PRIORITY GATES (checked first, before any market analysis) ===
    
    // 1. Kill switch / pause (highest priority)
    if rt.kill_switch {
        return Decision::NoTrade { reason: "KILL_SWITCH".into() };
    }
    if rt.paused {
        return Decision::NoTrade { reason: "PAUSED".into() };
    }
    
    // 2. Market data staleness gate (block if WS disconnected or data stale > configured threshold)
    let max_stale_ms = cfg.bot.market_data_stale_ms;
    if let Err(reason) = check_market_data_gate(market_ws_connected, last_market_tick_ms, now_ms, max_stale_ms) {
        return Decision::NoTrade { reason };
    }
    
    // 3. Exposure limit gate (count OPEN + CLOSING positions)
    if open_positions > 0 || closing_positions > 0 {
        if let Err(reason) = check_exposure_gate(open_positions, closing_positions, rt.max_open_positions) {
            return Decision::NoTrade { reason };
        }
    }
    
    // 4. Session-based trading gate (Asia/London/NY UTC)
    if let Err(reason) = check_session_gate(session) {
        return Decision::NoTrade { reason };
    }
    
    // 5. Risk management gates (daily loss, cooldown, circuit breakers)
    if let Err(reason) = check_risk_gate(risk) {
        return Decision::NoTrade { reason };
    }
    
    // 6. Daily trade cap (account-wide)
    if let Err(reason) = check_daily_trade_cap(rt) {
        return Decision::NoTrade { reason };
    }
    
    // 7. Per-symbol trade cap
    if let Err(reason) = check_symbol_trade_cap(rt, &m.symbol) {
        return Decision::NoTrade { reason };
    }
    
    // 8. Entry cooldown (min_seconds_between_entries)
    if let Err(reason) = check_entry_cooldown(rt, now_ms) {
        return Decision::NoTrade { reason };
    }
    
    // 9. Order flow gate (if available)
    if let Some(of) = order_flow {
        let max_vpin = cfg.quality.max_vpin_for_entry;
        if let Err(reason) = check_order_flow_gate(of, max_vpin) {
            return Decision::NoTrade { reason };
        }
    }
    
    // 10. Spread gate (block entries when spread is too wide)
    let max_spread_pct = cfg.quality.max_spread_pct;
    if let Err(reason) = check_spread_gate(m, max_spread_pct) {
        return Decision::NoTrade { reason };
    }
    
    // === MARKET ANALYSIS GATES (original decide logic) ===
    decide_market_analysis(cfg, rt, m)
}

/// Original decide function - kept for backward compatibility.
/// Does NOT enforce session/risk/order_flow gates (use decide_with_gates for full gating).
pub fn decide(cfg: &Config, rt: &BotRuntime, m: &MarketTop) -> Decision {
    decide_market_analysis(cfg, rt, m)
}

/// Internal market analysis logic (separated from gate checks).
fn decide_market_analysis(cfg: &Config, rt: &BotRuntime, m: &MarketTop) -> Decision {
    // Gate order (FIRST blocker)
    if rt.kill_switch {
        return Decision::NoTrade { reason: "KILL_SWITCH".into() };
    }
    if rt.paused {
        return Decision::NoTrade { reason: "PAUSED".into() };
    }
    if m.ask <= 0.0 || m.bid <= 0.0 {
        return Decision::NoTrade { reason: "NO_BOOKTICKER".into() };
    }
    let mid = (m.bid + m.ask) * 0.5;
    if m.ema <= 0.0 || !m.indicators_ready {
        return Decision::NoTrade { reason: "WARMUP".into() };
    }

    // Multi-timeframe trend filter (15m):
    // Lane A: Trend/Pullback when trend_15m_ok=true.
    // Lane B: Absorption Reversion when trend_15m_ok=false (optional).
    let mut lane_b = false;
    if cfg.strategy.trend_15m_enabled {
        if m.last_kline_15m_close_ms == 0 || m.ema_15m <= 0.0 {
            return Decision::NoTrade { reason: "TREND15M_WARMUP".into() };
        }
        let slope_ok = !(cfg.strategy.trend_15m_min_slope_pct > 0.0
            && m.ema_15m_slope_pct < cfg.strategy.trend_15m_min_slope_pct);
        if !m.trend_15m_ok || !slope_ok {
            // Trend is not OK -> optionally enable Lane B instead of hard-block.
            lane_b = cfg.strategy.lane_b_enabled;
            if !lane_b {
                if !m.trend_15m_ok {
                    return Decision::NoTrade {
                        reason: format!(
                            "TREND15M_BLOCK close15m={:.2} < ema15m={:.2}",
                            m.last_15m_close, m.ema_15m
                        ),
                    };
                }
                return Decision::NoTrade {
                    reason: format!(
                        "TREND15M_SLOPE slope={:.4}% < min={:.4}%",
                        m.ema_15m_slope_pct, cfg.strategy.trend_15m_min_slope_pct
                    ),
                };
            }
        }
    }

    // Trend-pullback mode (Lane A):
    // - In uptrend (trend_15m_ok=true), allow entries even if mid is ABOVE EMA as long as within a small band.
    // - Require RSI<=55 in this mode to avoid chasing.
    let mut in_pullback_band = false;
    if !lane_b && cfg.strategy.trend_15m_enabled && m.trend_15m_ok && cfg.strategy.ema_pullback_band_pct > 0.0 {
        if mid >= m.ema {
            let above_pct = (mid - m.ema) / m.ema * 100.0;
            if above_pct <= cfg.strategy.ema_pullback_band_pct {
                in_pullback_band = true;
            } else {
                return Decision::NoTrade {
                    reason: format!(
                        "ABOVE_EMA mid={:.2} > ema={:.2} (+{:.3}% > band {:.3}%)",
                        mid, m.ema, above_pct, cfg.strategy.ema_pullback_band_pct
                    ),
                };
            }
        }
    } else if !lane_b {
        // Long-only default: only consider buys when price is BELOW EMA.
        if mid >= m.ema {
            return Decision::NoTrade {
                reason: format!("ABOVE_EMA mid={:.2} >= ema={:.2}", mid, m.ema),
            };
        }
    }
    if m.spread_pct > cfg.quality.max_spread_pct {
        return Decision::NoTrade {
            reason: format!(
                "SPREAD {:.4}% > {:.4}%",
                m.spread_pct * 100.0,
                cfg.quality.max_spread_pct * 100.0
            ),
        };
    }
    // Depth gate should be evaluated based on how we actually execute:
    // - We always start with LIMIT_MAKER at bid (even when allow_taker_entry=true due to maker->taker fallback).
    // - If allow_taker_entry=true, we may fallback to MARKET, so we also require some ask-side depth (scaled).
    let depth_req = min_depth(cfg, &m.symbol);
    let bid_depth = m.depth_bid_usdt;
    if bid_depth < depth_req {
        return Decision::NoTrade {
            reason: format!("DEPTH_BID {:.0} < {:.0}", bid_depth, depth_req),
        };
    }
    let ask_depth = m.depth_ask_usdt;
    if cfg.bot.allow_taker_entry {
        let mult = cfg.quality.min_taker_depth_multiplier.max(0.0).min(1.0);
        let ask_req = depth_req * mult;
        if ask_depth < ask_req {
            return Decision::NoTrade {
                reason: format!("DEPTH_ASK {:.0} < {:.0}", ask_depth, ask_req),
            };
        }
    }
    // Avoid making decisions on very low trade flow (also stabilizes VPIN-lite).
    let flow = (m.buy_usdt_60s + m.sell_usdt_60s).max(0.0);
    if flow < cfg.quality.min_flow_usdt_60s {
        return Decision::NoTrade {
            reason: format!("FLOW {:.0} < {:.0}", flow, cfg.quality.min_flow_usdt_60s),
        };
    }
    // Precompute VPIN limit once (used in Lane A pass reason + Lane B soft/hard zones).
    let vpin_limit = effective_vpin_limit(cfg, m);

    // Deviation gates:
    // - Lane A uses dev below EMA(1m) vs threshold (or pullback band).
    // - Lane B uses dev below EMA15m vs dislocation threshold (+ quantile gate), then requires absorption confirmation.
    let thr = if cfg.strategy.regime_adaptive_enabled {
        m.final_threshold_pct
    } else {
        cfg.strategy.min_deviation_pct * 100.0
    };
    // Lane A directional deviation (needed later in the final PASS reason).
    let dev_pct = m.dev_below_ema_pct.max(0.0);
    if lane_b {
        let mut flags: Vec<&'static str> = Vec::new();
        let mut notional_factor = 1.0_f64;

        // Precompute absorption primitives (also used for "strong override" below).
        let depth_req = min_depth(cfg, &m.symbol);
        let buy = m.buy_usdt_60s.max(0.0);
        let sell = m.sell_usdt_60s.max(0.0);
        let flow_flip = buy >= sell;
        let price_reclaim = m.ema > 0.0 && mid >= m.ema;
        let bid_depth_strong = m.depth_bid_usdt >= (depth_req * 1.25);
        let score = (flow_flip as u32) + (price_reclaim as u32) + (bid_depth_strong as u32);
        let strong = score >= 3;

        // VPIN: Lane B uses a soft-zone (micro sizing) + hard-cap.
        // This increases trade frequency without opening the gates wide during toxic flow.
        let soft = (vpin_limit * cfg.strategy.lane_b_vpin_soft_mult).clamp(0.0, 1.0);
        let hard = (vpin_limit * cfg.strategy.lane_b_vpin_hard_mult).clamp(0.0, 1.0);
        if m.vpin > hard {
            return Decision::NoTrade {
                reason: format!("LANE_B_VPIN {:.3} > {:.3}", m.vpin, hard),
            };
        }
        if m.vpin > soft {
            // Require at least absorption-min-score (2-of-3 by default) to allow a micro entry.
            if score < cfg.strategy.lane_b_absorb_min_score {
                return Decision::NoTrade {
                    reason: format!("LANE_B_VPIN_SOFT {:.3} > {:.3}", m.vpin, soft),
                };
            }
            notional_factor *= cfg
                .strategy
                .lane_b_vpin_soft_size_factor
                .clamp(0.10, 1.0);
            flags.push("VPIN_SOFT_MICRO");
        }

        // Hard-kill: avoid catching a true waterfall.
        // Crash-mode: downtrend too steep AND volatility elevated.
        let crash_mode = m.ema_15m_slope_pct <= -0.12 && m.atr_pct >= 0.12;
        if crash_mode {
            return Decision::NoTrade {
                reason: format!(
                    "LANE_B_CRASH slope15m={:.4}% atr={:.3}%",
                    m.ema_15m_slope_pct, m.atr_pct
                ),
            };
        }
        // Soft override: if slope is slightly below threshold, allow ONLY when very strong (3/3),
        // but reduce size sharply.
        if m.ema_15m_slope_pct < cfg.strategy.lane_b_min_slope_pct {
            if strong {
                notional_factor *= 0.35;
                flags.push("SLOPE_OVERRIDE_MICRO");
            } else {
                return Decision::NoTrade {
                    reason: format!(
                        "LANE_B_SLOPE slope15m={:.4}% < min={:.4}%",
                        m.ema_15m_slope_pct, cfg.strategy.lane_b_min_slope_pct
                    ),
                };
            }
        }
        let dist15m = if m.ema_15m > 0.0 {
            ((m.ema_15m - m.last_15m_close) / m.ema_15m * 100.0).max(0.0)
        } else {
            0.0
        };
        let max_dist = lane_b_max_ema15m_dist_pct(cfg, &m.symbol);
        if dist15m > max_dist {
            return Decision::NoTrade {
                reason: format!(
                    "LANE_B_DIST15M {:.2}% > {:.2}%",
                    dist15m, max_dist
                ),
            };
        }
        if m.atr_pct > cfg.strategy.lane_b_atr_cap_pct {
            return Decision::NoTrade {
                reason: format!(
                    "LANE_B_ATR_CAP {:.3}% > {:.3}%",
                    m.atr_pct, cfg.strategy.lane_b_atr_cap_pct
                ),
            };
        }
        let dev15m = m.dev_below_ema15m_pct.max(0.0);
        let dis_min = (thr * cfg.strategy.lane_b_dislocation_mult)
            .max(cfg.strategy.lane_b_min_dislocation_pct);
        if dev15m < dis_min {
            return Decision::NoTrade {
                reason: format!(
                    "LANE_B_DISLOCATION dev15m={:.2}% < min={:.2}% (thr={:.2}*{:.2})",
                    dev15m, dis_min, thr, cfg.strategy.lane_b_dislocation_mult
                ),
            };
        }
        if cfg.strategy.lane_b_quantile_enabled && m.dev15m_p85 > 0.0 {
            let slack = cfg.strategy.lane_b_quantile_slack.clamp(0.0, 0.30);
            let req = m.dev15m_p85 * (1.0 - slack);
            if dev15m < req {
                // Strong override: if dislocation is already satisfied and absorption is very strong,
                // allow a MICRO entry even if dev15m is slightly below the quantile requirement.
                // This reduces long "no trade" periods while keeping risk capped by sizing.
                // Near-miss override: if we are only slightly below req and absorption is decent (>= min score),
                // plus strong microstructure (flow_flip + bid_depth_strong), allow micro.
                let gap = (req - dev15m).max(0.0);
                let nearmiss = gap <= cfg.strategy.lane_b_p85_nearmiss_gap_pct.max(0.0)
                    && score >= cfg.strategy.lane_b_absorb_min_score
                    && flow_flip
                    && bid_depth_strong;
                if strong {
                    notional_factor *= 0.35;
                    flags.push("P85_BYPASS_MICRO");
                } else if nearmiss {
                    notional_factor *= 0.35;
                    flags.push("P85_NEARMISS_MICRO");
                } else {
                    return Decision::NoTrade {
                        reason: format!(
                            "LANE_B_P85 dev15m={:.2}% < req={:.2}% (p85={:.2}% slack={:.0}bp)",
                            dev15m,
                            req,
                            m.dev15m_p85,
                            slack * 10_000.0
                        ),
                    };
                }
            }
        }

        // Sell pressure cap (60s window proxy)
        let ratio_max = cfg.strategy.lane_b_sell_buy_ratio_max.max(1.0);
        if buy <= 1.0 {
            return Decision::NoTrade {
                reason: format!("LANE_B_SELL_PRESSURE buy_too_low buy={:.0}", buy),
            };
        }
        let ratio = sell / buy;
        if ratio > ratio_max {
            // Soft-zone: allow small overshoot when absorption confirmation is present (>= min_score),
            // but reduce size sharply. This increases trade frequency without opening the gates wide.
            let soft_ratio = ratio_max * 1.08;
            if ratio <= soft_ratio && score >= cfg.strategy.lane_b_absorb_min_score {
                notional_factor *= 0.35;
                flags.push("SELL_PRESSURE_SOFT_MICRO");
            } else {
                return Decision::NoTrade {
                    reason: format!(
                        "LANE_B_SELL_PRESSURE sell={:.0} > buy={:.0}*{:.2}",
                        sell, buy, ratio_max
                    ),
                };
            }
        }

        // Absorption confirmation (2-of-3):
        if score < cfg.strategy.lane_b_absorb_min_score {
            return Decision::NoTrade {
                reason: format!(
                    "LANE_B_ABSORB score={}/{} flow_flip={} reclaim={} bid_depth_strong={}",
                    score,
                    cfg.strategy.lane_b_absorb_min_score,
                    flow_flip as u8,
                    price_reclaim as u8,
                    bid_depth_strong as u8
                ),
            };
        }

        // RSI tiers:
        // - If STRONG: allow micro-size up to lane_b_rsi_micro_max.
        // - Otherwise: keep strict (rsi <= rsi_buy).
        let rsi_buy = cfg.strategy.rsi_buy;
        if m.rsi > rsi_buy {
            if strong && m.rsi <= cfg.strategy.lane_b_rsi_micro_max {
                notional_factor *= cfg.strategy.lane_b_rsi_micro_size_factor.clamp(0.10, 1.0);
                flags.push("RSI_MICRO");
            } else {
                return Decision::NoTrade {
                    reason: format!("LANE_B_RSI {:.1} > {:.1}", m.rsi, rsi_buy),
                };
            }
        }

        return Decision::TryBuy(Signal {
            symbol: m.symbol.clone(),
            entry_price: m.bid,
            reason: {
                let flags_txt = if flags.is_empty() {
                    "-".to_string()
                } else {
                    flags.join(",")
                };
                format!(
                    "LANE_B_PASS dev15m={:.2}% (p85={:.2}%) dis_min={:.2}% atr={:.3}% vpin={:.2}/{:.2} buy={:.0} sell={:.0} score={}/{} nf={:.2} flags={}",
                    dev15m,
                    m.dev15m_p85,
                    dis_min,
                    m.atr_pct,
                    m.vpin,
                    hard,
                    buy,
                    sell,
                    score,
                    cfg.strategy.lane_b_absorb_min_score,
                    notional_factor,
                    flags_txt
                )
            },
            notional_factor,
        });
    } else {
        // Lane A:
        // In pullback-band mode (above EMA), we do NOT require dev_below>=thr because dev_below is 0 above EMA.
        // Instead we rely on the band itself, and tighten RSI.
        if !in_pullback_band && dev_pct < thr {
            let mode = if cfg.strategy.regime_adaptive_enabled { "REGIME" } else { "STATIC" };
            return Decision::NoTrade {
                reason: format!("DEV {:.2}% < THR {:.2}% ({})", dev_pct, thr, mode),
            };
        }
        if in_pullback_band {
            if m.rsi > 55.0 {
                return Decision::NoTrade {
                    reason: format!("RSI_TREND {:.1} > 55.0", m.rsi),
                };
            }
        } else if m.rsi > cfg.strategy.rsi_buy {
            return Decision::NoTrade {
                reason: format!("RSI {:.1} > {:.1}", m.rsi, cfg.strategy.rsi_buy),
            };
        }

        // VPIN gate (Lane A only): keep strict to avoid entries during toxic flow.
        if m.vpin > vpin_limit {
            return Decision::NoTrade {
                reason: format!("VPIN {:.3} > {:.3}", m.vpin, vpin_limit),
            };
        }
    }

    // Cost sanity
    let est_fee = 0.0010 * 2.0;
    let cost = m.spread_pct + est_fee + 0.0003;
    if cfg.strategy.tp_pct < cost * 1.3 {
        return Decision::NoTrade {
            reason: format!(
                "TP {:.2}% too small vs costs {:.2}%",
                cfg.strategy.tp_pct * 100.0,
                cost * 100.0
            ),
        };
    }

    Decision::TryBuy(Signal {
        symbol: m.symbol.clone(),
        entry_price: m.bid,
        reason: format!(
            "PASS dev={:.2}% thr={:.2}% atr={:.2}% rsi={:.1} spread={:.3}% vpin={:.2}/{:.2} flow={:.0} depthB={:.0} depthA={:.0} req={:.0} pullback_band={}",
            dev_pct,
            thr,
            m.atr_pct,
            m.rsi,
            m.spread_pct * 100.0,
            m.vpin,
            vpin_limit,
            flow,
            bid_depth,
            ask_depth,
            depth_req,
            if in_pullback_band { "ON" } else { "OFF" }
        ),
        notional_factor: 1.0,
    })
}

/// Explain (first failing gate) for UI/debugging. Returns a short human string.
pub fn explain(cfg: &Config, rt: &BotRuntime, m: &MarketTop) -> String {
    match decide(cfg, rt, m) {
        Decision::NoTrade { reason } => format!("{} {}", m.symbol, reason),
        Decision::TryBuy(sig) => format!("{} TRY_BUY {}", m.symbol, sig.reason),
    }
}
