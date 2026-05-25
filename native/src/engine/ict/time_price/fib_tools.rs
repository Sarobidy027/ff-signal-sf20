// ============================================================
// ff-signal-sf1 — Fibonacci Tools (OTE, Retracements)
// ============================================================

use crate::shared_types::Candle;

pub struct FibTools {
    ote_low: f64,
    ote_high: f64,
}

impl FibTools {
    pub fn new() -> Self {
        Self {
            ote_low: 0.618,
            ote_high: 0.79,
        }
    }

    pub fn calculate_ote(&self, candles: &[Candle]) -> Vec<(f64, f64)> {
        let mut ote_zones = Vec::new();
        if candles.len() < 20 {
            return ote_zones;
        }

        let recent = &candles[candles.len() - 20..];
        let highest = recent.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let lowest = recent.iter().map(|c| c.low).fold(f64::MAX, f64::min);

        if highest <= lowest {
            return ote_zones;
        }

        let range = highest - lowest;
        let ote_bottom = highest - range * self.ote_high;
        let ote_top = highest - range * self.ote_low;
        ote_zones.push((ote_bottom, ote_top));

        let ote_bottom_bear = lowest + range * self.ote_low;
        let ote_top_bear = lowest + range * self.ote_high;
        ote_zones.push((ote_bottom_bear, ote_top_bear));

        ote_zones
    }

    pub fn is_in_ote(&self, price: f64, candles: &[Candle]) -> bool {
        let zones = self.calculate_ote(candles);
        for (bottom, top) in zones {
            if price >= bottom && price <= top {
                return true;
            }
        }
        false
    }

    pub fn fib_retracement(&self, high: f64, low: f64) -> Vec<(f64, f64)> {
        let range = (high - low).abs();
        let levels = vec![0.0, 0.236, 0.382, 0.5, 0.618, 0.786, 1.0];
        levels
            .iter()
            .map(|&l| {
                let level = if high > low {
                    high - range * l
                } else {
                    low + range * l
                };
                (l, level)
            })
            .collect()
    }
}

impl Default for FibTools {
    fn default() -> Self {
        Self::new()
    }
}