// ============================================================
// ff-signal-sf1 — Rejection Block Detector ICT
// ============================================================

use crate::shared_types::{Candle, OrderBlock};

pub struct RejectionBlockDetector {
    wick_threshold: f64,
}

impl RejectionBlockDetector {
    pub fn new() -> Self {
        Self {
            wick_threshold: 0.6,
        }
    }

    pub fn detect(&self, candles: &[Candle]) -> Vec<OrderBlock> {
        let mut rejections = Vec::new();
        if candles.len() < 3 {
            return rejections;
        }

        for i in 2..candles.len() {
            let current = &candles[i];
            let body = (current.open - current.close).abs();
            let total_range = current.high - current.low;

            if total_range <= 0.0 {
                continue;
            }

            let upper_wick = current.high - current.open.max(current.close);
            let lower_wick = current.open.min(current.close) - current.low;

            // Rejection haussier : longue mèche basse, petit corps, clôture haute
            if lower_wick > total_range * self.wick_threshold
                && body < total_range * 0.3
                && current.close > current.open
            {
                rejections.push(OrderBlock {
                    symbol: current.symbol.clone(),
                    timeframe: current.timeframe.clone(),
                    ob_type: "rejection_bullish".to_string(),
                    high: current.high,
                    low: current.low,
                    open: current.open,
                    close: current.close,
                    timestamp: current.timestamp,
                    mitigated: false,
                    broken: false,
                });
            }

            // Rejection baissier : longue mèche haute, petit corps, clôture basse
            if upper_wick > total_range * self.wick_threshold
                && body < total_range * 0.3
                && current.close < current.open
            {
                rejections.push(OrderBlock {
                    symbol: current.symbol.clone(),
                    timeframe: current.timeframe.clone(),
                    ob_type: "rejection_bearish".to_string(),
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

        rejections
    }
}

impl Default for RejectionBlockDetector {
    fn default() -> Self {
        Self::new()
    }
}