// ============================================================
// ff-signal-sf1 — SMR (Support / Mid / Resistance) Detector
// ============================================================

use crate::shared_types::Candle;

pub struct SMRDetector;

impl SMRDetector {
    pub fn new() -> Self {
        Self
    }

    pub fn detect(&self, candles: &[Candle]) -> bool {
        if candles.len() < 20 {
            return false;
        }
        let high = candles.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let low = candles.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        let last_close = candles.last().map(|c| c.close).unwrap_or(0.0);
        let mid = (high + low) / 2.0;
        (last_close - mid).abs() / (high - low).max(0.0001) < 0.1
    }
}

impl Default for SMRDetector {
    fn default() -> Self {
        Self::new()
    }
}