// ============================================================
// ff-signal-sf1 — Bar Builder (CORRIGÉ FINAL)
// ============================================================

use crate::shared_types::{Candle, Tick};
use dashmap::DashMap;

/// Construit et maintient les bougies pour tous les symboles et timeframes
pub struct BarBuilder {
    active_bars: DashMap<String, Candle>,
    completed_bars: DashMap<String, Vec<Candle>>,
    timeframes: Vec<(String, i64)>,
    max_history: usize,
}

impl BarBuilder {
    pub fn new() -> Self {
        let timeframes = vec![
            ("1m".to_string(), 1),
            ("5m".to_string(), 5),
            ("15m".to_string(), 15),
            ("30m".to_string(), 30),
            ("1h".to_string(), 60),
            ("2h".to_string(), 120),
            ("4h".to_string(), 240),
            ("1d".to_string(), 1440),
        ];

        Self {
            active_bars: DashMap::new(),
            completed_bars: DashMap::new(),
            timeframes,
            max_history: 500,
        }
    }

    fn bar_start_timestamp(&self, timestamp_ms: i64, period_minutes: i64) -> i64 {
        let period_ms = period_minutes * 60 * 1000;
        (timestamp_ms / period_ms) * period_ms
    }

    pub fn process_tick(&self, tick: &Tick) -> Vec<Candle> {
        let mut completed = Vec::new();

        for (tf_name, tf_minutes) in &self.timeframes {
            let bar_key = format!("{}:{}", tick.symbol, tf_name);
            let bar_start = self.bar_start_timestamp(tick.timestamp, *tf_minutes);

            if let Some(mut active) = self.active_bars.get_mut(&bar_key) {
                if active.timestamp < bar_start {
                    let closed = active.clone();
                    self.store_completed(&bar_key, closed.clone());
                    completed.push(closed);

                    let new_bar = Candle {
                        symbol: tick.symbol.clone(),
                        timeframe: tf_name.clone(),
                        timestamp: bar_start,
                        open: tick.price,
                        high: tick.price,
                        low: tick.price,
                        close: tick.price,
                        volume: tick.volume,
                        bid: tick.bid,
                        ask: tick.ask,
                        tick_count: Some(1),
                    };
                    *active = new_bar;
                } else {
                    active.high = active.high.max(tick.price);
                    active.low = active.low.min(tick.price);
                    active.close = tick.price;
                    active.volume += tick.volume;
                    active.bid = tick.bid.or(active.bid);
                    active.ask = tick.ask.or(active.ask);
                    *active.tick_count.get_or_insert(0) += 1;
                }
            } else {
                let bar = Candle {
                    symbol: tick.symbol.clone(),
                    timeframe: tf_name.clone(),
                    timestamp: bar_start,
                    open: tick.price,
                    high: tick.price,
                    low: tick.price,
                    close: tick.price,
                    volume: tick.volume,
                    bid: tick.bid,
                    ask: tick.ask,
                    tick_count: Some(1),
                };
                self.active_bars.insert(bar_key, bar);
            }
        }

        completed
    }

    pub fn process_candle(&self, candle: &Candle) -> Vec<Candle> {
        let mut completed = Vec::new();
        let bar_key = format!("{}:{}", candle.symbol, candle.timeframe);

        if let Some((_, active)) = self.active_bars.remove(&bar_key) {
            if active.timestamp < candle.timestamp {
                self.store_completed(&bar_key, active.clone());
                completed.push(active);
            }
        }

        self.store_completed(&bar_key, candle.clone());
        completed.push(candle.clone());

        let new_active = Candle {
            symbol: candle.symbol.clone(),
            timeframe: candle.timeframe.clone(),
            timestamp: candle.timestamp,
            open: candle.close,
            high: candle.close,
            low: candle.close,
            close: candle.close,
            volume: 0.0,
            bid: candle.bid,
            ask: candle.ask,
            tick_count: Some(0),
        };
        self.active_bars.insert(bar_key, new_active);

        completed
    }

    fn store_completed(&self, key: &str, candle: Candle) {
        let mut bars = self.completed_bars.entry(key.to_string()).or_insert_with(Vec::new);
        bars.push(candle);
        if bars.len() > self.max_history {
            bars.remove(0);
        }
    }

    pub fn get_history(&self, symbol: &str, timeframe: &str) -> Vec<Candle> {
        let key = format!("{}:{}", symbol, timeframe);
        self.completed_bars.get(&key).map(|bars| bars.clone()).unwrap_or_default()
    }

    pub fn get_active(&self, symbol: &str, timeframe: &str) -> Option<Candle> {
        let key = format!("{}:{}", symbol, timeframe);
        self.active_bars.get(&key).map(|bar| bar.clone())
    }

    pub fn get_recent_bars(&self, symbol: &str, timeframe: &str, n: usize) -> Vec<Candle> {
        let key = format!("{}:{}", symbol, timeframe);
        let mut bars = self.completed_bars.get(&key).map(|b| b.clone()).unwrap_or_default();
        if let Some(active) = self.active_bars.get(&key) {
            bars.push(active.clone());
        }
        let start = if bars.len() > n { bars.len() - n } else { 0 };
        bars[start..].to_vec()
    }

    pub fn clear(&self) {
        self.active_bars.clear();
        self.completed_bars.clear();
    }
}

impl Default for BarBuilder {
    fn default() -> Self {
        Self::new()
    }
}