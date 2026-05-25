// ============================================================
// ff-signal-sf1 — Order Flow Confidence (CORRIGÉ FINAL v3)
// ============================================================

use crate::types::{Direction, MarketContext};
use std::collections::HashMap;

pub struct OrderFlowConfidence {
    min_score: f64,
    max_score: f64,
}

impl OrderFlowConfidence {
    pub fn new() -> Self {
        Self { min_score: 0.0, max_score: 100.0 }
    }

    pub fn compute(
        &self,
        tools: &[String],
        _raw_score: f64,
        direction: Direction,
        _context: &MarketContext,
    ) -> f64 {
        if direction == Direction::Neutral { return 0.0; }

        let weights: HashMap<&str, f64> = [
            ("Absorption", 30.0),
            ("Delta_Divergence", 28.0),
            ("Absorption_Breakdown", 25.0),
            ("OB_Imbalance_Bid_Heavy", 22.0),
            ("OB_Imbalance_Ask_Heavy", 22.0),
            ("Delta_Exhaustion", 20.0),
            ("Iceberg", 15.0),
            ("Spoofing", 15.0),
            ("Volume_Cluster", 12.0),
            ("Liquidity_Levels", 10.0),
            ("POC", 8.0),
            ("Footprint", 6.0),
        ].iter().cloned().collect();

        let bullish_keywords = ["Bid_Heavy", "Bullish"];
        let bearish_keywords = ["Ask_Heavy", "Bearish"];

        let mut score = 0.0;
        let mut confirmations = 0;
        let mut contradictions = 0;

        for tool_name in tools {
            let w = weights.iter()
                .find(|(k, _)| tool_name.contains(*k))
                .map(|(_, v)| *v)
                .unwrap_or(4.0);

            let is_bullish = bullish_keywords.iter().any(|k| tool_name.contains(k));
            let is_bearish = bearish_keywords.iter().any(|k| tool_name.contains(k));

            if (direction == Direction::Long && is_bullish) || (direction == Direction::Short && is_bearish) {
                score += w;
                confirmations += 1;
            } else if (direction == Direction::Long && is_bearish) || (direction == Direction::Short && is_bullish) {
                contradictions += 1;
            } else {
                score += w * 0.4;
                confirmations += 1;
            }
        }

        let ob_bonus = if tools.iter().any(|t| t.contains("OB_") || t.contains("Absorption")) { 8.0 } else { 0.0 };
        let contradiction_penalty = contradictions as f64 * 10.0;

        if confirmations < 2 {
            return (score + ob_bonus - contradiction_penalty).min(55.0).max(0.0);
        }

        (score + ob_bonus - contradiction_penalty).min(self.max_score).max(self.min_score)
    }
}

impl Default for OrderFlowConfidence {
    fn default() -> Self { Self::new() }
}