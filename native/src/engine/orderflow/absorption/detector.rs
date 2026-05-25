// ============================================================
// ff-signal-sf1 — Absorption Detector (Order Book based)
// ============================================================

use crate::shared_types::{Candle, OrderBook, Tick};

pub struct AbsorptionDetector {
    volume_threshold: f64,
    stability_threshold: f64,
}

impl AbsorptionDetector {
    pub fn new() -> Self {
        Self {
            volume_threshold: 2.0,
            stability_threshold: 0.1,
        }
    }

    /// Détecte une absorption : fort volume sur un niveau sans que le prix bouge
    pub fn detect(&self, order_book: &OrderBook, ticks: &[Tick], last_candle: &Candle) -> bool {
        // Vérifier la stabilité du prix
        let range = last_candle.high - last_candle.low;
        let avg_range = self.avg_range(ticks);

        if avg_range <= 0.0 || range > avg_range * self.stability_threshold {
            return false;
        }

        // Vérifier le volume anormal sur le bid ou ask
        let bid_volume: f64 = order_book.bids.iter().map(|b| b.volume).sum();
        let ask_volume: f64 = order_book.asks.iter().map(|a| a.volume).sum();
        let total_volume = bid_volume + ask_volume;

        total_volume > 0.0 && (bid_volume / total_volume > 0.7 || ask_volume / total_volume > 0.7)
    }

    fn avg_range(&self, ticks: &[Tick]) -> f64 {
        if ticks.len() < 2 {
            return 0.0;
        }
        let high = ticks.iter().map(|t| t.price).fold(f64::MIN, f64::max);
        let low = ticks.iter().map(|t| t.price).fold(f64::MAX, f64::min);
        high - low
    }
}

impl Default for AbsorptionDetector {
    fn default() -> Self {
        Self::new()
    }
}