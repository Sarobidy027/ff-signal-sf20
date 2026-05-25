// ============================================================
// ff-signal-sf1 — Adaptive Weights (CORRIGÉ FINAL)
// ============================================================

use crate::types::{MarketContext, VolatilityRegime};

pub struct AdaptiveWeights;

impl AdaptiveWeights {
    pub fn new() -> Self { Self }

    pub fn determine(&self, context: &MarketContext) -> (f64, f64, f64) {
        match context.volatility_regime {
            VolatilityRegime::Low => (0.40, 0.25, 0.35),
            VolatilityRegime::Normal => (0.33, 0.34, 0.33),
            VolatilityRegime::High => (0.22, 0.50, 0.28),
        }
    }

    pub fn determine_with_volume(&self, context: &MarketContext) -> (f64, f64, f64) {
        let (mut w_ict, mut w_vsa, mut w_of) = self.determine(context);
        if context.volume_ratio > 2.5 {
            w_vsa += 0.12; w_ict -= 0.06; w_of -= 0.06;
        } else if context.volume_ratio > 1.8 {
            w_vsa += 0.08; w_ict -= 0.04; w_of -= 0.04;
        } else if context.volume_ratio < 0.4 {
            w_ict += 0.06; w_of += 0.06; w_vsa -= 0.12;
        }
        let total = w_ict + w_vsa + w_of;
        if total > 0.0 { (w_ict / total, w_vsa / total, w_of / total) }
        else { (0.33, 0.34, 0.33) }
    }
}

impl Default for AdaptiveWeights {
    fn default() -> Self { Self::new() }
}