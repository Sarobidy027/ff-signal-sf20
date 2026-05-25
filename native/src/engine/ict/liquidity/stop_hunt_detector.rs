// ============================================================
// ff-signal-sf1 — Stop Hunt Detector
// ============================================================

use crate::shared_types::Candle;

pub struct StopHuntDetector {
    wick_threshold: f64,
}

impl StopHuntDetector {
    pub fn new() -> Self {
        Self {
            wick_threshold: 1.5,
        }
    }

    pub fn detect(&self, candles: &[Candle]) -> Vec<bool> {
        let mut hunts = Vec::new();
        if candles.len() < 10 {
            return hunts;
        }
        for i in 10..candles.len() {
            let prev_high = candles[i - 10..i].iter().map(|c| c.high).fold(f64::MIN, f64::max);
            let prev_low = candles[i - 10..i].iter().map(|c| c.low).fold(f64::MAX, f64::min);
            let current = &candles[i];
            let body = (current.open - current.close).abs();
            let upper_wick = current.high - current.open.max(current.close);
            let lower_wick = current.open.min(current.close) - current.low;
            let hunted = (current.high > prev_high && upper_wick > body * self.wick_threshold)
                || (current.low < prev_low && lower_wick > body * self.wick_threshold);
            hunts.push(hunted);
        }
        hunts
    }
}

impl Default for StopHuntDetector {
    fn default() -> Self {
        Self::new()
    }
}