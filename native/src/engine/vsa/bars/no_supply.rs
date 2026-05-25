// ============================================================
// ff-signal-sf1 — No Supply Detector
// ============================================================

use crate::shared_types::Candle;

pub struct NoSupplyDetector {
    volume_threshold: f64,
}

impl NoSupplyDetector {
    pub fn new() -> Self {
        Self {
            volume_threshold: 0.8,
        }
    }

    pub fn detect(&self, candles: &[Candle]) -> bool {
        if candles.len() < 20 {
            return false;
        }
        let avg_volume: f64 = candles.iter().map(|c| c.volume).sum::<f64>() / candles.len() as f64;
        let last = candles.last().unwrap();
        let is_down_bar = last.close < last.open;
        let is_low_volume = last.volume < avg_volume * self.volume_threshold;
        let is_down_trend = self.is_down_trend(candles);
        is_down_bar && is_low_volume && is_down_trend
    }

    fn is_down_trend(&self, candles: &[Candle]) -> bool {
        let lookback = 10.min(candles.len());
        let recent = &candles[candles.len() - lookback..];
        let first_half_avg: f64 = recent[..lookback / 2].iter().map(|c| c.close).sum::<f64>()
            / (lookback / 2) as f64;
        let second_half_avg: f64 = recent[lookback / 2..].iter().map(|c| c.close).sum::<f64>()
            / (lookback - lookback / 2) as f64;
        second_half_avg < first_half_avg
    }
}

impl Default for NoSupplyDetector {
    fn default() -> Self {
        Self::new()
    }
}