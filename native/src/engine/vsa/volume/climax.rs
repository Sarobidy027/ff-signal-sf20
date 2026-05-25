// ============================================================
// ff-signal-sf1 — Climax Volume Detector
// ============================================================

use crate::shared_types::Candle;

pub struct ClimaxVolumeDetector {
    volume_multiplier: f64,
    spread_multiplier: f64,
}

impl ClimaxVolumeDetector {
    pub fn new() -> Self {
        Self {
            volume_multiplier: 2.5,
            spread_multiplier: 1.5,
        }
    }

    pub fn is_climax(&self, candle: &Candle, avg_volume: f64, avg_range: f64) -> bool {
        let range = candle.high - candle.low;
        candle.volume > avg_volume * self.volume_multiplier
            && range > avg_range * self.spread_multiplier
    }

    pub fn climax_type(&self, candle: &Candle) -> String {
        let range = candle.high - candle.low;
        if range <= 0.0 {
            return "unknown".to_string();
        }
        let upper_close = (candle.close - candle.low) / range;
        if upper_close > 0.8 {
            "Buy".to_string()
        } else if upper_close < 0.2 {
            "Sell".to_string()
        } else {
            "Neutral".to_string()
        }
    }
}

impl Default for ClimaxVolumeDetector {
    fn default() -> Self {
        Self::new()
    }
}