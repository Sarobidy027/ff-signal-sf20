// ============================================================
// ff-signal-sf1 — Order Block Detector (CORRIGÉ)
// ============================================================

use crate::shared_types::{Candle, OrderBlock};

pub struct OrderBlockDetector {
    pub min_range_atr_ratio: f64,
    pub min_volume_ratio: f64,
    pub require_engulfing: bool,
    pub require_close_near_extreme: bool,
    max_lookback: usize,
}

impl OrderBlockDetector {
    pub fn new() -> Self {
        Self {
            min_range_atr_ratio: 1.5,
            min_volume_ratio: 1.4,
            require_engulfing: true,
            require_close_near_extreme: true,
            max_lookback: 50,
        }
    }

    pub fn detect(&self, candles: &[Candle], atr: f64, avg_volume: f64) -> Vec<OrderBlock> {
        let mut obs = Vec::new();
        if candles.len() < 5 || atr <= 0.0 {
            return obs;
        }

        let min_range = atr * self.min_range_atr_ratio;
        let min_vol = avg_volume * self.min_volume_ratio;
        let lookback = self.max_lookback.min(candles.len() - 2);

        for i in (lookback..candles.len() - 1).rev() {
            let current = &candles[i];
            let next = &candles[i + 1];
            let range = current.high - current.low;

            if range < min_range || current.volume < min_vol {
                continue;
            }

            let close_ratio = if current.close > current.open {
                (current.close - current.low) / range.max(0.0001)
            } else {
                (current.high - current.close) / range.max(0.0001)
            };

            if current.close > current.open
                && next.close > current.high
                && (!self.require_close_near_extreme || close_ratio > 0.7)
            {
                obs.push(OrderBlock {
                    symbol: current.symbol.clone(),
                    timeframe: current.timeframe.clone(),
                    ob_type: "bullish".to_string(),
                    high: current.high,
                    low: current.low,
                    open: current.open,
                    close: current.close,
                    timestamp: current.timestamp,
                    mitigated: false,
                    broken: false,
                });
            }

            if current.close < current.open
                && next.close < current.low
                && (!self.require_close_near_extreme || close_ratio > 0.7)
            {
                obs.push(OrderBlock {
                    symbol: current.symbol.clone(),
                    timeframe: current.timeframe.clone(),
                    ob_type: "bearish".to_string(),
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

        obs
    }
}

impl Default for OrderBlockDetector {
    fn default() -> Self {
        Self::new()
    }
}