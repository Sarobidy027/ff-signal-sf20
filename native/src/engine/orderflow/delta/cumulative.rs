// ============================================================
// ff-signal-sf1 — Cumulative Delta Calculator
// ============================================================

use crate::shared_types::Tick;

pub struct CumulativeDelta {
    reset_on_new_session: bool,
}

impl CumulativeDelta {
    pub fn new() -> Self {
        Self {
            reset_on_new_session: true,
        }
    }

    /// Calcule le delta cumulatif à partir des ticks
    pub fn compute(&self, ticks: &[Tick]) -> f64 {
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

    /// Détermine la direction en fonction du delta
    pub fn direction(&self, delta: f64) -> String {
        if delta > 0.0 {
            "Bullish".to_string()
        } else if delta < 0.0 {
            "Bearish".to_string()
        } else {
            "Neutral".to_string()
        }
    }

    /// Calcule le delta normalisé (ratio buy/sell)
    pub fn normalized(&self, ticks: &[Tick]) -> f64 {
        let mut buy_vol = 0.0;
        let mut sell_vol = 0.0;
        for tick in ticks {
            match tick.direction {
                Some(1) => buy_vol += tick.volume,
                Some(2) => sell_vol += tick.volume,
                _ => {}
            }
        }
        let total = buy_vol + sell_vol;
        if total > 0.0 {
            (buy_vol - sell_vol) / total
        } else {
            0.0
        }
    }

    /// Détecte un pic de delta (fort déséquilibre soudain)
    pub fn delta_spike(&self, ticks: &[Tick], threshold: f64) -> bool {
        if ticks.len() < 10 {
            return false;
        }
        let recent = &ticks[ticks.len() - 5..];
        let recent_delta: f64 = recent.iter().map(|t| {
            match t.direction {
                Some(1) => t.volume,
                Some(2) => -t.volume,
                _ => 0.0,
            }
        }).sum();
        recent_delta.abs() > threshold
    }
}

impl Default for CumulativeDelta {
    fn default() -> Self {
        Self::new()
    }
}