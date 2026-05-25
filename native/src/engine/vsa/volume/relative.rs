// ============================================================
// ff-signal-sf1 — Relative Volume Detector
// ============================================================

use crate::shared_types::Candle;

pub struct RelativeVolumeDetector;

impl RelativeVolumeDetector {
    pub fn new() -> Self {
        Self
    }

    pub fn ratio(&self, candle: &Candle, avg_volume: f64) -> f64 {
        if avg_volume > 0.0 {
            candle.volume / avg_volume
        } else {
            1.0
        }
    }

    pub fn is_high(&self, candle: &Candle, avg_volume: f64, threshold: f64) -> bool {
        self.ratio(candle, avg_volume) > threshold
    }

    pub fn is_low(&self, candle: &Candle, avg_volume: f64, threshold: f64) -> bool {
        self.ratio(candle, avg_volume) < threshold
    }

    pub fn volume_trend(&self, candles: &[Candle]) -> String {
        if candles.len() < 10 {
            return "stable".to_string();
        }
        let first_half: f64 = candles[..5].iter().map(|c| c.volume).sum::<f64>() / 5.0;
        let second_half: f64 = candles[candles.len() - 5..].iter().map(|c| c.volume).sum::<f64>()
            / 5.0;
        if second_half > first_half * 1.2 {
            "increasing".to_string()
        } else if second_half < first_half * 0.8 {
            "decreasing".to_string()
        } else {
            "stable".to_string()
        }
    }
}

impl Default for RelativeVolumeDetector {
    fn default() -> Self {
        Self::new()
    }
}