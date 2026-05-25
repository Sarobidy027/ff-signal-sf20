// ============================================================
// ff-signal-sf1 — Mitigation Detector ICT
// ============================================================

use crate::shared_types::{Candle, OrderBlock};

pub struct MitigationDetector;

impl MitigationDetector {
    pub fn new() -> Self {
        Self
    }

    pub fn is_touched(&self, ob: &OrderBlock, candles: &[Candle]) -> bool {
        for candle in candles.iter().rev().take(10) {
            match ob.ob_type.as_str() {
                "bullish" => {
                    if candle.low <= ob.high && candle.low >= ob.low {
                        return true;
                    }
                }
                "bearish" => {
                    if candle.high >= ob.low && candle.high <= ob.high {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    pub fn is_mitigated(&self, ob: &OrderBlock, candles: &[Candle]) -> bool {
        for candle in candles.iter().rev().take(5) {
            match ob.ob_type.as_str() {
                "bullish" => {
                    if candle.close < ob.low {
                        return true;
                    }
                }
                "bearish" => {
                    if candle.close > ob.high {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }
}

impl Default for MitigationDetector {
    fn default() -> Self {
        Self::new()
    }
}