// ============================================================
// ff-signal-sf1 — Narrow Spread Detector
// ============================================================

use crate::shared_types::Candle;

pub struct NarrowSpreadDetector {
    threshold: f64,
}

impl NarrowSpreadDetector {
    pub fn new() -> Self {
        Self { threshold: 0.6 }
    }

    pub fn detect(&self, candle: &Candle, avg_range: f64) -> bool {
        let range = candle.high - candle.low;
        avg_range > 0.0 && range < avg_range * self.threshold
    }
}

impl Default for NarrowSpreadDetector {
    fn default() -> Self {
        Self::new()
    }
}