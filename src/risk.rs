use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskConfig {
    pub daily_loss_limit_pct: f64,
    pub max_drawdown_pct: f64,
    pub cooldown_after_loss_secs: u64,
    pub cooldown_after_win_secs: u64,
    pub max_consecutive_losses: u32,
    pub max_trades_per_day: u32,
    pub max_exposure_pct: f64,
    pub circuit_breaker_enabled: bool,
    pub circuit_breaker_loss_pct: f64,
    pub circuit_breaker_duration_mins: u64,
}

impl Default for RiskConfig {
    fn default() -> Self {
        Self {
            daily_loss_limit_pct: 3.0,
            max_drawdown_pct: 5.0,
            cooldown_after_loss_secs: 300,
            cooldown_after_win_secs: 60,
            max_consecutive_losses: 3,
            max_trades_per_day: 20,
            max_exposure_pct: 30.0,
            circuit_breaker_enabled: true,
            circuit_breaker_loss_pct: 2.0,
            circuit_breaker_duration_mins: 60,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CircuitBreakerStatus {
    Normal,
    Warning,
    Tripped,
    Cooldown,
}

impl Default for CircuitBreakerStatus {
    fn default() -> Self {
        CircuitBreakerStatus::Normal
    }
}

impl std::fmt::Display for CircuitBreakerStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CircuitBreakerStatus::Normal => write!(f, "NORMAL"),
            CircuitBreakerStatus::Warning => write!(f, "WARNING"),
            CircuitBreakerStatus::Tripped => write!(f, "TRIPPED"),
            CircuitBreakerStatus::Cooldown => write!(f, "COOLDOWN"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RiskState {
    pub daily_pnl_usdt: f64,
    pub daily_pnl_pct: f64,
    pub daily_loss_limit_hit: bool,
    pub max_drawdown_hit: bool,
    pub current_drawdown_pct: f64,
    pub peak_equity_usdt: f64,
    pub current_equity_usdt: f64,
    
    pub consecutive_losses: u32,
    pub consecutive_wins: u32,
    pub wins_today: u32,
    pub losses_today: u32,
    
    pub in_cooldown: bool,
    pub cooldown_reason: String,
    pub cooldown_until_ms: i64,
    pub cooldown_remaining_secs: i64,
    
    pub circuit_breaker_status: CircuitBreakerStatus,
    pub circuit_breaker_reason: String,
    pub circuit_breaker_until_ms: i64,
    pub circuit_breaker_remaining_mins: i64,
    
    pub current_exposure_pct: f64,
    pub exposure_limit_hit: bool,
    
    pub is_trading_allowed: bool,
    pub block_reason: String,
    
    pub last_trade_ms: i64,
    pub last_trade_result: String,
    pub last_reset_day_utc: String,
}

#[derive(Debug, Clone)]
pub struct RiskManager {
    pub config: RiskConfig,
    pub state: RiskState,
}

impl RiskManager {
    pub fn new(config: RiskConfig) -> Self {
        Self {
            config,
            state: RiskState::default(),
        }
    }

    pub fn update_equity(&mut self, current_equity: f64, starting_equity: f64) {
        self.state.current_equity_usdt = current_equity;
        
        if current_equity > self.state.peak_equity_usdt {
            self.state.peak_equity_usdt = current_equity;
        }
        
        if self.state.peak_equity_usdt > 0.0 {
            self.state.current_drawdown_pct = 
                ((self.state.peak_equity_usdt - current_equity) / self.state.peak_equity_usdt) * 100.0;
        }
        
        if starting_equity > 0.0 {
            self.state.daily_pnl_usdt = current_equity - starting_equity;
            self.state.daily_pnl_pct = (self.state.daily_pnl_usdt / starting_equity) * 100.0;
        }
        
        self.state.daily_loss_limit_hit = self.state.daily_pnl_pct <= -self.config.daily_loss_limit_pct;
        self.state.max_drawdown_hit = self.state.current_drawdown_pct >= self.config.max_drawdown_pct;
    }

    pub fn update_exposure(&mut self, total_position_value: f64, account_equity: f64) {
        if account_equity > 0.0 {
            self.state.current_exposure_pct = (total_position_value / account_equity) * 100.0;
        } else {
            self.state.current_exposure_pct = 0.0;
        }
        self.state.exposure_limit_hit = self.state.current_exposure_pct >= self.config.max_exposure_pct;
    }

    pub fn record_trade_result(&mut self, is_win: bool, pnl_usdt: f64, now_ms: i64) {
        self.state.last_trade_ms = now_ms;
        self.state.daily_pnl_usdt += pnl_usdt;
        
        if is_win {
            self.state.wins_today += 1;
            self.state.consecutive_wins += 1;
            self.state.consecutive_losses = 0;
            self.state.last_trade_result = "WIN".to_string();
            
            let cooldown_ms = (self.config.cooldown_after_win_secs * 1000) as i64;
            self.state.cooldown_until_ms = now_ms + cooldown_ms;
            self.state.in_cooldown = true;
            self.state.cooldown_reason = "Post-win cooldown".to_string();
        } else {
            self.state.losses_today += 1;
            self.state.consecutive_losses += 1;
            self.state.consecutive_wins = 0;
            self.state.last_trade_result = "LOSS".to_string();
            
            let cooldown_ms = (self.config.cooldown_after_loss_secs * 1000) as i64;
            self.state.cooldown_until_ms = now_ms + cooldown_ms;
            self.state.in_cooldown = true;
            self.state.cooldown_reason = "Post-loss cooldown".to_string();
            
            if self.config.circuit_breaker_enabled 
                && self.state.consecutive_losses >= self.config.max_consecutive_losses 
            {
                self.trip_circuit_breaker(now_ms, "Max consecutive losses reached");
            }
        }
    }

    pub fn trip_circuit_breaker(&mut self, now_ms: i64, reason: &str) {
        let duration_ms = (self.config.circuit_breaker_duration_mins * 60 * 1000) as i64;
        self.state.circuit_breaker_status = CircuitBreakerStatus::Tripped;
        self.state.circuit_breaker_reason = reason.to_string();
        self.state.circuit_breaker_until_ms = now_ms + duration_ms;
    }

    pub fn update_timers(&mut self, now_ms: i64) {
        if self.state.in_cooldown && now_ms >= self.state.cooldown_until_ms {
            self.state.in_cooldown = false;
            self.state.cooldown_reason.clear();
            self.state.cooldown_remaining_secs = 0;
        } else if self.state.in_cooldown {
            self.state.cooldown_remaining_secs = (self.state.cooldown_until_ms - now_ms) / 1000;
        }
        
        if self.state.circuit_breaker_status == CircuitBreakerStatus::Tripped {
            if now_ms >= self.state.circuit_breaker_until_ms {
                self.state.circuit_breaker_status = CircuitBreakerStatus::Cooldown;
                self.state.circuit_breaker_reason = "Circuit breaker expired, in cooldown".to_string();
                self.state.circuit_breaker_remaining_mins = 0;
            } else {
                self.state.circuit_breaker_remaining_mins = 
                    (self.state.circuit_breaker_until_ms - now_ms) / 60000;
            }
        }
        
        if self.state.circuit_breaker_status == CircuitBreakerStatus::Cooldown {
            self.state.circuit_breaker_status = CircuitBreakerStatus::Normal;
            self.state.circuit_breaker_reason.clear();
            self.state.consecutive_losses = 0;
        }
        
        if self.state.daily_pnl_pct <= -self.config.circuit_breaker_loss_pct 
            && self.state.circuit_breaker_status == CircuitBreakerStatus::Normal 
        {
            self.state.circuit_breaker_status = CircuitBreakerStatus::Warning;
            self.state.circuit_breaker_reason = format!(
                "Daily loss {:.2}% approaching limit {:.2}%",
                self.state.daily_pnl_pct.abs(),
                self.config.daily_loss_limit_pct
            );
        }
    }

    pub fn reset_daily(&mut self, day_utc: &str) {
        self.state.daily_pnl_usdt = 0.0;
        self.state.daily_pnl_pct = 0.0;
        self.state.daily_loss_limit_hit = false;
        self.state.wins_today = 0;
        self.state.losses_today = 0;
        self.state.consecutive_losses = 0;
        self.state.consecutive_wins = 0;
        self.state.circuit_breaker_status = CircuitBreakerStatus::Normal;
        self.state.circuit_breaker_reason.clear();
        self.state.circuit_breaker_until_ms = 0;
        self.state.last_reset_day_utc = day_utc.to_string();
    }

    pub fn is_trading_allowed(&mut self, trades_today: u32) -> bool {
        let mut allowed = true;
        let mut reasons: Vec<&str> = Vec::new();

        if self.state.daily_loss_limit_hit {
            allowed = false;
            reasons.push("Daily loss limit hit");
        }

        if self.state.max_drawdown_hit {
            allowed = false;
            reasons.push("Max drawdown hit");
        }

        if self.state.in_cooldown {
            allowed = false;
            reasons.push("In cooldown");
        }

        if self.state.circuit_breaker_status == CircuitBreakerStatus::Tripped {
            allowed = false;
            reasons.push("Circuit breaker tripped");
        }

        if self.state.exposure_limit_hit {
            allowed = false;
            reasons.push("Exposure limit hit");
        }

        if trades_today >= self.config.max_trades_per_day {
            allowed = false;
            reasons.push("Max trades per day reached");
        }

        self.state.is_trading_allowed = allowed;
        self.state.block_reason = if reasons.is_empty() {
            String::new()
        } else {
            reasons.join("; ")
        };

        allowed
    }

    pub fn get_state(&self) -> &RiskState {
        &self.state
    }
}

pub fn check_risk_gates(
    risk_state: &RiskState,
    trades_today: u32,
    max_trades_per_day: u32,
) -> Result<(), String> {
    if risk_state.daily_loss_limit_hit {
        return Err("RISK_DAILY_LOSS_LIMIT".to_string());
    }
    
    if risk_state.max_drawdown_hit {
        return Err("RISK_MAX_DRAWDOWN".to_string());
    }
    
    if risk_state.in_cooldown {
        return Err(format!("RISK_COOLDOWN {}s remaining", risk_state.cooldown_remaining_secs));
    }
    
    if risk_state.circuit_breaker_status == CircuitBreakerStatus::Tripped {
        return Err(format!("RISK_CIRCUIT_BREAKER {}m remaining", risk_state.circuit_breaker_remaining_mins));
    }
    
    if risk_state.exposure_limit_hit {
        return Err(format!("RISK_EXPOSURE {:.1}% >= limit", risk_state.current_exposure_pct));
    }
    
    if trades_today >= max_trades_per_day {
        return Err(format!("RISK_MAX_TRADES {}/{}", trades_today, max_trades_per_day));
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_daily_loss_limit() {
        let config = RiskConfig {
            daily_loss_limit_pct: 3.0,
            ..Default::default()
        };
        let mut rm = RiskManager::new(config);
        
        rm.update_equity(970.0, 1000.0);
        assert!(rm.state.daily_loss_limit_hit);
        assert!(!rm.is_trading_allowed(0));
    }

    #[test]
    fn test_cooldown_after_loss() {
        let config = RiskConfig {
            cooldown_after_loss_secs: 300,
            ..Default::default()
        };
        let mut rm = RiskManager::new(config);
        
        let now_ms = 1000000;
        rm.record_trade_result(false, -10.0, now_ms);
        
        assert!(rm.state.in_cooldown);
        assert_eq!(rm.state.cooldown_until_ms, now_ms + 300_000);
    }

    #[test]
    fn test_circuit_breaker_consecutive_losses() {
        let config = RiskConfig {
            max_consecutive_losses: 3,
            circuit_breaker_enabled: true,
            circuit_breaker_duration_mins: 60,
            ..Default::default()
        };
        let mut rm = RiskManager::new(config);
        
        let now_ms = 1000000;
        rm.record_trade_result(false, -10.0, now_ms);
        rm.state.in_cooldown = false;
        rm.record_trade_result(false, -10.0, now_ms + 1000);
        rm.state.in_cooldown = false;
        rm.record_trade_result(false, -10.0, now_ms + 2000);
        
        assert_eq!(rm.state.circuit_breaker_status, CircuitBreakerStatus::Tripped);
    }

    #[test]
    fn test_exposure_limit() {
        let config = RiskConfig {
            max_exposure_pct: 30.0,
            ..Default::default()
        };
        let mut rm = RiskManager::new(config);
        
        rm.update_exposure(350.0, 1000.0);
        assert!(rm.state.exposure_limit_hit);
    }

    #[test]
    fn test_daily_reset() {
        let config = RiskConfig::default();
        let mut rm = RiskManager::new(config);
        
        rm.state.daily_pnl_usdt = -50.0;
        rm.state.wins_today = 5;
        rm.state.losses_today = 3;
        rm.state.consecutive_losses = 2;
        
        rm.reset_daily("2026-01-23");
        
        assert_eq!(rm.state.daily_pnl_usdt, 0.0);
        assert_eq!(rm.state.wins_today, 0);
        assert_eq!(rm.state.losses_today, 0);
        assert_eq!(rm.state.consecutive_losses, 0);
        assert_eq!(rm.state.last_reset_day_utc, "2026-01-23");
    }
}
