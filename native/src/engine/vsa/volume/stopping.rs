// ============================================================
// ff-signal-sf1 — Stopping Volume Detector
// ============================================================

use crate::shared_types::Candle;

pub struct StoppingVolumeDetector {
    volume_multiplier: f64,
    spread_threshold: f64,
}

impl StoppingVolumeDetector {
    pub fn new() -> Self {
        Self {
            volume_multiplier: 2.0,
            spread_threshold: 0.7,
        }
    }

    pub fn detect(&self, candle: &Candle, avg_volume: f64, avg_range: f64) -> bool {
        let range = candle.high - candle.low;
        let is_high_volume = candle.volume > avg_volume * self.volume_multiplier;
        let is_narrow_range = range < avg_range * self.spread_threshold;
        let closes_in_lower_half = (candle.close - candle.low) / range.max(0.0001) < 0.5;
        is_high_volume && is_narrow_range && closes_in_lower_half
    }

    pub fn detect_bullish(&self, candle: &Candle, avg_volume: f64, avg_range: f64) -> bool {
        let range = candle.high - candle.low;
        let is_high_volume = candle.volume > avg_volume * self.volume_multiplier;
        let is_narrow_range = range < avg_range * self.spread_threshold;
        let closes_in_upper_half = (candle.close - candle.low) / range.max(0.0001) > 0.5;
        is_high_volume && is_narrow_range && closes_in_upper_half
    }
}

impl Default for StoppingVolumeDetector {
    fn default() -> Self {
        Self::new()
    }
}