// ============================================================
// ff-signal-sf1 — Spread Analyzer
// ============================================================

use crate::shared_types::Candle;

pub struct SpreadAnalyzer;

impl SpreadAnalyzer {
    pub fn new() -> Self {
        Self
    }

    pub fn analyze(&self, candles: &[Candle]) -> (f64, f64, String) {
        if candles.is_empty() {
            return (0.0, 0.0, "unknown".to_string());
        }
        let avg_range: f64 =
            candles.iter().map(|c| c.high - c.low).sum::<f64>() / candles.len() as f64;
        let last_range = candles.last().map(|c| c.high - c.low).unwrap_or(0.0);
        let ratio = if avg_range > 0.0 {
            last_range / avg_range
        } else {
            1.0
        };
        let classification = if ratio > 1.5 {
            "wide".to_string()
        } else if ratio < 0.6 {
            "narrow".to_string()
        } else {
            "normal".to_string()
        };
        (last_range, avg_range, classification)
    }

    pub fn is_expanding(&self, candles: &[Candle]) -> bool {
        if candles.len() < 5 {
            return false;
        }
        let recent_avg: f64 = candles[candles.len() - 3..]
            .iter()
            .map(|c| c.high - c.low)
            .sum::<f64>()
            / 3.0;
        let prev_avg: f64 = candles[candles.len() - 6..candles.len() - 3]
            .iter()
            .map(|c| c.high - c.low)
            .sum::<f64>()
            / 3.0;
        recent_avg > prev_avg * 1.2
    }
}

impl Default for SpreadAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}