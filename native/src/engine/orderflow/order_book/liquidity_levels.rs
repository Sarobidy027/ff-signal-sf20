// ============================================================
// ff-signal-sf1 — Liquidity Levels Detector (CORRIGÉ FINAL)
// ============================================================

use crate::shared_types::{OrderBook, OrderBookLevel};

pub struct LiquidityLevels {
    cluster_tolerance: f64,
}

impl LiquidityLevels {
    pub fn new() -> Self {
        Self {
            cluster_tolerance: 0.0001,
        }
    }

    /// Détecte les niveaux de liquidité significatifs
    pub fn detect(&self, order_book: &OrderBook) -> Vec<f64> {
        let mut levels = Vec::new();

        let bid_clusters = self.cluster_levels(&order_book.bids);
        let ask_clusters = self.cluster_levels(&order_book.asks);

        for cluster in bid_clusters {
            if cluster > 100.0 {
                levels.push(cluster);
            }
        }
        for cluster in ask_clusters {
            if cluster > 100.0 {
                levels.push(cluster);
            }
        }

        levels.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        levels.dedup_by(|a, b| (*a - *b).abs() < self.cluster_tolerance);
        levels
    }

    /// Regroupe les niveaux proches en clusters de volume
    fn cluster_levels(&self, levels: &[OrderBookLevel]) -> Vec<f64> {
        if levels.is_empty() {
            return Vec::new();
        }

        let mut sorted: Vec<&OrderBookLevel> = levels.iter().collect();
        sorted.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap_or(std::cmp::Ordering::Equal));

        let mut clusters = Vec::new();
        let mut current_cluster_vol = 0.0;
        let mut current_cluster_price = sorted[0].price;

        for level in &sorted {
            if (level.price - current_cluster_price).abs() < self.cluster_tolerance * 10.0 {
                current_cluster_vol += level.volume;
            } else {
                if current_cluster_vol > 0.0 {
                    clusters.push(current_cluster_price);
                }
                current_cluster_vol = level.volume;
                current_cluster_price = level.price;
            }
        }

        if current_cluster_vol > 0.0 {
            clusters.push(current_cluster_price);
        }

        clusters
    }

    /// Trouve le niveau de liquidité le plus proche du prix donné
    pub fn nearest_level(&self, price: f64, levels: &[f64]) -> Option<f64> {
        levels
            .iter()
            .min_by(|a, b| {
                (*a - price)
                    .abs()
                    .partial_cmp(&(*b - price).abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .copied()
    }
}

impl Default for LiquidityLevels {
    fn default() -> Self {
        Self::new()
    }
}