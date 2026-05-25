// ============================================================
// ff-signal-sf1 — Normaliseur de données multi-providers
// ============================================================

use crate::shared_types::{Candle, OrderBook, OrderBookLevel, Tick};
use crate::types::ProviderType;
use serde_json::Value;
use std::collections::HashMap;

/// Normalise les données brutes des providers vers un format interne unique
pub struct DataNormalizer {
    /// Cache de mapping des symboles par provider
    symbol_map: HashMap<ProviderType, HashMap<String, String>>,
}

impl DataNormalizer {
    pub fn new() -> Self {
        let mut symbol_map = HashMap::new();

        // Mapping iTick (format "EURUSD" → "EUR/USD")
        let mut itick_map = HashMap::new();
        let itick_pairs = vec![
            ("EURUSD", "EUR/USD"), ("USDJPY", "USD/JPY"), ("GBPUSD", "GBP/USD"),
            ("USDCHF", "USD/CHF"), ("AUDUSD", "AUD/USD"), ("USDCAD", "USD/CAD"),
            ("NZDUSD", "NZD/USD"), ("EURGBP", "EUR/GBP"), ("EURJPY", "EUR/JPY"),
            ("GBPJPY", "GBP/JPY"), ("EURCHF", "EUR/CHF"), ("AUDJPY", "AUD/JPY"),
            ("GBPCHF", "GBP/CHF"), ("XAUUSD", "XAU/USD"),
        ];
        for (raw, normalized) in itick_pairs {
            itick_map.insert(raw.to_string(), normalized.to_string());
        }
        symbol_map.insert(ProviderType::ITick, itick_map);

        // Mapping FCS API (format "FX:EURUSD" → "EUR/USD")
        let mut fcs_map = HashMap::new();
        let fcs_pairs = vec![
            ("FX:EURUSD", "EUR/USD"), ("FX:USDJPY", "USD/JPY"), ("FX:GBPUSD", "GBP/USD"),
            ("FX:USDCHF", "USD/CHF"), ("FX:AUDUSD", "AUD/USD"), ("FX:USDCAD", "USD/CAD"),
            ("FX:NZDUSD", "NZD/USD"), ("FX:EURGBP", "EUR/GBP"), ("FX:EURJPY", "EUR/JPY"),
            ("FX:GBPJPY", "GBP/JPY"), ("FX:EURCHF", "EUR/CHF"), ("FX:AUDJPY", "AUD/JPY"),
            ("FX:GBPCHF", "GBP/CHF"), ("FX:XAUUSD", "XAU/USD"),
            ("BINANCE:BTCUSDT", "BTC/USDT"), ("BINANCE:ETHUSDT", "ETH/USDT"),
            ("BINANCE:BNBUSDT", "BNB/USDT"), ("BINANCE:XRPUSDT", "XRP/USDT"),
            ("BINANCE:SOLUSDT", "SOL/USDT"), ("BINANCE:ADAUSDT", "ADA/USDT"),
        ];
        for (raw, normalized) in fcs_pairs {
            fcs_map.insert(raw.to_string(), normalized.to_string());
        }
        symbol_map.insert(ProviderType::FcsApi, fcs_map);

        // Mapping Binance (format "btcusdt" → "BTC/USDT")
        let mut binance_map = HashMap::new();
        let binance_pairs = vec![
            ("btcusdt", "BTC/USDT"), ("ethusdt", "ETH/USDT"), ("bnbusdt", "BNB/USDT"),
            ("xrpusdt", "XRP/USDT"), ("solusdt", "SOL/USDT"), ("adausdt", "ADA/USDT"),
        ];
        for (raw, normalized) in binance_pairs {
            binance_map.insert(raw.to_string(), normalized.to_string());
        }
        symbol_map.insert(ProviderType::Binance, binance_map);

        Self { symbol_map }
    }

    /// Normalise un symbole brut vers le format standard "XXX/YYY"
    pub fn normalize_symbol(&self, provider: ProviderType, raw_symbol: &str) -> String {
        self.symbol_map
            .get(&provider)
            .and_then(|map| map.get(raw_symbol))
            .cloned()
            .unwrap_or_else(|| raw_symbol.to_string())
    }

    /// Convertit un symbole standard vers le format du provider
    pub fn to_provider_symbol(&self, provider: ProviderType, standard: &str) -> String {
        self.symbol_map
            .get(&provider)
            .and_then(|map| {
                map.iter()
                    .find(|(_, v)| *v == standard)
                    .map(|(k, _)| k.clone())
            })
            .unwrap_or_else(|| standard.replace("/", "").to_lowercase())
    }

    /// Normalise un tick iTick
    pub fn normalize_itick_tick(&self, raw: &Value) -> Option<Tick> {
        let raw_symbol = raw.get("s")?.as_str()?;
        let symbol = self.normalize_symbol(ProviderType::ITick, raw_symbol);

        Some(Tick {
            symbol,
            provider: "itick".to_string(),
            timestamp: raw.get("t").and_then(|v| v.as_i64()).unwrap_or(0),
            price: raw.get("ld").and_then(|v| v.as_f64()).unwrap_or(0.0),
            volume: raw.get("v").and_then(|v| v.as_f64()).unwrap_or(0.0),
            direction: raw.get("d").and_then(|v| v.as_i64()).map(|d| d as i8),
            bid: raw.get("b").and_then(|v| v.as_f64()),
            ask: raw.get("a").and_then(|v| v.as_f64()),
        })
    }

