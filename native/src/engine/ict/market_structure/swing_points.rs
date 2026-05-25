// ============================================================
// ff-signal-sf1 — Swing Points Detector ICT (CORRIGÉ)
// ============================================================

use crate::shared_types::{Candle, SwingPoint};

pub struct SwingPointsDetector {
    period: usize,
}

impl SwingPointsDetector {
    pub fn new() -> Self {
        Self { period: 5 }
    }

    pub fn detect(&self, candles: &[Candle]) -> Vec<SwingPoint> {
        let mut swings = Vec::new();
        if candles.len() < self.period * 2 + 1 {
            return swings;
        }

        for i in self.period..candles.len() - self.period {
            let current_high = candles[i].high;
            let current_low = candles[i].low;

            let is_swing_high = (i - self.period..=i + self.period).all(|j| {
                j == i || candles[j].high <= current_high
            });

            if is_swing_high {
                swings.push(SwingPoint {
                    symbol: candles[i].symbol.clone(),
                    timeframe: candles[i].timeframe.clone(),
                    timestamp: candles[i].timestamp,
                    price: current_high,
                    swing_type: "high".to_string(),
                });
            }

            let is_swing_low = (i - self.period..=i + self.period).all(|j| {
                j == i || candles[j].low >= current_low
            });

            if is_swing_low {
                swings.push(SwingPoint {
                    symbol: candles[i].symbol.clone(),
                    timeframe: candles[i].timeframe.clone(),
                    timestamp: candles[i].timestamp,
                    price: current_low,
                    swing_type: "low".to_string(),
                });
            }
        }

        swings
    }

    pub fn get_last_high(&self, candles: &[Candle]) -> Option<f64> {
        let swings = self.detect(candles);
        swings.iter().rev().find(|s| s.swing_type == "high").map(|s| s.price)
    }

    pub fn get_last_low(&self, candles: &[Candle]) -> Option<f64> {
        let swings = self.detect(candles);
        swings.iter().rev().find(|s| s.swing_type == "low").map(|s| s.price)
    }
}

impl Default for SwingPointsDetector {
    fn default() -> Self {
        Self::new()
    }
}