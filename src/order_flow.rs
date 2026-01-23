use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderFlowConfig {
    pub cvd_window_secs: u64,
    pub delta_window_secs: u64,
    pub imbalance_threshold: f64,
    pub vpin_window_trades: usize,
    pub vpin_bucket_size_usdt: f64,
}

impl Default for OrderFlowConfig {
    fn default() -> Self {
        Self {
            cvd_window_secs: 300,
            delta_window_secs: 60,
            imbalance_threshold: 0.15,
            vpin_window_trades: 50,
            vpin_bucket_size_usdt: 1000.0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct TradeRecord {
    pub ts_ms: i64,
    pub price: f64,
    pub qty: f64,
    pub is_buyer_maker: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrderFlowState {
    pub cvd_5m: f64,
    pub cvd_1m: f64,
    pub delta_60s: f64,
    pub delta_direction: String,
    
    pub buy_volume_60s: f64,
    pub sell_volume_60s: f64,
    pub net_volume_60s: f64,
    
    pub buy_trades_60s: u32,
    pub sell_trades_60s: u32,
    
    pub aggressor_ratio: f64,
    pub volume_imbalance: f64,
    
    pub vpin: f64,
    pub vpin_direction: String,
    
    pub large_buy_count_5m: u32,
    pub large_sell_count_5m: u32,
    pub large_trade_threshold_usdt: f64,
    
    pub flow_toxicity: String,
    pub flow_score: i32,
}

#[derive(Debug, Clone)]
pub struct OrderFlowCalculator {
    pub config: OrderFlowConfig,
    trades: VecDeque<TradeRecord>,
    max_trades: usize,
}

impl OrderFlowCalculator {
    pub fn new(config: OrderFlowConfig) -> Self {
        Self {
            config,
            trades: VecDeque::with_capacity(10000),
            max_trades: 10000,
        }
    }

    pub fn record_trade(&mut self, ts_ms: i64, price: f64, qty: f64, is_buyer_maker: bool) {
        let record = TradeRecord {
            ts_ms,
            price,
            qty,
            is_buyer_maker,
        };
        
        self.trades.push_back(record);
        
        while self.trades.len() > self.max_trades {
            self.trades.pop_front();
        }
    }

    pub fn calculate_state(&self, now_ms: i64, mid_price: f64) -> OrderFlowState {
        let window_5m_ms = (self.config.cvd_window_secs * 1000) as i64;
        let window_1m_ms = (self.config.delta_window_secs * 1000) as i64;
        
        let cutoff_5m = now_ms - window_5m_ms;
        let cutoff_1m = now_ms - window_1m_ms;
        
        let mut cvd_5m = 0.0;
        let mut cvd_1m = 0.0;
        let mut buy_volume_60s = 0.0;
        let mut sell_volume_60s = 0.0;
        let mut buy_trades_60s = 0u32;
        let mut sell_trades_60s = 0u32;
        let mut large_buy_count_5m = 0u32;
        let mut large_sell_count_5m = 0u32;
        
        let large_threshold = mid_price * 0.01 * 100.0;
        
        for trade in &self.trades {
            if trade.ts_ms < cutoff_5m {
                continue;
            }
            
            let trade_value = trade.price * trade.qty;
            let signed_volume = if trade.is_buyer_maker {
                -trade_value
            } else {
                trade_value
            };
            
            cvd_5m += signed_volume;
            
            if trade_value >= large_threshold {
                if trade.is_buyer_maker {
                    large_sell_count_5m += 1;
                } else {
                    large_buy_count_5m += 1;
                }
            }
            
            if trade.ts_ms >= cutoff_1m {
                cvd_1m += signed_volume;
                
                if trade.is_buyer_maker {
                    sell_volume_60s += trade_value;
                    sell_trades_60s += 1;
                } else {
                    buy_volume_60s += trade_value;
                    buy_trades_60s += 1;
                }
            }
        }
        
        let delta_60s = buy_volume_60s - sell_volume_60s;
        let net_volume_60s = delta_60s;
        
        let delta_direction = if delta_60s > 0.0 {
            "BULLISH".to_string()
        } else if delta_60s < 0.0 {
            "BEARISH".to_string()
        } else {
            "NEUTRAL".to_string()
        };
        
        let total_volume = buy_volume_60s + sell_volume_60s;
        let volume_imbalance = if total_volume > 0.0 {
            (buy_volume_60s - sell_volume_60s) / total_volume
        } else {
            0.0
        };
        
        let total_trades = buy_trades_60s + sell_trades_60s;
        let aggressor_ratio = if total_trades > 0 {
            buy_trades_60s as f64 / total_trades as f64
        } else {
            0.5
        };
        
        let vpin = self.calculate_vpin();
        let vpin_direction = if vpin > 0.6 {
            "HIGH_TOXICITY".to_string()
        } else if vpin > 0.4 {
            "MODERATE".to_string()
        } else {
            "LOW".to_string()
        };
        
        let flow_score = self.calculate_flow_score(
            volume_imbalance,
            aggressor_ratio,
            vpin,
            cvd_1m,
        );
        
        let flow_toxicity = if flow_score >= 3 {
            "FAVORABLE".to_string()
        } else if flow_score >= 0 {
            "NEUTRAL".to_string()
        } else if flow_score >= -2 {
            "CAUTION".to_string()
        } else {
            "TOXIC".to_string()
        };
        
        OrderFlowState {
            cvd_5m,
            cvd_1m,
            delta_60s,
            delta_direction,
            buy_volume_60s,
            sell_volume_60s,
            net_volume_60s,
            buy_trades_60s,
            sell_trades_60s,
            aggressor_ratio,
            volume_imbalance,
            vpin,
            vpin_direction,
            large_buy_count_5m,
            large_sell_count_5m,
            large_trade_threshold_usdt: large_threshold,
            flow_toxicity,
            flow_score,
        }
    }

    fn calculate_vpin(&self) -> f64 {
        if self.trades.len() < self.config.vpin_window_trades {
            return 0.0;
        }
        
        let recent_trades: Vec<&TradeRecord> = self.trades
            .iter()
            .rev()
            .take(self.config.vpin_window_trades)
            .collect();
        
        let mut buy_volume = 0.0;
        let mut sell_volume = 0.0;
        
        for trade in recent_trades {
            let value = trade.price * trade.qty;
            if trade.is_buyer_maker {
                sell_volume += value;
            } else {
                buy_volume += value;
            }
        }
        
        let total = buy_volume + sell_volume;
        if total > 0.0 {
            (buy_volume - sell_volume).abs() / total
        } else {
            0.0
        }
    }

    fn calculate_flow_score(
        &self,
        volume_imbalance: f64,
        aggressor_ratio: f64,
        vpin: f64,
        cvd_1m: f64,
    ) -> i32 {
        let mut score = 0i32;
        
        if volume_imbalance > self.config.imbalance_threshold {
            score += 2;
        } else if volume_imbalance > 0.0 {
            score += 1;
        } else if volume_imbalance < -self.config.imbalance_threshold {
            score -= 2;
        } else if volume_imbalance < 0.0 {
            score -= 1;
        }
        
        if aggressor_ratio > 0.6 {
            score += 1;
        } else if aggressor_ratio < 0.4 {
            score -= 1;
        }
        
        if vpin < 0.3 {
            score += 1;
        } else if vpin > 0.6 {
            score -= 2;
        }
        
        if cvd_1m > 0.0 {
            score += 1;
        } else if cvd_1m < 0.0 {
            score -= 1;
        }
        
        score
    }

    pub fn clear_old_trades(&mut self, cutoff_ms: i64) {
        while let Some(front) = self.trades.front() {
            if front.ts_ms < cutoff_ms {
                self.trades.pop_front();
            } else {
                break;
            }
        }
    }
}

pub fn check_order_flow_gates(state: &OrderFlowState, max_vpin: f64) -> Result<(), String> {
    if state.vpin > max_vpin {
        return Err(format!("FLOW_VPIN {:.3} > {:.3}", state.vpin, max_vpin));
    }
    
    if state.flow_score < -3 {
        return Err(format!("FLOW_TOXIC score={}", state.flow_score));
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cvd_calculation() {
        let config = OrderFlowConfig::default();
        let mut calc = OrderFlowCalculator::new(config);
        
        let now_ms = 1000000;
        
        calc.record_trade(now_ms - 1000, 100.0, 1.0, false);
        calc.record_trade(now_ms - 500, 100.0, 0.5, true);
        
        let state = calc.calculate_state(now_ms, 100.0);
        
        assert!(state.cvd_1m > 0.0);
        assert_eq!(state.buy_trades_60s, 1);
        assert_eq!(state.sell_trades_60s, 1);
    }

    #[test]
    fn test_volume_imbalance() {
        let config = OrderFlowConfig::default();
        let mut calc = OrderFlowCalculator::new(config);
        
        let now_ms = 1000000;
        
        calc.record_trade(now_ms - 1000, 100.0, 2.0, false);
        calc.record_trade(now_ms - 500, 100.0, 1.0, true);
        
        let state = calc.calculate_state(now_ms, 100.0);
        
        assert!(state.volume_imbalance > 0.0);
        assert_eq!(state.delta_direction, "BULLISH");
    }

    #[test]
    fn test_vpin_calculation() {
        let mut config = OrderFlowConfig::default();
        config.vpin_window_trades = 10;
        let mut calc = OrderFlowCalculator::new(config);
        
        let now_ms = 1000000;
        
        for i in 0..10 {
            calc.record_trade(now_ms - (i * 100) as i64, 100.0, 1.0, i % 2 == 0);
        }
        
        let state = calc.calculate_state(now_ms, 100.0);
        
        assert!(state.vpin >= 0.0 && state.vpin <= 1.0);
    }

    #[test]
    fn test_flow_score() {
        let config = OrderFlowConfig::default();
        let mut calc = OrderFlowCalculator::new(config);
        
        let now_ms = 1000000;
        
        for i in 0..20 {
            calc.record_trade(now_ms - (i * 100) as i64, 100.0, 1.0, false);
        }
        
        let state = calc.calculate_state(now_ms, 100.0);
        
        assert!(state.flow_score > 0);
        assert_eq!(state.flow_toxicity, "FAVORABLE");
    }
}
