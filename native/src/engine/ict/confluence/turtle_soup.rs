// ============================================================
// ff-signal-sf1 — Turtle Soup Pattern Detector
// ============================================================

use crate::shared_types::Candle;

pub struct TurtleSoupDetector;

impl TurtleSoupDetector {
    pub fn new() -> Self {
        Self
    }

    pub fn detect(&self, candles: &[Candle]) -> bool {
        if candles.len() < 20 {
            return false;
        }
        let lookback = 20.min(candles.len() - 1);
        let recent = &candles[candles.len() - lookback..];
        let highest = recent.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let lowest = recent.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        let last = candles.last().unwrap();
        (last.high > highest && last.close < highest) || (last.low < lowest && last.close > lowest)
    }
}

impl Default for TurtleSoupDetector {
    fn default() -> Self {
        Self::new()
    }
}