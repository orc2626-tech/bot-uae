use std::collections::VecDeque;

#[derive(Debug, Clone, Default)]
pub struct Ema {
    pub period: u32,
    pub value: Option<f64>,
}

impl Ema {
    pub fn new(period: u32) -> Self {
        Self { period, value: None }
    }

    pub fn update(&mut self, price: f64) -> f64 {
        let alpha = 2.0 / (self.period as f64 + 1.0);
        self.value = Some(match self.value {
            None => price,
            Some(prev) => alpha * price + (1.0 - alpha) * prev,
        });
        self.value.unwrap()
    }
}

#[derive(Debug, Clone, Default)]
pub struct Rsi {
    pub period: u32,
    pub prev: Option<f64>,
    pub avg_gain: Option<f64>,
    pub avg_loss: Option<f64>,
    pub value: f64,
}

impl Rsi {
    pub fn new(period: u32) -> Self {
        Self {
            period,
            ..Default::default()
        }
    }

    pub fn update(&mut self, close: f64) -> f64 {
        let Some(prev) = self.prev else {
            self.prev = Some(close);
            self.value = 50.0;
            return self.value;
        };

        let change = close - prev;
        let gain = if change > 0.0 { change } else { 0.0 };
        let loss = if change < 0.0 { -change } else { 0.0 };

        let p = self.period as f64;
        self.avg_gain = Some(match self.avg_gain {
            None => gain,
            Some(g) => (g * (p - 1.0) + gain) / p,
        });
        self.avg_loss = Some(match self.avg_loss {
            None => loss,
            Some(l) => (l * (p - 1.0) + loss) / p,
        });

        let ag = self.avg_gain.unwrap();
        let al = self.avg_loss.unwrap();
        self.value = if al == 0.0 {
            100.0
        } else {
            let rs = ag / al;
            100.0 - (100.0 / (1.0 + rs))
        };

        self.prev = Some(close);
        self.value
    }
}

/// ATR (Average True Range) using a simple rolling average of True Range values.
/// Update on candle close only.
#[derive(Debug, Clone)]
pub struct Atr {
    pub period: usize,
    prev_close: Option<f64>,
    trs: VecDeque<f64>,
    pub value: f64,
}

/// ATR-like volatility proxy computed from mid-price absolute changes (no candles required).
/// Returns ATR% (percent units, e.g. 0.32 means 0.32%).
#[derive(Debug, Clone, Default)]
pub struct AtrLike {
    pub period: u32,
    pub prev: Option<f64>,
    pub value: Option<f64>,
}

impl AtrLike {
    pub fn new(period: u32) -> Self {
        Self {
            period: period.max(1),
            prev: None,
            value: None,
        }
    }

    pub fn update(&mut self, mid: f64) -> f64 {
        if !(mid.is_finite()) || mid <= 0.0 {
            return 0.0;
        }
        let Some(prev) = self.prev else {
            self.prev = Some(mid);
            return 0.0;
        };
        let tr = (mid - prev).abs();
        let p = self.period as f64;
        let v = match self.value {
            None => tr,
            Some(old) => (old * (p - 1.0) + tr) / p,
        };
        self.value = Some(v);
        self.prev = Some(mid);
        if mid > 0.0 {
            (v / mid) * 100.0
        } else {
            0.0
        }
    }
}

impl Atr {
    pub fn new(period: usize) -> Self {
        Self {
            period: period.max(1),
            prev_close: None,
            trs: VecDeque::with_capacity(period.max(1).min(512)),
            value: 0.0,
        }
    }

    /// Update ATR on candle close only. Returns ATR in price units.
    pub fn update_on_close(&mut self, high: f64, low: f64, close: f64) -> f64 {
        if !(high.is_finite() && low.is_finite() && close.is_finite()) {
            return self.value;
        }
        if high <= 0.0 || low <= 0.0 || close <= 0.0 {
            return self.value;
        }

        let tr = match self.prev_close {
            None => high - low,
            Some(pc) => {
                let a = high - low;
                let b = (high - pc).abs();
                let c = (low - pc).abs();
                a.max(b).max(c)
            }
        };

        self.prev_close = Some(close);
        self.trs.push_back(tr.max(0.0));
        while self.trs.len() > self.period {
            self.trs.pop_front();
        }

        let sum: f64 = self.trs.iter().sum();
        self.value = if self.trs.is_empty() { 0.0 } else { sum / self.trs.len() as f64 };
        self.value
    }
}

/// Wilder ATR (RMA of True Range). Update on candle close only.
#[derive(Debug, Clone)]
pub struct WilderAtr {
    pub period: usize,
    prev_close: Option<f64>,
    seeded: bool,
    tr_seed: VecDeque<f64>,
    pub value: f64,
}

impl WilderAtr {
    pub fn new(period: usize) -> Self {
        let p = period.max(1);
        Self {
            period: p,
            prev_close: None,
            seeded: false,
            tr_seed: VecDeque::with_capacity(p.min(512)),
            value: 0.0,
        }
    }

    pub fn update_on_close(&mut self, high: f64, low: f64, close: f64) -> f64 {
        if !(high.is_finite() && low.is_finite() && close.is_finite()) {
            return self.value;
        }
        if high <= 0.0 || low <= 0.0 || close <= 0.0 {
            return self.value;
        }

        let tr = match self.prev_close {
            None => high - low,
            Some(pc) => {
                let a = high - low;
                let b = (high - pc).abs();
                let c = (low - pc).abs();
                a.max(b).max(c)
            }
        }
        .max(0.0);

        self.prev_close = Some(close);

        if !self.seeded {
            self.tr_seed.push_back(tr);
            while self.tr_seed.len() > self.period {
                self.tr_seed.pop_front();
            }
            if self.tr_seed.len() == self.period {
                let sum: f64 = self.tr_seed.iter().sum();
                self.value = sum / self.period as f64;
                self.seeded = true;
                self.tr_seed.clear();
            }
            return self.value;
        }

        // Wilder smoothing: ATR = (prev*(n-1) + TR) / n
        let n = self.period as f64;
        self.value = (self.value * (n - 1.0) + tr) / n;
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atr_rolls_and_is_positive() {
        let mut atr = Atr::new(3);
        let v1 = atr.update_on_close(110.0, 100.0, 105.0);
        assert!((v1 - 10.0).abs() < 1e-9);

        let v2 = atr.update_on_close(112.0, 101.0, 111.0);
        assert!(v2 > 0.0);

        let v3 = atr.update_on_close(120.0, 108.0, 115.0);
        assert!(v3 > 0.0);

        let v4 = atr.update_on_close(118.0, 110.0, 112.0);
        assert!(v4 > 0.0);
    }

    #[test]
    fn wilder_atr_seeds_and_updates() {
        let mut atr = WilderAtr::new(3);
        // seed phase
        atr.update_on_close(110.0, 100.0, 105.0);
        atr.update_on_close(112.0, 101.0, 111.0);
        let v3 = atr.update_on_close(120.0, 108.0, 115.0);
        assert!(v3 > 0.0);

        let v4 = atr.update_on_close(118.0, 110.0, 112.0);
        assert!(v4 > 0.0);
    }
}

