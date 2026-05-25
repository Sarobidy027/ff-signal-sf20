// ============================================================
// ff-signal-sf1 — Upthrust Detector (CORRIGÉ)
// ============================================================

use crate::shared_types::Candle;

pub struct UpthrustDetector {
    wick_threshold: f64,
    volume_threshold: f64,
}

impl UpthrustDetector {
    pub fn new() -> Self {
        Self {
            wick_threshold: 0.6,
            volume_threshold: 1.2,
        }
    }

    pub fn detect(&self, current: &Candle, previous: &Candle, avg_volume: f64) -> bool {
        let range = current.high - current.low;
        if range <= 0.0 {
            return false;
        }
        let upper_wick = current.high - current.open.max(current.close);
        let _body = (current.open - current.close).abs();
        let is_high_volume = current.volume > avg_volume * self.volume_threshold;
        let is_long_upper_wick = upper_wick > range * self.wick_threshold;
        let closes_lower = current.close < current.open;
        let breaks_prev_high = current.high > previous.high;
        is_high_volume && is_long_upper_wick && closes_lower && breaks_prev_high
    }
}

impl Default for UpthrustDetector {
    fn default() -> Self {
        Self::new()
    }
}