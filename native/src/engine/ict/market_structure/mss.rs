// ============================================================
// ff-signal-sf1 — MSS Detector (CORRIGÉ)
// ============================================================

use crate::shared_types::Candle;

pub struct MarketStructureShift {
    lookback: usize,
    pub min_volume_ratio: f64,
}

impl MarketStructureShift {
    pub fn new() -> Self {
        Self {
            lookback: 10,
            min_volume_ratio: 1.3,
        }
    }

    pub fn detect(&self, candles: &[Candle], avg_volume: f64) -> Option<(String, f64)> {
        if candles.len() < self.lookback + 2 || avg_volume <= 0.0 {
            return None;
        }

        let recent = &candles[candles.len() - self.lookback..];
        let highest = recent.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let lowest = recent.iter().map(|c| c.low).fold(f64::MAX, f64::min);

        let last = candles.last().unwrap();
        let prev = &candles[candles.len() - 2];
        let min_vol = avg_volume * self.min_volume_ratio;

        if last.low < lowest
            && last.close > prev.close
            && last.close > lowest
            && last.volume >= min_vol
            && last.close > last.open
        {
            return Some(("MSS_bullish".to_string(), last.close));
        }

        if last.high > highest
            && last.close < prev.close
            && last.close < highest
            && last.volume >= min_vol
            && last.close < last.open
        {
            return Some(("MSS_bearish".to_string(), last.close));
        }

        None
    }
}

impl Default for MarketStructureShift {
    fn default() -> Self {
        Self::new()
    }
}