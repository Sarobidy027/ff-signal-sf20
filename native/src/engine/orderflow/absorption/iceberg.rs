// ============================================================
// ff-signal-sf1 — Iceberg Order Detector
// ============================================================

use crate::shared_types::OrderBook;

pub struct IcebergDetector {
    refresh_threshold: f64,
}

impl IcebergDetector {
    pub fn new() -> Self {
        Self {
            refresh_threshold: 0.3,
        }
    }

    /// Détecte des ordres icebergs : un niveau qui se rafraîchit anormalement
    pub fn detect(&self, order_book: &OrderBook) -> bool {
        if order_book.bids.is_empty() && order_book.asks.is_empty() {
            return false;
        }

        // Vérifier si un niveau a un volume disproportionné
        let max_bid = order_book.bids.iter().map(|b| b.volume).fold(0.0f64, f64::max);
        let avg_bid: f64 = if !order_book.bids.is_empty() {
            order_book.bids.iter().map(|b| b.volume).sum::<f64>() / order_book.bids.len() as f64
        } else {
            0.0
        };

        let max_ask = order_book.asks.iter().map(|a| a.volume).fold(0.0f64, f64::max);
        let avg_ask: f64 = if !order_book.asks.is_empty() {
            order_book.asks.iter().map(|a| a.volume).sum::<f64>() / order_book.asks.len() as f64
        } else {
            0.0
        };

        (avg_bid > 0.0 && max_bid > avg_bid * 3.0)
            || (avg_ask > 0.0 && max_ask > avg_ask * 3.0)
    }
}

impl Default for IcebergDetector {
    fn default() -> Self {
        Self::new()
    }
}