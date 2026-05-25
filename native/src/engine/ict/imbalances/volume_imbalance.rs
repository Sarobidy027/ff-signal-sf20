// ============================================================
// ff-signal-sf1 — Volume Imbalance Detector
// ============================================================

use crate::shared_types::Candle;

pub struct VolumeImbalanceDetector {
    threshold_multiplier: f64,
}

impl VolumeImbalanceDetector {
    pub fn new() -> Self {
        Self {
            threshold_multiplier: 1.5,
        }
    }

    pub fn detect(&self, candles: &[Candle]) -> Vec<usize> {
        let mut imbalances = Vec::new();
        if candles.len() < 20 {
            return imbalances;
        }
        let avg_volume: f64 = candles.iter().map(|c| c.volume).sum::<f64>() / candles.len() as f64;
        for (i, candle) in candles.iter().enumerate() {
            if candle.volume > avg_volume * self.threshold_multiplier {
                imbalances.push(i);
            }
        }
        imbalances
    }
}

impl Default for VolumeImbalanceDetector {
    fn default() -> Self {
        Self::new()
    }
}