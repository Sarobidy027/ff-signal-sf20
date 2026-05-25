// ============================================================
// ff-signal-sf1 — Risk/Reward Calculator (CORRIGÉ FINAL)
// ============================================================

use crate::types::Direction;

pub struct RiskRewardCalculator {
    pub min_ratio_scalp: f64,
    pub min_ratio_day: f64,
    pub min_ratio_swing: f64,
}

impl RiskRewardCalculator {
    pub fn new() -> Self {
        Self {
            min_ratio_scalp: 1.5,
            min_ratio_day: 2.0,
            min_ratio_swing: 3.0,
        }
    }

    pub fn compute(
        &self,
        entry: f64,
        stop_loss: f64,
        take_profit: f64,
        _direction: Direction,
    ) -> f64 {
        if entry <= 0.0 || stop_loss <= 0.0 || take_profit <= 0.0 { return 0.0; }
        let risk = (entry - stop_loss).abs();
        let reward = (take_profit - entry).abs();
        if risk > 0.0 { reward / risk } else { 0.0 }
    }

    pub fn is_acceptable(&self, ratio: f64, timeframe: &str) -> bool {
        let min_rr = self.min_rr_for_timeframe(timeframe);
        ratio >= min_rr
    }

    pub fn min_rr_for_timeframe(&self, timeframe: &str) -> f64 {
        match timeframe {
            "1m" | "5m" => self.min_ratio_scalp,
            "15m" | "30m" => self.min_ratio_day,
            "1h" | "2h" => self.min_ratio_day,
            "4h" | "1d" => self.min_ratio_swing,
            _ => self.min_ratio_day,
        }
    }
}

impl Default for RiskRewardCalculator {
    fn default() -> Self { Self::new() }
}