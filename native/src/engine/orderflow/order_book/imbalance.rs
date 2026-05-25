// ============================================================
// ff-signal-sf1 — Order Book Imbalance Detector (CORRIGÉ FINAL)
// ============================================================

use crate::shared_types::OrderBook;

pub struct OrderBookImbalance {
    threshold: f64,
}

impl OrderBookImbalance {
    pub fn new() -> Self {
        Self { threshold: 0.6 }
    }

    /// Détecte un déséquilibre bid/ask dans le carnet d'ordres
    pub fn detect(&self, order_book: &OrderBook) -> (bool, String) {
        let bid_volume: f64 = order_book.bids.iter().map(|b| b.volume).sum();
        let ask_volume: f64 = order_book.asks.iter().map(|a| a.volume).sum();
        let total = bid_volume + ask_volume;

        if total <= 0.0 {
            return (false, "Balanced".to_string());
        }

        let bid_ratio = bid_volume / total;

        if bid_ratio > self.threshold {
            (true, "Bid_Heavy".to_string())
        } else if bid_ratio < 1.0 - self.threshold {
            (true, "Ask_Heavy".to_string())
        } else {
            (false, "Balanced".to_string())
        }
    }

    /// Calcule le ratio bid/ask pour les N premiers niveaux
    pub fn top_levels_imbalance(&self, order_book: &OrderBook, levels: usize) -> f64 {
        let bid_vol: f64 = order_book.bids.iter().take(levels).map(|b| b.volume).sum();
        let ask_vol: f64 = order_book.asks.iter().take(levels).map(|a| a.volume).sum();
        let total = bid_vol + ask_vol;

        if total > 0.0 {
            bid_vol / total
        } else {
            0.5
        }
    }

    /// Détecte un changement rapide du déséquilibre
    pub fn rapid_shift(&self, current: &OrderBook, previous: &OrderBook) -> bool {
        let curr_ratio = self.top_levels_imbalance(current, 5);
        let prev_ratio = self.top_levels_imbalance(previous, 5);

        (curr_ratio - prev_ratio).abs() > 0.3
    }
}

impl Default for OrderBookImbalance {
    fn default() -> Self {
        Self::new()
    }
}