// ============================================================
// ff-signal-sf1 — Delta Exhaustion Detector
// ============================================================

use crate::shared_types::Tick;

pub struct DeltaExhaustion {
    decay_threshold: f64,
}

impl DeltaExhaustion {
    pub fn new() -> Self {
        Self {
            decay_threshold: 0.5,
        }
    }

    /// Détecte l'épuisement du delta : le delta décroît alors que le prix continue
    pub fn detect(&self, ticks: &[Tick]) -> bool {
        if ticks.len() < 20 {
            return false;
        }

        let mid = ticks.len() / 2;
        let first_half = &ticks[..mid];
        let second_half = &ticks[mid..];

        let first_delta: f64 = first_half.iter().map(|t| {
            match t.direction {
                Some(1) => t.volume,
                Some(2) => -t.volume,
                _ => 0.0,
            }
        }).sum();

        let second_delta: f64 = second_half.iter().map(|t| {
            match t.direction {
                Some(1) => t.volume,
                Some(2) => -t.volume,
                _ => 0.0,
            }
        }).sum();

        // Delta décroissant
        if first_delta.abs() > 0.0 {
            let ratio = second_delta.abs() / first_delta.abs();
            ratio < self.decay_threshold
        } else {
            false
        }
    }
}

impl Default for DeltaExhaustion {
    fn default() -> Self {
        Self::new()
    }
}