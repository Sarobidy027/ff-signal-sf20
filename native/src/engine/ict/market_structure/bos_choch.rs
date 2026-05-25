// ============================================================
// ff-signal-sf1 — BOS/CHoCH Detector (CORRIGÉ FINAL)
// ============================================================

use crate::shared_types::Candle;

pub struct BosChochDetector {
    lookback: usize,
    pub min_break_ratio: f64,
}

impl BosChochDetector {
    pub fn new() -> Self {
        Self {
            lookback: 5,
            min_break_ratio: 0.15,
        }
    }

    pub fn detect(&self, candles: &[Candle], atr: f64) -> Option<(String, f64)> {
        if candles.len() < self.lookback * 2 || atr <= 0.0 {
            return None;
        }

        let swings = self.find_swings(candles);
        if swings.len() < 2 {
            return None;
        }

        let min_break = atr * self.min_break_ratio;
        let last_swing = swings[swings.len() - 1].clone();
        let prev_swing = swings[swings.len() - 2].clone();

        if last_swing.1 == "high" && prev_swing.1 == "high" && last_swing.0 > prev_swing.0 + min_break {
            Some(("BOS_bullish".to_string(), last_swing.0))
        } else if last_swing.1 == "low" && prev_swing.1 == "low" && last_swing.0 < prev_swing.0 - min_break {
            Some(("BOS_bearish".to_string(), last_swing.0))
        } else if last_swing.1 == "high" && prev_swing.1 == "low" && last_swing.0 < prev_swing.0 - min_break {
            Some(("CHoCH_bearish".to_string(), last_swing.0))
        } else if last_swing.1 == "low" && prev_swing.1 == "high" && last_swing.0 > prev_swing.0 + min_break {
            Some(("CHoCH_bullish".to_string(), last_swing.0))
        } else {
            None
        }
    }

    fn find_swings(&self, candles: &[Candle]) -> Vec<(f64, String)> {
        let mut swings = Vec::new();
        for i in self.lookback..candles.len() - self.lookback {
            let slice = &candles[i - self.lookback..=i + self.lookback];
            let mid = self.lookback;
            let is_high = slice.iter().enumerate().all(|(j, c)| j == mid || c.high <= slice[mid].high);
            let is_low = slice.iter().enumerate().all(|(j, c)| j == mid || c.low >= slice[mid].low);
            if is_high {
                swings.push((slice[mid].high, "high".to_string()));
            }
            if is_low {
                swings.push((slice[mid].low, "low".to_string()));
            }
        }
        swings
    }
}

impl Default for BosChochDetector {
    fn default() -> Self {
        Self::new()
    }
}