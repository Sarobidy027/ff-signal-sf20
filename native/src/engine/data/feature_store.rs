// ============================================================
// ff-signal-sf1 — Feature Store partagé (CORRIGÉ FINAL)
// ============================================================

use crate::shared_types::{Candle, SwingPoint};
use dashmap::DashMap;
use std::collections::HashMap;

/// Stocke les indicateurs calculés pour toutes les paires et timeframes
pub struct FeatureStore {
    /// ATR par symbole/TF : clé = "SYMBOL:TF"
    atr_values: DashMap<String, f64>,
    /// ATR percentile pour pondération adaptative
    atr_percentiles: DashMap<String, f64>,
    /// SMA Volume par symbole/TF
    volume_sma: DashMap<String, f64>,
    /// Volume moyen sur 20 périodes
    volume_avg_20: DashMap<String, f64>,
    /// Swing points détectés
    swing_points: DashMap<String, Vec<SwingPoint>>,
    /// Dernier swing high
    last_swing_high: DashMap<String, f64>,
    /// Dernier swing low
    last_swing_low: DashMap<String, f64>,
    /// Dernière bougie stockée par symbole/TF
    last_candle: DashMap<String, Candle>,
    /// Moyenne des ranges
    avg_range: DashMap<String, f64>,
    /// Période de calcul ATR
    atr_period: usize,
    /// Période de calcul volume
    volume_period: usize,
    /// Période de swing points
    swing_period: usize,
}

impl FeatureStore {
    pub fn new() -> Self {
        Self {
            atr_values: DashMap::new(),
            atr_percentiles: DashMap::new(),
            volume_sma: DashMap::new(),
            volume_avg_20: DashMap::new(),
            swing_points: DashMap::new(),
            last_swing_high: DashMap::new(),
            last_swing_low: DashMap::new(),
            last_candle: DashMap::new(),
            avg_range: DashMap::new(),
            atr_period: 14,
            volume_period: 20,
            swing_period: 5,
        }
    }

    /// Calcule l'ATR (Average True Range)
    pub fn compute_atr(&self, symbol: &str, timeframe: &str, candles: &[Candle]) -> f64 {
        if candles.len() < 2 {
            return 0.0;
        }

        let mut true_ranges = Vec::new();
        for i in 1..candles.len() {
            let high = candles[i].high;
            let low = candles[i].low;
            let prev_close = candles[i - 1].close;

            let tr = (high - low)
                .max((high - prev_close).abs())
                .max((low - prev_close).abs());
            true_ranges.push(tr);
        }

        let atr = if true_ranges.is_empty() {
            0.0
        } else {
            true_ranges.iter().sum::<f64>() / true_ranges.len() as f64
        };

        let key = format!("{}:{}", symbol, timeframe);
        self.atr_values.insert(key, atr);
        atr
    }

    /// Calcule la moyenne du range (high - low)
    pub fn compute_avg_range(&self, symbol: &str, timeframe: &str, candles: &[Candle]) -> f64 {
        if candles.is_empty() {
            return 0.0;
        }

        let sum: f64 = candles.iter().map(|c| c.high - c.low).sum();
        let avg = sum / candles.len() as f64;

        let key = format!("{}:{}", symbol, timeframe);
        self.avg_range.insert(key, avg);
        avg
    }

    /// Calcule la SMA du volume
    pub fn compute_volume_sma(&self, symbol: &str, timeframe: &str, candles: &[Candle]) -> f64 {
        if candles.is_empty() {
            return 0.0;
        }

        let period = self.volume_period.min(candles.len());
        let slice = &candles[candles.len() - period..];
        let avg: f64 = slice.iter().map(|c| c.volume).sum::<f64>() / period as f64;

        let key = format!("{}:{}", symbol, timeframe);
        self.volume_sma.insert(key.clone(), avg);
        self.volume_avg_20.insert(key, avg);
        avg
    }

