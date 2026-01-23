use serde::{Deserialize, Serialize};

/// Trading precision / filters per symbol (Binance exchangeInfo).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SymbolRules {
    pub symbol: String,
    pub tick_size: f64,
    pub step_size: f64,
    pub min_qty: f64,
    pub min_notional: f64,
}

impl SymbolRules {
    pub fn quantize_price_down(&self, p: f64) -> f64 {
        if self.tick_size <= 0.0 {
            return p;
        }
        let eps = self.tick_size * 1e-9;
        ((p / self.tick_size) + eps).floor() * self.tick_size
    }

    pub fn quantize_price_up(&self, p: f64) -> f64 {
        if self.tick_size <= 0.0 {
            return p;
        }
        let eps = self.tick_size * 1e-9;
        ((p / self.tick_size) - eps).ceil() * self.tick_size
    }

    pub fn quantize_qty_down(&self, q: f64) -> f64 {
        if self.step_size <= 0.0 {
            return q;
        }
        let eps = self.step_size * 1e-9;
        ((q / self.step_size) + eps).floor() * self.step_size
    }

    pub fn ensure_min(&self, price: f64, qty: f64) -> bool {
        if qty < self.min_qty {
            return false;
        }
        if self.min_notional > 0.0 && price * qty < self.min_notional {
            return false;
        }
        true
    }
}

fn get_f64(v: &serde_json::Value, k: &str) -> f64 {
    if let Some(s) = v.get(k).and_then(|x| x.as_str()) {
        return s.parse::<f64>().unwrap_or(0.0);
    }
    v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0)
}

pub fn parse_exchange_info(
    exchange_info: &serde_json::Value,
) -> anyhow::Result<std::collections::HashMap<String, SymbolRules>> {
    let mut out = std::collections::HashMap::new();
    let syms = exchange_info
        .get("symbols")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();

    for s in syms {
        let symbol = s
            .get("symbol")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        if symbol.is_empty() {
            continue;
        }
        let mut rules = SymbolRules {
            symbol: symbol.clone(),
            tick_size: 0.0,
            step_size: 0.0,
            min_qty: 0.0,
            min_notional: 0.0,
        };

        let filters = s
            .get("filters")
            .and_then(|x| x.as_array())
            .cloned()
            .unwrap_or_default();
        for f in filters {
            let ftype = f.get("filterType").and_then(|x| x.as_str()).unwrap_or("");
            match ftype {
                "PRICE_FILTER" => {
                    rules.tick_size = get_f64(&f, "tickSize");
                }
                "LOT_SIZE" => {
                    rules.step_size = get_f64(&f, "stepSize");
                    rules.min_qty = get_f64(&f, "minQty");
                }
                "MIN_NOTIONAL" => {
                    rules.min_notional = get_f64(&f, "minNotional");
                }
                "NOTIONAL" => {
                    // Newer filter shape: minNotional / maxNotional.
                    let mn = get_f64(&f, "minNotional");
                    if mn > 0.0 {
                        rules.min_notional = mn;
                    }
                }
                _ => {}
            }
        }

        out.insert(symbol, rules);
    }

    Ok(out)
}
