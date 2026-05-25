// ============================================================
// ff-signal-sf1 — Liquidity Pools Detector
// ============================================================

use crate::shared_types::Candle;

pub struct LiquidityPoolsDetector {
    lookback: usize,
}

impl LiquidityPoolsDetector {
    pub fn new() -> Self {
        Self { lookback: 20 }
    }

    pub fn detect(&self, candles: &[Candle]) -> Vec<f64> {
        let mut pools = Vec::new();
        if candles.len() < self.lookback {
            return pools;
        }
        let start = candles.len() - self.lookback;
        let recent = &candles[start..];
        let highest = recent.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let lowest = recent.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        pools.push(highest);
        pools.push(lowest);
        pools
    }
}

impl Default for LiquidityPoolsDetector {
    fn default() -> Self {
        Self::new()
    }
}