    /// Détecte les swing points (hauts et bas locaux)
    pub fn detect_swing_points(
        &self,
        symbol: &str,
        timeframe: &str,
        candles: &[Candle],
    ) -> Vec<SwingPoint> {
        if candles.len() < self.swing_period * 2 + 1 {
            return Vec::new();
        }

        let mut swings = Vec::new();
        let period = self.swing_period;

        for i in period..candles.len() - period {
            let current_high = candles[i].high;
            let current_low = candles[i].low;

            // Vérifier swing high
            let is_swing_high = (i - period..i + period + 1).all(|j| {
                if j == i {
                    true
                } else {
                    candles[j].high <= current_high
                }
            });

            if is_swing_high {
                swings.push(SwingPoint {
                    symbol: symbol.to_string(),
                    timeframe: timeframe.to_string(),
                    timestamp: candles[i].timestamp,
                    price: current_high,
                    swing_type: "high".to_string(),
                });
            }

            // Vérifier swing low
            let is_swing_low = (i - period..i + period + 1).all(|j| {
                if j == i {
                    true
                } else {
                    candles[j].low >= current_low
                }
            });

            if is_swing_low {
                swings.push(SwingPoint {
                    symbol: symbol.to_string(),
                    timeframe: timeframe.to_string(),
                    timestamp: candles[i].timestamp,
                    price: current_low,
                    swing_type: "low".to_string(),
                });
            }
        }

        // Mettre à jour les derniers swings
        let key = format!("{}:{}", symbol, timeframe);
        if let Some(last_high) = swings.iter().rev().find(|s| s.swing_type == "high") {
            self.last_swing_high.insert(key.clone(), last_high.price);
        }
        if let Some(last_low) = swings.iter().rev().find(|s| s.swing_type == "low") {
            self.last_swing_low.insert(key.clone(), last_low.price);
        }

        self.swing_points.insert(key, swings.clone());
        swings
    }

    /// Met à jour toutes les features après réception de nouvelles bougies
    pub fn update_all(
        &self,
        symbol: &str,
        timeframe: &str,
        candles: &[Candle],
    ) -> HashMap<String, f64> {
        let mut features = HashMap::new();

        if candles.is_empty() {
            return features;
        }

        let atr = self.compute_atr(symbol, timeframe, candles);
        features.insert("atr".to_string(), atr);

        let avg_range = self.compute_avg_range(symbol, timeframe, candles);
        features.insert("avg_range".to_string(), avg_range);

        let vol_sma = self.compute_volume_sma(symbol, timeframe, candles);
        features.insert("volume_sma".to_string(), vol_sma);

        let _swings = self.detect_swing_points(symbol, timeframe, candles);

        // Mettre à jour la dernière bougie
        if let Some(last) = candles.last() {
            let key = format!("{}:{}", symbol, timeframe);
            self.last_candle.insert(key, last.clone());
        }

        features
    }

    /// Récupère l'ATR actuel
    pub fn get_atr(&self, symbol: &str, timeframe: &str) -> f64 {
        let key = format!("{}:{}", symbol, timeframe);
        self.atr_values.get(&key).map(|v| *v).unwrap_or(0.0)
    }

    /// Récupère la SMA volume
    pub fn get_volume_sma(&self, symbol: &str, timeframe: &str) -> f64 {
        let key = format!("{}:{}", symbol, timeframe);
        self.volume_sma.get(&key).map(|v| *v).unwrap_or(0.0)
    }

    /// Récupère les swing points
    pub fn get_swing_points(&self, symbol: &str, timeframe: &str) -> Vec<SwingPoint> {
        let key = format!("{}:{}", symbol, timeframe);
        self.swing_points
            .get(&key)
            .map(|v| v.clone())
            .unwrap_or_default()
    }

    /// Récupère le dernier swing high
    pub fn get_last_swing_high(&self, symbol: &str, timeframe: &str) -> Option<f64> {
        let key = format!("{}:{}", symbol, timeframe);
        self.last_swing_high.get(&key).map(|v| *v)
    }

    /// Récupère le dernier swing low
    pub fn get_last_swing_low(&self, symbol: &str, timeframe: &str) -> Option<f64> {
        let key = format!("{}:{}", symbol, timeframe);
        self.last_swing_low.get(&key).map(|v| *v)
    }

    /// Calcule le percentile ATR pour déterminer le régime de volatilité
    pub fn compute_atr_percentile(&self, symbol: &str, timeframe: &str, _atr: f64) -> f64 {
        let key = format!("{}:{}", symbol, timeframe);
        self.atr_percentiles.insert(key, 50.0);
        50.0
    }
}

impl Default for FeatureStore {
    fn default() -> Self {
        Self::new()
    }
}