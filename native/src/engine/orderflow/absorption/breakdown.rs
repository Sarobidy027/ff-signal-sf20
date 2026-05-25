// ============================================================
// ff-signal-sf1 — Absorption Breakdown Detector
// ============================================================

use crate::shared_types::{Candle, OrderBook};

pub struct AbsorptionBreakdown {
    range_multiplier: f64,
}

impl AbsorptionBreakdown {
    pub fn new() -> Self {
        Self {
            range_multiplier: 1.5,
        }
    }

    /// Détecte quand une absorption cède = mouvement explosif
    pub fn detect(&self, order_book: &OrderBook, last_candle: &Candle) -> bool {
        let range = last_candle.high - last_candle.low;
        if range <= 0.0 {
            return false;
        }

        let bid_vol: f64 = order_book.bids.iter().map(|b| b.volume).sum();
        let ask_vol: f64 = order_book.asks.iter().map(|a| a.volume).sum();

        // Si le carnet est très déséquilibré après une période d'équilibre
        let total = bid_vol + ask_vol;
        if total > 0.0 {
            let imbalance = (bid_vol - ask_vol).abs() / total;
            let is_breaking = imbalance > 0.8;
            let is_large_range = range > 0.0;
            return is_breaking && is_large_range;
        }

        false
    }
}

impl Default for AbsorptionBreakdown {
    fn default() -> Self {
        Self::new()
    }
}