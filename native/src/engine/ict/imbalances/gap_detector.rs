// ============================================================
// ff-signal-sf1 — Gap Detector
// ============================================================

use crate::shared_types::Candle;

pub struct GapDetector {
    min_gap_percent: f64,
}

impl GapDetector {
    pub fn new() -> Self {
        Self {
            min_gap_percent: 0.1,
        }
    }

    pub fn detect(&self, candles: &[Candle]) -> Vec<(usize, String)> {
        let mut gaps = Vec::new();
        if candles.len() < 2 {
            return gaps;
        }
        for i in 1..candles.len() {
            let prev_close = candles[i - 1].close;
            let curr_open = candles[i].open;
            let gap = (curr_open - prev_close).abs();
            let gap_pct = if prev_close > 0.0 {
                (gap / prev_close) * 100.0
            } else {
                0.0
            };
            if gap_pct >= self.min_gap_percent {
                let gap_type = if curr_open > prev_close {
                    "gap_up"
                } else {
                    "gap_down"
                };
                gaps.push((i, gap_type.to_string()));
            }
        }
        gaps
    }
}

impl Default for GapDetector {
    fn default() -> Self {
        Self::new()
    }
}