// ============================================================
// ff-signal-sf1 — Order Flow Signal Builder (CORRIGÉ FINAL)
// ============================================================

use crate::shared_types::Candle;
use crate::types::{Direction, StrategyResult};

pub struct OrderFlowSignalBuilder {
    atr_multiplier_sl: f64,
    atr_multiplier_tp: f64,
}

impl OrderFlowSignalBuilder {
    pub fn new() -> Self {
        Self { atr_multiplier_sl: 0.8, atr_multiplier_tp: 3.0 }
    }

    pub fn build(
        &self,
        _symbol: &str,
        _timeframe: &str,
        direction: Direction,
        score: f64,
        tools: Vec<String>,
        candles: &[Candle],
        nearest_support: Option<f64>,
        nearest_resistance: Option<f64>,
    ) -> StrategyResult {
        let last = match candles.last() {
            Some(c) => c,
            None => return StrategyResult::new("OrderFlow"),
        };

        let atr = self.calculate_atr(candles);
        let entry_price = last.close;

        let stop_loss = match direction {
            Direction::Long => {
                if let Some(support) = nearest_support { support - atr * 0.1 }
                else { entry_price - atr * self.atr_multiplier_sl }
            }
            Direction::Short => {
                if let Some(resistance) = nearest_resistance { resistance + atr * 0.1 }
                else { entry_price + atr * self.atr_multiplier_sl }
            }
            Direction::Neutral => entry_price,
        };

        let take_profit = match direction {
            Direction::Long => {
                if let Some(resistance) = nearest_resistance { resistance }
                else { entry_price + atr * self.atr_multiplier_tp }
            }
            Direction::Short => {
                if let Some(support) = nearest_support { support }
                else { entry_price - atr * self.atr_multiplier_tp }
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
            strategy_name: "OrderFlow".to_string(),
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

impl Default for OrderFlowSignalBuilder {
    fn default() -> Self { Self::new() }
}