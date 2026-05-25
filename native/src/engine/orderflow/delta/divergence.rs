// ============================================================
// ff-signal-sf1 — Delta Divergence Detector
// ============================================================

use crate::shared_types::{Candle, Tick};

pub struct DeltaDivergence {
    lookback: usize,
}

impl DeltaDivergence {
    pub fn new() -> Self {
        Self { lookback: 10 }
    }

    /// Détecte une divergence delta/prix
    /// Retourne true si le prix monte mais le delta baisse (faiblesse haussière)
    /// ou si le prix baisse mais le delta monte (force haussière)
    pub fn detect(&self, ticks: &[Tick], candles: &[Candle]) -> bool {
        if ticks.len() < self.lookback || candles.len() < self.lookback {
            return false;
        }

        let recent_ticks = &ticks[ticks.len() - self.lookback..];
        let recent_candles = &candles[candles.len() - self.lookback..];

        let delta = self.compute_delta(recent_ticks);
        let price_change = self.price_direction(recent_candles);

        // Divergence baissière : prix monte, delta négatif
        if price_change > 0.0 && delta < 0.0 {
            return true;
        }
        // Divergence haussière : prix baisse, delta positif
        if price_change < 0.0 && delta > 0.0 {
            return true;
        }

        false
    }

    fn compute_delta(&self, ticks: &[Tick]) -> f64 {
        let mut delta = 0.0;
        for tick in ticks {
            match tick.direction {
                Some(1) => delta += tick.volume,
                Some(2) => delta -= tick.volume,
                _ => {}
            }
        }
        delta
    }

    fn price_direction(&self, candles: &[Candle]) -> f64 {
        if candles.len() < 2 {
            return 0.0;
        }
        let first = &candles[0];
        let last = candles.last().unwrap();
        last.close - first.close
    }
}

impl Default for DeltaDivergence {
    fn default() -> Self {
        Self::new()
    }
}