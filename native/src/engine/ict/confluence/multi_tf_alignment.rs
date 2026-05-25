// ============================================================
// ff-signal-sf1 — Multi-Timeframe Alignment Detector
// ============================================================

use crate::shared_types::Candle;

pub struct MultiTFAlignment {
    pub higher_tf_bullish: bool,
    pub higher_tf_bearish: bool,
}

impl MultiTFAlignment {
    pub fn new() -> Self {
        Self {
            higher_tf_bullish: false,
            higher_tf_bearish: false,
        }
    }

    pub fn check(&self, candles: &[Candle]) -> bool {
        if candles.len() < 50 {
            return false;
        }
        let mid = candles.len() / 2;
        let first_half_avg: f64 = candles[..mid].iter().map(|c| c.close).sum::<f64>() / mid as f64;
        let second_half_avg: f64 = candles[mid..].iter().map(|c| c.close).sum::<f64>() / (candles.len() - mid) as f64;
        second_half_avg > first_half_avg
    }
}

impl Default for MultiTFAlignment {
    fn default() -> Self {
        Self::new()
    }
}