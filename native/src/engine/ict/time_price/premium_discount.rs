// ============================================================
// ff-signal-sf1 — Premium/Discount Zone Detector (CORRIGÉ FINAL)
// ============================================================

use crate::shared_types::Candle;

pub struct PremiumDiscount {
    lookback: usize,
}

impl PremiumDiscount {
    pub fn new() -> Self {
        Self { lookback: 50 }
    }

    pub fn determine_zone(&self, candles: &[Candle]) -> String {
        if candles.len() < 10 {
            return "unknown".to_string();
        }

        let lookback = self.lookback.min(candles.len());
        let recent = &candles[candles.len() - lookback..];
        let highest = recent.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let lowest = recent.iter().map(|c| c.low).fold(f64::MAX, f64::min);

        if highest <= lowest {
            return "equilibrium".to_string();
        }

        let range = highest - lowest;
        let _mid = (highest + lowest) / 2.0;
        let last_close = candles.last().unwrap().close;

        if last_close > highest - range * 0.382 {
            "premium".to_string()
        } else if last_close < lowest + range * 0.382 {
            "discount".to_string()
        } else {
            "equilibrium".to_string()
        }
    }

    pub fn is_premium(&self, price: f64, candles: &[Candle]) -> bool {
        if candles.len() < 10 { return false; }
        let lookback = self.lookback.min(candles.len());
        let recent = &candles[candles.len() - lookback..];
        let highest = recent.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let lowest = recent.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        let range = highest - lowest;
        price > highest - range * 0.382
    }

    pub fn is_discount(&self, price: f64, candles: &[Candle]) -> bool {
        if candles.len() < 10 { return false; }
        let lookback = self.lookback.min(candles.len());
        let recent = &candles[candles.len() - lookback..];
        let highest = recent.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let lowest = recent.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        let range = highest - lowest;
        price < lowest + range * 0.382
    }
}

impl Default for PremiumDiscount {
    fn default() -> Self {
        Self::new()
    }
}