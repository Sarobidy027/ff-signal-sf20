// ============================================================
// ff-signal-sf1 — Reverse Upthrust Detector (CORRIGÉ)
// ============================================================

use crate::shared_types::Candle;

pub struct ReverseUpthrustDetector {
    wick_threshold: f64,
    volume_threshold: f64,
}

impl ReverseUpthrustDetector {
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
        let lower_wick = current.open.min(current.close) - current.low;
        let _body = (current.open - current.close).abs();
        let is_high_volume = current.volume > avg_volume * self.volume_threshold;
        let is_long_lower_wick = lower_wick > range * self.wick_threshold;
        let closes_higher = current.close > current.open;
        let breaks_prev_low = current.low < previous.low;
        is_high_volume && is_long_lower_wick && closes_higher && breaks_prev_low
    }
}

impl Default for ReverseUpthrustDetector {
    fn default() -> Self {
        Self::new()
    }
}