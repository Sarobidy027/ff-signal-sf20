// ============================================================
// ff-signal-sf1 — FVG Detector (CORRIGÉ)
// ============================================================

use crate::shared_types::{Candle, FairValueGap};

pub struct FVGDetector {
    pub min_gap_atr_ratio: f64,
    pub min_volume_ratio: f64,
    pub require_continuation: bool,
    pub require_opposite_wick: bool,
}

impl FVGDetector {
    pub fn new() -> Self {
        Self {
            min_gap_atr_ratio: 0.35,
            min_volume_ratio: 1.3,
            require_continuation: true,
            require_opposite_wick: true,
        }
    }

    pub fn detect(&self, candles: &[Candle], atr: f64, avg_volume: f64) -> Vec<FairValueGap> {
        let mut fvgs = Vec::new();
        if candles.len() < 3 || atr <= 0.0 || avg_volume <= 0.0 {
            return fvgs;
        }

        let min_gap = atr * self.min_gap_atr_ratio;
        let min_vol = avg_volume * self.min_volume_ratio;

        for i in 2..candles.len() {
            let b1 = &candles[i - 2];
            let b2 = &candles[i - 1];
            let b3 = &candles[i];

            let gap_size_bullish = b3.low - b1.high;
            let gap_size_bearish = b1.low - b3.high;

            if gap_size_bullish >= min_gap
                && b2.volume >= min_vol
                && (!self.require_continuation || (b3.close > b3.open && b3.close > b1.high))
                && (!self.require_opposite_wick || (b2.low - b2.open.min(b2.close)).abs() < (b2.high - b2.low) * 0.2)
            {
                fvgs.push(FairValueGap {
                    symbol: b1.symbol.clone(),
                    timeframe: b1.timeframe.clone(),
                    fvg_type: "bullish".to_string(),
                    top: b3.low,
                    bottom: b1.high,
                    timestamp: b2.timestamp,
                    filled: false,
                });
            }

            if gap_size_bearish >= min_gap
                && b2.volume >= min_vol
                && (!self.require_continuation || (b3.close < b3.open && b3.close < b1.low))
                && (!self.require_opposite_wick || (b2.open.max(b2.close) - b2.high).abs() < (b2.high - b2.low) * 0.2)
            {
                fvgs.push(FairValueGap {
                    symbol: b1.symbol.clone(),
                    timeframe: b1.timeframe.clone(),
                    fvg_type: "bearish".to_string(),
                    top: b1.low,
                    bottom: b3.high,
                    timestamp: b2.timestamp,
                    filled: false,
                });
            }
        }

        fvgs
    }
}

impl Default for FVGDetector {
    fn default() -> Self {
        Self::new()
    }
}