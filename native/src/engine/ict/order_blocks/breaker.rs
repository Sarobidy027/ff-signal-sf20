// ============================================================
// ff-signal-sf1 — Breaker Block Detector (CORRIGÉ)
// ============================================================

use crate::shared_types::{Candle, OrderBlock};

pub struct BreakerBlockDetector {
    pub require_confirmation_candle: bool,
}

impl BreakerBlockDetector {
    pub fn new() -> Self {
        Self { require_confirmation_candle: true }
    }

    pub fn detect(&self, candles: &[Candle], obs: &[OrderBlock]) -> Vec<OrderBlock> {
        let mut breakers = Vec::new();
        if candles.len() < 4 {
            return breakers;
        }

        for ob in obs {
            for i in 2..candles.len() {
                let prev2 = &candles[i - 2];
                let prev = &candles[i - 1];
                let curr = &candles[i];

                match ob.ob_type.as_str() {
                    "bullish" => {
                        if prev.close < ob.low && curr.close < ob.low
                            && prev2.close >= ob.low && curr.volume > prev.volume
                        {
                            let mut breaker = ob.clone();
                            breaker.ob_type = "breaker_bearish".to_string();
                            breaker.broken = true;
                            breakers.push(breaker);
                        }
                    }
                    "bearish" => {
                        if prev.close > ob.high && curr.close > ob.high
                            && prev2.close <= ob.high && curr.volume > prev.volume
                        {
                            let mut breaker = ob.clone();
                            breaker.ob_type = "breaker_bullish".to_string();
                            breaker.broken = true;
                            breakers.push(breaker);
                        }
                    }
                    _ => {}
                }
            }
        }

        breakers
    }
}

impl Default for BreakerBlockDetector {
    fn default() -> Self {
        Self::new()
    }
}