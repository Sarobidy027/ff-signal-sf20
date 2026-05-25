// ============================================================
// ff-signal-sf1 — Footprint Profile Calculator
// ============================================================

use crate::shared_types::Tick;
use std::collections::BTreeMap;

pub struct FootprintProfile {
    price_precision: u32,
}

impl FootprintProfile {
    pub fn new() -> Self {
        Self {
            price_precision: 5,
        }
    }

    /// Calcule le profil de volume par niveau de prix
    pub fn compute(&self, ticks: &[Tick]) -> BTreeMap<i64, (f64, f64, f64)> {
        let mut profile: BTreeMap<i64, (f64, f64, f64)> = BTreeMap::new();

        for tick in ticks {
            let price_key = self.price_to_key(tick.price);
            let entry = profile.entry(price_key).or_insert((0.0, 0.0, 0.0));

            match tick.direction {
                Some(1) => {
                    entry.0 += tick.volume;
                }
                Some(2) => {
                    entry.1 += tick.volume;
                }
                _ => {}
            }
            entry.2 = entry.0 + entry.1;
        }

        profile
    }

    /// Calcule le delta par niveau
    pub fn delta_by_level(&self, ticks: &[Tick]) -> BTreeMap<i64, f64> {
        let profile = self.compute(ticks);
        profile
            .into_iter()
            .map(|(k, (buy, sell, _))| (k, buy - sell))
            .collect()
    }

    /// Trouve les niveaux avec le plus fort déséquilibre
    pub fn max_imbalance_levels(&self, ticks: &[Tick], top_n: usize) -> Vec<(f64, f64)> {
        let delta_map = self.delta_by_level(ticks);
        let mut levels: Vec<(f64, f64)> = delta_map
            .into_iter()
            .map(|(k, d)| (self.key_to_price(k), d.abs()))
            .collect();
        levels.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        levels.truncate(top_n);
        levels
    }

    fn price_to_key(&self, price: f64) -> i64 {
        (price * 10f64.powi(self.price_precision as i32)).round() as i64
    }

    fn key_to_price(&self, key: i64) -> f64 {
        key as f64 / 10f64.powi(self.price_precision as i32)
    }
}

impl Default for FootprintProfile {
    fn default() -> Self {
        Self::new()
    }
}