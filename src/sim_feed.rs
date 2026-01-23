//! Synthetic market feed for DRY_RUN simulation mode.
//! Generates realistic price ticks when Binance API is unavailable.

use rand::Rng;
use std::collections::HashMap;

/// Base prices for the 5 configured symbols (approximate real prices).
const BASE_PRICES: &[(&str, f64)] = &[
    ("BTCUSDT", 42000.0),
    ("ETHUSDT", 2500.0),
    ("SOLUSDT", 95.0),
    ("BNBUSDT", 310.0),
    ("XRPUSDT", 0.55),
];

/// Simulated market state for a single symbol.
#[derive(Debug, Clone)]
pub struct SimMarket {
    pub symbol: String,
    pub price: f64,
    pub bid: f64,
    pub ask: f64,
    pub ema: f64,
    pub ema_15m: f64,
    pub rsi: f64,
    pub vpin: f64,
    pub depth_bid_usdt: f64,
    pub depth_ask_usdt: f64,
    pub buy_usdt_60s: f64,
    pub sell_usdt_60s: f64,
    pub trend_up: bool,
    pub volatility: f64,
    pub tick_count: u64,
}

impl SimMarket {
    pub fn new(symbol: &str, base_price: f64) -> Self {
        let spread = base_price * 0.0003; // 0.03% spread
        Self {
            symbol: symbol.to_string(),
            price: base_price,
            bid: base_price - spread / 2.0,
            ask: base_price + spread / 2.0,
            ema: base_price * 1.002, // Start slightly above price (pullback scenario)
            ema_15m: base_price * 1.003,
            rsi: 45.0, // Neutral RSI
            vpin: 0.3, // Low toxicity
            depth_bid_usdt: 50000.0,
            depth_ask_usdt: 45000.0,
            buy_usdt_60s: 10000.0,
            sell_usdt_60s: 8000.0,
            trend_up: true,
            volatility: 0.001, // 0.1% per tick
            tick_count: 0,
        }
    }

    /// Generate next tick with realistic price movement.
    pub fn tick(&mut self) {
        let mut rng = rand::thread_rng();
        self.tick_count += 1;

        // Random walk with mean reversion toward EMA
        let trend_bias = if self.trend_up { 0.0001 } else { -0.0001 };
        let mean_reversion = (self.ema - self.price) / self.price * 0.1;
        let random_move = rng.gen_range(-self.volatility..self.volatility);
        
        let price_change = trend_bias + mean_reversion + random_move;
        self.price *= 1.0 + price_change;

        // Update bid/ask with realistic spread
        let spread_pct = rng.gen_range(0.0002..0.0008); // 0.02% - 0.08% spread
        let spread = self.price * spread_pct;
        self.bid = self.price - spread / 2.0;
        self.ask = self.price + spread / 2.0;

        // Slowly update EMAs (exponential smoothing)
        let ema_alpha = 0.02;
        self.ema = self.ema * (1.0 - ema_alpha) + self.price * ema_alpha;
        
        let ema_15m_alpha = 0.005;
        self.ema_15m = self.ema_15m * (1.0 - ema_15m_alpha) + self.price * ema_15m_alpha;

        // Update RSI (oscillate between 30-70)
        let rsi_change = rng.gen_range(-2.0..2.0);
        self.rsi = (self.rsi + rsi_change).clamp(25.0, 75.0);

        // Update VPIN (oscillate between 0.1-0.6)
        let vpin_change = rng.gen_range(-0.05..0.05);
        self.vpin = (self.vpin + vpin_change).clamp(0.1, 0.6);

        // Update depth (fluctuate around base)
        self.depth_bid_usdt = 50000.0 * rng.gen_range(0.8..1.2);
        self.depth_ask_usdt = 45000.0 * rng.gen_range(0.8..1.2);

        // Update flow
        self.buy_usdt_60s = 10000.0 * rng.gen_range(0.5..1.5);
        self.sell_usdt_60s = 8000.0 * rng.gen_range(0.5..1.5);

        // Occasionally flip trend (every ~100 ticks on average)
        if rng.gen_range(0..100) == 0 {
            self.trend_up = !self.trend_up;
        }

        // Occasionally create entry opportunity (price dips below EMA)
        if self.tick_count % 50 == 0 && rng.gen_bool(0.3) {
            // Create a dip scenario
            self.price = self.ema * rng.gen_range(0.994..0.998);
            self.bid = self.price - spread / 2.0;
            self.ask = self.price + spread / 2.0;
        }
    }

    /// Calculate deviation below EMA (percent).
    pub fn dev_below_ema_pct(&self) -> f64 {
        if self.price < self.ema {
            ((self.ema - self.price) / self.ema * 100.0).max(0.0)
        } else {
            0.0
        }
    }

    /// Calculate spread percentage.
    pub fn spread_pct(&self) -> f64 {
        (self.ask - self.bid) / self.price
    }

    /// Calculate imbalance.
    pub fn imbalance(&self) -> f64 {
        let total = self.depth_bid_usdt + self.depth_ask_usdt;
        if total > 0.0 {
            (self.depth_bid_usdt - self.depth_ask_usdt) / total
        } else {
            0.0
        }
    }
}

/// Simulation feed manager for all symbols.
pub struct SimFeed {
    pub markets: HashMap<String, SimMarket>,
    pub tick_interval_ms: u64,
}

impl SimFeed {
    pub fn new() -> Self {
        let mut markets = HashMap::new();
        for (symbol, base_price) in BASE_PRICES {
            markets.insert(symbol.to_string(), SimMarket::new(symbol, *base_price));
        }
        Self {
            markets,
            tick_interval_ms: 1000, // 1 second per tick
        }
    }

    /// Tick all markets.
    pub fn tick_all(&mut self) {
        for market in self.markets.values_mut() {
            market.tick();
        }
    }

    /// Get current state for a symbol.
    pub fn get(&self, symbol: &str) -> Option<&SimMarket> {
        self.markets.get(symbol)
    }
}

impl Default for SimFeed {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sim_market_tick() {
        let mut market = SimMarket::new("BTCUSDT", 42000.0);
        let initial_price = market.price;
        
        for _ in 0..100 {
            market.tick();
        }
        
        // Price should have moved but stayed reasonable
        assert!(market.price > initial_price * 0.9);
        assert!(market.price < initial_price * 1.1);
        assert!(market.rsi >= 25.0 && market.rsi <= 75.0);
        assert!(market.vpin >= 0.1 && market.vpin <= 0.6);
    }

    #[test]
    fn test_sim_feed() {
        let mut feed = SimFeed::new();
        assert_eq!(feed.markets.len(), 5);
        
        feed.tick_all();
        
        for (symbol, _) in BASE_PRICES {
            assert!(feed.get(symbol).is_some());
        }
    }
}
