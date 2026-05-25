// ============================================================
// ff-signal-sf1 — Vacuum Zone Detector ICT
// ============================================================

use crate::shared_types::{Candle, OrderBlock};

pub struct VacuumDetector;

impl VacuumDetector {
    pub fn new() -> Self {
        Self
    }

    pub fn detect(&self, candles: &[Candle]) -> Vec<OrderBlock> {
        let mut vacuums = Vec::new();
        if candles.len() < 20 {
            return vacuums;
        }

        let avg_volume: f64 = candles.iter().map(|c| c.volume).sum::<f64>() / candles.len() as f64;

        for i in 10..candles.len() {
            let current = &candles[i];
            let range = current.high - current.low;

            // Vacuum : bougie à range étroit + volume très faible
            if range > 0.0 && current.volume < avg_volume * 0.4 {
                vacuums.push(OrderBlock {
                    symbol: current.symbol.clone(),
                    timeframe: current.timeframe.clone(),
                    ob_type: "vacuum".to_string(),
                    high: current.high,
                    low: current.low,
                    open: current.open,
                    close: current.close,
                    timestamp: current.timestamp,
                    mitigated: false,
                    broken: false,
                });
            }
        }

        vacuums
    }
}

impl Default for VacuumDetector {
    fn default() -> Self {
        Self::new()
    }
}