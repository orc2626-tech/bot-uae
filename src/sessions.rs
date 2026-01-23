use chrono::{DateTime, Timelike, Utc, Weekday, Datelike};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TradingSession {
    Asia,
    London,
    NewYork,
    Overlap,
    Closed,
}

impl Default for TradingSession {
    fn default() -> Self {
        TradingSession::Closed
    }
}

impl std::fmt::Display for TradingSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TradingSession::Asia => write!(f, "ASIA"),
            TradingSession::London => write!(f, "LONDON"),
            TradingSession::NewYork => write!(f, "NEW_YORK"),
            TradingSession::Overlap => write!(f, "OVERLAP"),
            TradingSession::Closed => write!(f, "CLOSED"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    pub asia_start_utc: u32,
    pub asia_end_utc: u32,
    pub london_start_utc: u32,
    pub london_end_utc: u32,
    pub ny_start_utc: u32,
    pub ny_end_utc: u32,
    pub enabled: bool,
    pub allow_weekend: bool,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            asia_start_utc: 0,
            asia_end_utc: 9,
            london_start_utc: 7,
            london_end_utc: 16,
            ny_start_utc: 13,
            ny_end_utc: 22,
            enabled: true,
            allow_weekend: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionState {
    pub current_session: TradingSession,
    pub session_name: String,
    pub is_trading_allowed: bool,
    pub is_weekend: bool,
    pub next_session_start_utc: String,
    pub time_until_next_session_mins: i64,
    pub asia_active: bool,
    pub london_active: bool,
    pub ny_active: bool,
}

pub fn get_current_session(cfg: &SessionConfig, now: DateTime<Utc>) -> SessionState {
    let hour = now.hour();
    let weekday = now.weekday();
    let is_weekend = matches!(weekday, Weekday::Sat | Weekday::Sun);

    let asia_active = hour >= cfg.asia_start_utc && hour < cfg.asia_end_utc;
    let london_active = hour >= cfg.london_start_utc && hour < cfg.london_end_utc;
    let ny_active = hour >= cfg.ny_start_utc && hour < cfg.ny_end_utc;

    let current_session = if asia_active && london_active {
        TradingSession::Overlap
    } else if london_active && ny_active {
        TradingSession::Overlap
    } else if asia_active {
        TradingSession::Asia
    } else if london_active {
        TradingSession::London
    } else if ny_active {
        TradingSession::NewYork
    } else {
        TradingSession::Closed
    };

    let session_name = current_session.to_string();

    let is_trading_allowed = if !cfg.enabled {
        true
    } else if is_weekend && !cfg.allow_weekend {
        false
    } else {
        current_session != TradingSession::Closed
    };

    let (next_session_start_utc, time_until_next_session_mins) = if current_session == TradingSession::Closed {
        let next_start = find_next_session_start(cfg, hour);
        let mins_until = if next_start > hour {
            ((next_start - hour) * 60) as i64
        } else {
            (((24 - hour) + next_start) * 60) as i64
        };
        (format!("{}:00 UTC", next_start), mins_until)
    } else {
        ("N/A".to_string(), 0)
    };

    SessionState {
        current_session,
        session_name,
        is_trading_allowed,
        is_weekend,
        next_session_start_utc,
        time_until_next_session_mins,
        asia_active,
        london_active,
        ny_active,
    }
}

fn find_next_session_start(cfg: &SessionConfig, current_hour: u32) -> u32 {
    let starts = [cfg.asia_start_utc, cfg.london_start_utc, cfg.ny_start_utc];
    
    for &start in &starts {
        if start > current_hour {
            return start;
        }
    }
    
    starts[0]
}

pub fn is_session_allowed(cfg: &SessionConfig) -> bool {
    let state = get_current_session(cfg, Utc::now());
    state.is_trading_allowed
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_asia_session() {
        let cfg = SessionConfig::default();
        let now = Utc.with_ymd_and_hms(2026, 1, 20, 3, 0, 0).unwrap();
        let state = get_current_session(&cfg, now);
        assert_eq!(state.current_session, TradingSession::Asia);
        assert!(state.is_trading_allowed);
    }

    #[test]
    fn test_london_session() {
        let cfg = SessionConfig::default();
        let now = Utc.with_ymd_and_hms(2026, 1, 20, 10, 0, 0).unwrap();
        let state = get_current_session(&cfg, now);
        assert_eq!(state.current_session, TradingSession::London);
        assert!(state.is_trading_allowed);
    }

    #[test]
    fn test_ny_session() {
        let cfg = SessionConfig::default();
        let now = Utc.with_ymd_and_hms(2026, 1, 20, 18, 0, 0).unwrap();
        let state = get_current_session(&cfg, now);
        assert_eq!(state.current_session, TradingSession::NewYork);
        assert!(state.is_trading_allowed);
    }

    #[test]
    fn test_overlap_asia_london() {
        let cfg = SessionConfig::default();
        let now = Utc.with_ymd_and_hms(2026, 1, 20, 8, 0, 0).unwrap();
        let state = get_current_session(&cfg, now);
        assert_eq!(state.current_session, TradingSession::Overlap);
        assert!(state.is_trading_allowed);
    }

    #[test]
    fn test_closed_session() {
        let cfg = SessionConfig::default();
        let now = Utc.with_ymd_and_hms(2026, 1, 20, 23, 0, 0).unwrap();
        let state = get_current_session(&cfg, now);
        assert_eq!(state.current_session, TradingSession::Closed);
        assert!(!state.is_trading_allowed);
    }

    #[test]
    fn test_weekend_blocked() {
        let cfg = SessionConfig::default();
        let now = Utc.with_ymd_and_hms(2026, 1, 24, 10, 0, 0).unwrap();
        let state = get_current_session(&cfg, now);
        assert!(state.is_weekend);
        assert!(!state.is_trading_allowed);
    }

    #[test]
    fn test_session_filter_disabled() {
        let mut cfg = SessionConfig::default();
        cfg.enabled = false;
        let now = Utc.with_ymd_and_hms(2026, 1, 20, 23, 0, 0).unwrap();
        let state = get_current_session(&cfg, now);
        assert!(state.is_trading_allowed);
    }
}
