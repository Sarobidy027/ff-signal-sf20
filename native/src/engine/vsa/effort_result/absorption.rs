// ============================================================
// ff-signal-sf1 — Absorption Detector (Stopping Volume context)
// ============================================================

use crate::shared_types::Candle;

pub struct AbsorptionDetector {
    volume_multiplier: f64,
    spread_threshold: f64,
}

impl AbsorptionDetector {
    pub fn new() -> Self {
        Self {
            volume_multiplier: 1.5,
            spread_threshold: 0.5,
        }
    }

    pub fn detect(&self, candles: &[Candle]) -> bool {
        if candles.len() < 20 {
            return false;
        }
        let avg_volume: f64 = candles.iter().map(|c| c.volume).sum::<f64>() / candles.len() as f64;
        let avg_range: f64 =
            candles.iter().map(|c| c.high - c.low).sum::<f64>() / candles.len() as f64;
        let last = candles.last().unwrap();
        let range = last.high - last.low;
        let is_high_volume = last.volume > avg_volume * self.volume_multiplier;
        let is_narrow_spread = range < avg_range * self.spread_threshold;
        let is_reversal = (last.close > last.open && candles[candles.len() - 2].close < candles[candles.len() - 2].open)
            || (last.close < last.open && candles[candles.len() - 2].close > candles[candles.len() - 2].open);
        is_high_volume && is_narrow_spread && is_reversal
    }
}

impl Default for AbsorptionDetector {
    fn default() -> Self {
        Self::new()
    }
}