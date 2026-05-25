// ============================================================
// ff-signal-sf1 — Inverse FVG Detector (CORRIGÉ FINAL)
// ============================================================

use crate::shared_types::{Candle, FairValueGap};

pub struct InverseFVGDetector;

impl InverseFVGDetector {
    pub fn new() -> Self {
        Self
    }

    pub fn detect(&self, candles: &[Candle]) -> Vec<FairValueGap> {
        let mut ifvgs = Vec::new();
        if candles.len() < 4 {
            return ifvgs;
        }
        for i in 3..candles.len() {
            let _b0 = &candles[i - 3];
            let b1 = &candles[i - 2];
            let b2 = &candles[i - 1];
            let b3 = &candles[i];

            if b1.low > b2.high && b3.close > b1.low {
                ifvgs.push(FairValueGap {
                    symbol: b1.symbol.clone(),
                    timeframe: b1.timeframe.clone(),
                    fvg_type: "ifvg_bullish".to_string(),
                    top: b1.low,
                    bottom: b2.high,
                    timestamp: b3.timestamp,
                    filled: true,
                });
            }

            if b1.high < b2.low && b3.close < b1.high {
                ifvgs.push(FairValueGap {
                    symbol: b1.symbol.clone(),
                    timeframe: b1.timeframe.clone(),
                    fvg_type: "ifvg_bearish".to_string(),
                    top: b2.low,
                    bottom: b1.high,
                    timestamp: b3.timestamp,
                    filled: true,
                });
            }
        }
        ifvgs
    }
}

impl Default for InverseFVGDetector {
    fn default() -> Self {
        Self::new()
    }
}