    /// Normalise une bougie FCS API
    pub fn normalize_fcs_candle(
        &self,
        raw_symbol: &str,
        timeframe: &str,
        prices: &Value,
    ) -> Option<Candle> {
        let symbol = self.normalize_symbol(ProviderType::FcsApi, raw_symbol);

        Some(Candle {
            symbol,
            timeframe: timeframe.to_string(),
            timestamp: prices.get("t").and_then(|v| v.as_i64()).unwrap_or(0),
            open: prices.get("o").and_then(|v| v.as_f64()).unwrap_or(0.0),
            high: prices.get("h").and_then(|v| v.as_f64()).unwrap_or(0.0),
            low: prices.get("l").and_then(|v| v.as_f64()).unwrap_or(0.0),
            close: prices.get("c").and_then(|v| v.as_f64()).unwrap_or(0.0),
            volume: prices.get("v").and_then(|v| v.as_f64()).unwrap_or(0.0),
            bid: None,
            ask: None,
            tick_count: None,
        })
    }

    /// Normalise une bougie Binance (kline)
    pub fn normalize_binance_kline(
        &self,
        raw_symbol: &str,
        timeframe: &str,
        kline: &Value,
    ) -> Option<Candle> {
        let symbol = self.normalize_symbol(ProviderType::Binance, raw_symbol);

        Some(Candle {
            symbol,
            timeframe: timeframe.to_string(),
            timestamp: kline.get(0).and_then(|v| v.as_i64()).unwrap_or(0),
            open: kline.get(1).and_then(|v| v.as_str())?.parse::<f64>().ok()?,
            high: kline.get(2).and_then(|v| v.as_str())?.parse::<f64>().ok()?,
            low: kline.get(3).and_then(|v| v.as_str())?.parse::<f64>().ok()?,
            close: kline.get(4).and_then(|v| v.as_str())?.parse::<f64>().ok()?,
            volume: kline.get(5).and_then(|v| v.as_str())?.parse::<f64>().ok()?,
            bid: None,
            ask: None,
            tick_count: Some(kline.get(8).and_then(|v| v.as_i64()).unwrap_or(0)),
        })
    }

    /// Normalise le carnet d'ordres Binance
    pub fn normalize_binance_depth(
        &self,
        raw_symbol: &str,
        bids: &Value,
        asks: &Value,
    ) -> Option<OrderBook> {
        let symbol = self.normalize_symbol(ProviderType::Binance, raw_symbol);

        let parse_levels = |arr: &Value| -> Vec<OrderBookLevel> {
            arr.as_array()
                .map(|levels| {
                    levels
                        .iter()
                        .filter_map(|level| {
                            let price = level.get(0)?.as_str()?.parse::<f64>().ok()?;
                            let volume = level.get(1)?.as_str()?.parse::<f64>().ok()?;
                            Some(OrderBookLevel { price, volume })
                        })
                        .collect()
                })
                .unwrap_or_default()
        };

        Some(OrderBook {
            symbol,
            timestamp: chrono::Utc::now().timestamp_millis(),
            bids: parse_levels(bids),
            asks: parse_levels(asks),
        })
    }

    /// Normalise un tick Binance (trade)
    pub fn normalize_binance_trade(&self, raw_symbol: &str, trade: &Value) -> Option<Tick> {
        let symbol = self.normalize_symbol(ProviderType::Binance, raw_symbol);
        let is_buyer_maker = trade.get("m").and_then(|v| v.as_bool()).unwrap_or(false);

        Some(Tick {
            symbol,
            provider: "binance".to_string(),
            timestamp: trade.get("T").and_then(|v| v.as_i64()).unwrap_or(0),
            price: trade.get("p").and_then(|v| v.as_str())?.parse::<f64>().ok()?,
            volume: trade.get("q").and_then(|v| v.as_str())?.parse::<f64>().ok()?,
            direction: Some(if is_buyer_maker { 1i8 } else { 2i8 }),
            bid: None,
            ask: None,
        })
    }
}

impl Default for DataNormalizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_itick_symbol() {
        let normalizer = DataNormalizer::new();
        let result = normalizer.normalize_symbol(ProviderType::ITick, "EURUSD");
        assert_eq!(result, "EUR/USD");
    }

    #[test]
    fn test_normalize_fcs_symbol() {
        let normalizer = DataNormalizer::new();
        let result = normalizer.normalize_symbol(ProviderType::FcsApi, "FX:EURUSD");
        assert_eq!(result, "EUR/USD");
    }

    #[test]
    fn test_normalize_binance_symbol() {
        let normalizer = DataNormalizer::new();
        let result = normalizer.normalize_symbol(ProviderType::Binance, "btcusdt");
        assert_eq!(result, "BTC/USDT");
    }

    #[test]
    fn test_to_provider_symbol() {
        let normalizer = DataNormalizer::new();
        let result = normalizer.to_provider_symbol(ProviderType::Binance, "BTC/USDT");
        assert_eq!(result, "btcusdt");
    }
}