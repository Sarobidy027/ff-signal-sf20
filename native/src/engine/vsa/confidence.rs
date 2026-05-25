// ============================================================
// ff-signal-sf1 — VSA Confidence (scoring strict) — CORRIGÉ
// ============================================================

use crate::types::{Direction, MarketContext, VolatilityRegime};
use std::collections::HashMap;

pub struct VsaConfidence {
    min_score: f64,
    max_score: f64,
}

impl VsaConfidence {
    pub fn new() -> Self {
        Self { min_score: 0.0, max_score: 100.0 }
    }

    pub fn compute(
        &self,
        tools: &[String],
        _raw_score: f64,
        direction: Direction,
        context: &MarketContext,
    ) -> f64 {
        if direction == Direction::Neutral { return 0.0; }

        let weights: HashMap<&str, f64> = [
            ("Stopping_Volume", 35.0),
            ("Climax_Buy", 30.0),
            ("Climax_Sell", 30.0),
            ("Absorption", 28.0),
            ("Effort_Result_High_Effort_Low_Result", 25.0),
            ("Reverse_Upthrust", 22.0),
            ("Upthrust", 20.0),
            ("No_Supply", 18.0),
            ("No_Demand", 16.0),
            ("Wide_Spread", 10.0),
            ("Narrow_Spread", 8.0),
            ("High_Rel_Volume", 8.0),
            ("Low_Rel_Volume", 4.0),
        ].iter().cloned().collect();

        let bullish_tools: Vec<&str> = vec!["Stopping_Volume", "Reverse_Upthrust", "No_Supply"];
        let bearish_tools: Vec<&str> = vec!["Upthrust", "No_Demand"];

        let mut score = 0.0;
        let mut confirmations = 0;
        let mut contradictions = 0;
        let mut top_tools_triggered = 0;

        for tool_name in tools {
            let w = weights.iter()
                .find(|(k, _)| tool_name.contains(*k))
                .map(|(_, v)| *v)
                .unwrap_or(5.0);

            let is_bullish = bullish_tools.iter().any(|t| tool_name.contains(t));
            let is_bearish = bearish_tools.iter().any(|t| tool_name.contains(t));

            if (direction == Direction::Long && is_bullish) || (direction == Direction::Short && is_bearish) {
                score += w;
                confirmations += 1;
                if w >= 25.0 { top_tools_triggered += 1; }
            } else if (direction == Direction::Long && is_bearish) || (direction == Direction::Short && is_bullish) {
                contradictions += 1;
            } else {
                score += w * 0.5;
                confirmations += 1;
            }
        }

        let confluence_bonus = top_tools_triggered as f64 * 6.0;
        let contradiction_penalty = if contradictions > 0 {
            12.0 * contradictions as f64
        } else { 0.0 };

        let volatility_bonus = match context.volatility_regime {
            VolatilityRegime::High => 8.0,
            VolatilityRegime::Normal => 4.0,
            VolatilityRegime::Low => 0.0,
        };

        let volume_bonus = if context.volume_ratio > 1.5 { 8.0 }
            else if context.volume_ratio > 1.2 { 4.0 }
            else { 0.0 };

        if confirmations < 2 {
            return (score + confluence_bonus + volatility_bonus + volume_bonus - contradiction_penalty)
                .min(55.0).max(0.0);
        }

        (score + confluence_bonus + volatility_bonus + volume_bonus - contradiction_penalty)
            .min(self.max_score).max(self.min_score)
    }
}

impl Default for VsaConfidence {
    fn default() -> Self {
        Self::new()
    }
}