// ============================================================
// ff-signal-sf1 — Module Hybrid (CORRIGÉ FINAL v2)
// ============================================================

pub mod adaptive_weights;
pub mod cross_validator;
pub mod fusion_engine;
pub mod risk_reward;
pub mod triple_filter;

/// Fonction de calcul de confiance pour le bridge NAPI
pub fn compute_confidence(_strategy: &str, tools: &[String], score: f64, risk_reward: f64) -> f64 {
    if risk_reward < 2.0 {
        return score.min(50.0);
    }
    if tools.len() < 2 {
        return score.min(60.0);
    }
    score.min(100.0)
}