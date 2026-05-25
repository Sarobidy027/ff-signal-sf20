// ============================================================
// ff-signal-sf1 — Wyckoff Law (Effort vs Result)
// ============================================================

use crate::shared_types::Candle;

pub struct WyckoffLaw;

impl WyckoffLaw {
    pub fn new() -> Self {
        Self
    }

    pub fn evaluate(&self, candle: &Candle, avg_volume: f64, avg_range: f64) -> (bool, String) {
        let volume_ratio = if avg_volume > 0.0 {
            candle.volume / avg_volume
        } else {
            1.0
        };
        let range_ratio = if avg_range > 0.0 {
            (candle.high - candle.low) / avg_range
        } else {
            1.0
        };

        // Effort élevé (volume) + Résultat faible (range) = retournement probable
        if volume_ratio > 1.5 && range_ratio < 0.7 {
            return (true, "High_Effort_Low_Result".to_string());
        }

        // Effort faible (volume) + Résultat élevé (range) = mouvement sans conviction
        if volume_ratio < 0.6 && range_ratio > 1.3 {
            return (true, "Low_Effort_High_Result".to_string());
        }

        (false, "Balanced".to_string())
    }
}

impl Default for WyckoffLaw {
    fn default() -> Self {
        Self::new()
    }
}