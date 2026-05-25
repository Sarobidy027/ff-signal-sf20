// ============================================================
// ff-signal-sf1 — Inducement Detector
// ============================================================

use crate::shared_types::Candle;

pub struct InducementDetector;

impl InducementDetector {
    pub fn new() -> Self {
        Self
    }

    pub fn detect(&self, candles: &[Candle]) -> Vec<bool> {
        let mut results = Vec::new();
        if candles.len() < 5 {
            return results;
        }
        for i in 4..candles.len() {
            let prev_high = candles[i - 4..i].iter().map(|c| c.high).fold(f64::MIN, f64::max);
            let prev_low = candles[i - 4..i].iter().map(|c| c.low).fold(f64::MAX, f64::min);
            let current = &candles[i];
            let induced = (current.high > prev_high && current.close < prev_high)
                || (current.low < prev_low && current.close > prev_low);
            results.push(induced);
        }
        results
    }
}

impl Default for InducementDetector {
    fn default() -> Self {
        Self::new()
    }
}