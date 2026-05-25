// ============================================================
// ff-signal-sf1 — ICT Signal Builder (optimisé) — CORRIGÉ
// ============================================================

use crate::shared_types::{Candle, FairValueGap, OrderBlock};
use crate::types::{Direction, StrategyResult};

pub struct IctSignalBuilder {
    atr_multiplier_sl_fallback: f64,
    atr_multiplier_tp_fallback: f64,
}

impl IctSignalBuilder {
    pub fn new() -> Self {
        Self {
            atr_multiplier_sl_fallback: 0.8,
            atr_multiplier_tp_fallback: 3.5,
        }
    }

    pub fn build(
        &self,
        _symbol: &str,
        _timeframe: &str,
        direction: Direction,
        score: f64,
        tools: Vec<String>,
        candles: &[Candle],
        nearest_ob: Option<&OrderBlock>,
        nearest_fvg: Option<&FairValueGap>,
        next_swing: Option<f64>,
        prev_swing: Option<f64>,
    ) -> StrategyResult {
        let last = match candles.last() {
            Some(c) => c,
            None => return StrategyResult::new("ICT"),
        };

        let atr = self.calculate_atr(candles);
        let entry_price = last.close;

        let stop_loss = match direction {
            Direction::Long => {
                let mut sl = f64::MAX;
                if let Some(ob) = nearest_ob { sl = sl.min(ob.low - atr * 0.15); }
                if let Some(fvg) = nearest_fvg { sl = sl.min(fvg.bottom - atr * 0.15); }
                if let Some(swing) = prev_swing { sl = sl.min(swing - atr * 0.1); }
                if sl == f64::MAX { sl = entry_price - atr * self.atr_multiplier_sl_fallback; }
                sl
            }
            Direction::Short => {
                let mut sl = f64::MIN;
                if let Some(ob) = nearest_ob { sl = sl.max(ob.high + atr * 0.15); }
                if let Some(fvg) = nearest_fvg { sl = sl.max(fvg.top + atr * 0.15); }
                if let Some(swing) = prev_swing { sl = sl.max(swing + atr * 0.1); }
                if sl == f64::MIN { sl = entry_price + atr * self.atr_multiplier_sl_fallback; }
                sl
            }
            Direction::Neutral => entry_price,
        };

        let take_profit = match direction {
            Direction::Long => {
                if let Some(swing) = next_swing { swing }
                else { entry_price + atr * self.atr_multiplier_tp_fallback }
            }
            Direction::Short => {
                if let Some(swing) = next_swing { swing }
                else { entry_price - atr * self.atr_multiplier_tp_fallback }
            }
            Direction::Neutral => entry_price,
        };

        let (stop_loss, take_profit) = match direction {
            Direction::Long => {
                if stop_loss >= entry_price { (entry_price - atr * 0.5, take_profit) }
                else if take_profit <= entry_price { (stop_loss, entry_price + atr * 2.0) }
                else { (stop_loss, take_profit) }
            }
            Direction::Short => {
                if stop_loss <= entry_price { (entry_price + atr * 0.5, take_profit) }
                else if take_profit >= entry_price { (stop_loss, entry_price - atr * 2.0) }
                else { (stop_loss, take_profit) }
            }
            Direction::Neutral => (entry_price, entry_price),
        };

        let risk = (entry_price - stop_loss).abs();
        let reward = (take_profit - entry_price).abs();
        let rr_ratio = if risk > 0.0 { reward / risk } else { 0.0 };

        StrategyResult {
            strategy_name: "ICT".to_string(),
            direction,
            score,
            tools_triggered: tools,
            entry_price,
            stop_loss,
            take_profit,
            risk_reward_ratio: rr_ratio,
            is_valid: score >= 75.0 && rr_ratio >= 2.0,
        }
    }

    fn calculate_atr(&self, candles: &[Candle]) -> f64 {
        if candles.len() < 2 { return 0.0; }
        let period = 14.min(candles.len() - 1);
        let start = candles.len() - period - 1;
        let mut tr_sum = 0.0;
        for i in start + 1..candles.len() {
            let tr = (candles[i].high - candles[i].low)
                .max((candles[i].high - candles[i - 1].close).abs())
                .max((candles[i].low - candles[i - 1].close).abs());
            tr_sum += tr;
        }
        tr_sum / period as f64
    }
}

impl Default for IctSignalBuilder {
    fn default() -> Self { Self::new() }
}