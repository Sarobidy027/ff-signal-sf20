// ============================================================
// ff-signal-sf1 — Volume Cluster Detector (CORRIGÉ FINAL)
// ============================================================

use crate::shared_types::Tick;
use std::collections::HashMap;

pub struct VolumeCluster {
    price_precision: u32,
    cluster_threshold: f64,
}

pub struct VolumeClusterResult {
    pub price_low: f64,
    pub price_high: f64,
    pub total_volume: f64,
    pub vpoc: f64,
}

impl VolumeCluster {
    pub fn new() -> Self {
        Self {
            price_precision: 5,
            cluster_threshold: 2.0,
        }
    }

    /// Détecte les zones de concentration de volume
    pub fn detect(&self, ticks: &[Tick]) -> Vec<VolumeClusterResult> {
        if ticks.is_empty() {
            return Vec::new();
        }

        let mut volume_by_price: HashMap<i64, f64> = HashMap::new();
        let total_volume: f64 = ticks.iter().map(|t| t.volume).sum();

        for tick in ticks {
            let key = (tick.price * 10f64.powi(self.price_precision as i32)).round() as i64;
            *volume_by_price.entry(key).or_insert(0.0) += tick.volume;
        }

        let avg_volume_per_level = if !volume_by_price.is_empty() {
            total_volume / volume_by_price.len() as f64
        } else {
            0.0
        };

        let mut clusters = Vec::new();
        let mut current_cluster: Vec<(i64, f64)> = Vec::new();

        let mut sorted: Vec<_> = volume_by_price.into_iter().collect();
        sorted.sort_by_key(|(k, _)| *k);

        for (key, vol) in sorted {
            if vol > avg_volume_per_level * self.cluster_threshold {
                if current_cluster.is_empty()
                    || (key - current_cluster.last().unwrap().0).abs() <= 2
                {
                    current_cluster.push((key, vol));
                } else {
                    if !current_cluster.is_empty() {
                        clusters.push(self.build_cluster(&current_cluster));
                    }
                    current_cluster = vec![(key, vol)];
                }
            }
        }

        if !current_cluster.is_empty() {
            clusters.push(self.build_cluster(&current_cluster));
        }

        clusters
    }

    fn build_cluster(&self, levels: &[(i64, f64)]) -> VolumeClusterResult {
        let total_vol: f64 = levels.iter().map(|(_, v)| v).sum();
        let mut max_vol = 0.0;
        let mut vpoc = 0.0;

        let prices: Vec<f64> = levels
            .iter()
            .map(|(k, _)| *k as f64 / 10f64.powi(self.price_precision as i32))
            .collect();

        for (i, (k, v)) in levels.iter().enumerate() {
            if *v > max_vol {
                max_vol = *v;
                vpoc = *k as f64 / 10f64.powi(self.price_precision as i32);
            }
        }

        VolumeClusterResult {
            price_low: prices.iter().cloned().fold(f64::INFINITY, f64::min),
            price_high: prices.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            total_volume: total_vol,
            vpoc,
        }
    }
}

impl Default for VolumeCluster {
    fn default() -> Self {
        Self::new()
    }
}