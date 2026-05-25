// ============================================================
// ff-signal-sf1 — Wide Spread Detector
// ============================================================

use crate::shared_types::Candle;

pub struct WideSpreadDetector {
    threshold: f64,
}

impl WideSpreadDetector {
    pub fn new() -> Self {
        Self { threshold: 1.5 }
    }

    pub fn detect(&self, candle: &Candle, avg_range: f64) -> bool {
        let range = candle.high - candle.low;
        avg_range > 0.0 && range > avg_range * self.threshold
    }
}

impl Default for WideSpreadDetector {
    fn default() -> Self {
        Self::new()
    }
}