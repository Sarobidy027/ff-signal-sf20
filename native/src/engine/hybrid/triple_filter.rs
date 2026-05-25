// ============================================================
// ff-signal-sf1 — Triple Filter (optimisé)
// ============================================================

use crate::types::{Direction, StrategyResult};

pub struct TripleFilter {
    min_score: f64,
    min_rr: f64,
    pub min_tools_required: usize,
}

impl TripleFilter {
    pub fn new() -> Self {
        Self {
            min_score: 75.0,
            min_rr: 2.0,
            min_tools_required: 3,
        }
    }

    pub fn filter(&self, result: &StrategyResult) -> bool {
        result.is_valid
            && result.score >= self.min_score
            && result.risk_reward_ratio >= self.min_rr
            && result.direction != Direction::Neutral
            && result.tools_triggered.len() >= self.min_tools_required
    }

    pub fn filter_all(
        &self,
        ict: Option<&StrategyResult>,
        vsa: Option<&StrategyResult>,
        orderflow: Option<&StrategyResult>,
    ) -> (bool, bool, bool) {
        let ict_ok = ict.map(|r| self.filter(r)).unwrap_or(false);
        let vsa_ok = vsa.map(|r| self.filter(r)).unwrap_or(false);
        let of_ok = orderflow.map(|r| self.filter(r)).unwrap_or(false);
        (ict_ok, vsa_ok, of_ok)
    }
}

impl Default for TripleFilter {
    fn default() -> Self { Self::new() }
}