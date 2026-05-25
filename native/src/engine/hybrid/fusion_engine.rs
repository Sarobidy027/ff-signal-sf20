// ============================================================
// ff-signal-sf1 — Fusion Engine (CORRIGÉ FINAL)
// ============================================================

use crate::types::{Direction, StrategyResult};

pub struct FusionEngine {
    pub min_consensus_ratio: f64,
}

impl FusionEngine {
    pub fn new() -> Self { Self { min_consensus_ratio: 0.6 } }

    pub fn compute_entry(
        &self,
        ict: Option<&StrategyResult>,
        vsa: Option<&StrategyResult>,
        orderflow: Option<&StrategyResult>,
    ) -> f64 {
        let mut entries = Vec::new();
        if let Some(r) = ict { if r.is_valid { entries.push(r.entry_price); } }
        if let Some(r) = vsa { if r.is_valid { entries.push(r.entry_price); } }
        if let Some(r) = orderflow { if r.is_valid { entries.push(r.entry_price); } }
        if entries.is_empty() { return 0.0; }
        entries.iter().sum::<f64>() / entries.len() as f64
    }

    pub fn compute_stop_loss(
        &self,
        ict: Option<&StrategyResult>,
        vsa: Option<&StrategyResult>,
        orderflow: Option<&StrategyResult>,
        direction: Direction,
    ) -> f64 {
        let mut stops = Vec::new();
        for result in [ict, vsa, orderflow].iter() {
            if let Some(r) = result {
                if r.is_valid && r.direction == direction { stops.push(r.stop_loss); }
            }
        }
        if stops.is_empty() { return 0.0; }
        match direction {
            Direction::Long => stops.iter().cloned().fold(f64::MAX, f64::max),
            Direction::Short => stops.iter().cloned().fold(f64::MIN, f64::min),
            Direction::Neutral => stops.iter().sum::<f64>() / stops.len() as f64,
        }
    }

    pub fn compute_take_profit(
        &self,
        ict: Option<&StrategyResult>,
        vsa: Option<&StrategyResult>,
        orderflow: Option<&StrategyResult>,
        direction: Direction,
    ) -> f64 {
        let mut tps = Vec::new();
        for result in [ict, vsa, orderflow].iter() {
            if let Some(r) = result {
                if r.is_valid && r.direction == direction { tps.push(r.take_profit); }
            }
        }
        if tps.is_empty() { return 0.0; }
        match direction {
            Direction::Long => tps.iter().cloned().fold(f64::MIN, f64::max),
            Direction::Short => tps.iter().cloned().fold(f64::MAX, f64::min),
            Direction::Neutral => tps.iter().sum::<f64>() / tps.len() as f64,
        }
    }

    pub fn compute_score(
        &self,
        ict: Option<&StrategyResult>,
        vsa: Option<&StrategyResult>,
        orderflow: Option<&StrategyResult>,
        weights: (f64, f64, f64),
    ) -> f64 {
        let mut total_score = 0.0;
        let mut total_weight = 0.0;
        if let Some(r) = ict { if r.is_valid { total_score += r.score * weights.0; total_weight += weights.0; } }
        if let Some(r) = vsa { if r.is_valid { total_score += r.score * weights.1; total_weight += weights.1; } }
        if let Some(r) = orderflow { if r.is_valid { total_score += r.score * weights.2; total_weight += weights.2; } }
        if total_weight > 0.0 { total_score / total_weight } else { 0.0 }
    }
}

impl Default for FusionEngine {
    fn default() -> Self { Self::new() }
}