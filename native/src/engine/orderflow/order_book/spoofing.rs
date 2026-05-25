// ============================================================
// ff-signal-sf1 — Spoofing Detector (CORRIGÉ FINAL)
// ============================================================

use crate::shared_types::{OrderBook, OrderBookLevel};

pub struct SpoofingDetector {
    volume_ratio_threshold: f64,
}

impl SpoofingDetector {
    pub fn new() -> Self {
        Self {
            volume_ratio_threshold: 5.0,
        }
    }

    /// Détecte des ordres spoofing : un niveau avec un volume anormalement élevé
    pub fn detect(&self, order_book: &OrderBook) -> bool {
        self.detect_on_side(&order_book.bids) || self.detect_on_side(&order_book.asks)
    }

    fn detect_on_side(&self, levels: &[OrderBookLevel]) -> bool {
        if levels.len() < 3 {
            return false;
        }

        let avg_volume: f64 = levels.iter().map(|l| l.volume).sum::<f64>() / levels.len() as f64;

        if avg_volume <= 0.0 {
            return false;
        }

        for level in levels {
            if level.volume > avg_volume * self.volume_ratio_threshold {
                return true;
            }
        }

        false
    }

    /// Détecte un spoofing par comparaison temporelle
    pub fn detect_temporal(&self, current: &OrderBook, previous: &OrderBook) -> bool {
        let current_max_bid = current.bids.iter().map(|b| b.volume).fold(0.0f64, f64::max);
        let prev_max_bid = previous.bids.iter().map(|b| b.volume).fold(0.0f64, f64::max);

        if prev_max_bid > 0.0 {
            let change = (current_max_bid - prev_max_bid).abs() / prev_max_bid;
            if change > 0.5 {
                return true;
            }
        }

        let current_max_ask = current.asks.iter().map(|a| a.volume).fold(0.0f64, f64::max);
        let prev_max_ask = previous.asks.iter().map(|a| a.volume).fold(0.0f64, f64::max);

        if prev_max_ask > 0.0 {
            let change = (current_max_ask - prev_max_ask).abs() / prev_max_ask;
            if change > 0.5 {
                return true;
            }
        }

        false
    }
}

impl Default for SpoofingDetector {
    fn default() -> Self {
        Self::new()
    }
}