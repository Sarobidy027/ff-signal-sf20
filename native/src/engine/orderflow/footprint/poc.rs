// ============================================================
// ff-signal-sf1 — Point of Control (POC) Calculator
// ============================================================

use crate::shared_types::Tick;
use std::collections::HashMap;

pub struct PointOfControl {
    price_precision: u32,
}

impl PointOfControl {
    pub fn new() -> Self {
        Self {
            price_precision: 5,
        }
    }

    /// Calcule le POC (niveau de prix avec le plus de volume)
    pub fn compute(&self, ticks: &[Tick]) -> f64 {
        if ticks.is_empty() {
            return 0.0;
        }

        let mut volume_by_price: HashMap<i64, f64> = HashMap::new();

        for tick in ticks {
            let key = (tick.price * 10f64.powi(self.price_precision as i32)).round() as i64;
            *volume_by_price.entry(key).or_insert(0.0) += tick.volume;
        }

        volume_by_price
            .into_iter()
            .max_by(|(_, v1), (_, v2)| v1.partial_cmp(v2).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(k, _)| k as f64 / 10f64.powi(self.price_precision as i32))
            .unwrap_or(0.0)
    }

    /// Calcule le POC sur une fenêtre glissante
    pub fn rolling_poc(&self, ticks: &[Tick], window_size: usize) -> Vec<f64> {
        let mut pocs = Vec::new();
        if ticks.len() < window_size {
            if !ticks.is_empty() {
                pocs.push(self.compute(ticks));
            }
            return pocs;
        }

        for i in 0..=ticks.len() - window_size {
            let window = &ticks[i..i + window_size];
            pocs.push(self.compute(window));
        }

        pocs
    }

    /// Vérifie si le prix s'éloigne du POC (retour probable)
    pub fn is_extended_from_poc(&self, current_price: f64, poc: f64, threshold: f64) -> bool {
        if poc <= 0.0 {
            return false;
        }
        ((current_price - poc).abs() / poc) > threshold
    }
}

impl Default for PointOfControl {
    fn default() -> Self {
        Self::new()
    }
}