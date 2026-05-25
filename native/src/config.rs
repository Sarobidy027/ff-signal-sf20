// ============================================================
// ff-signal-sf1 — Chargement de la configuration partagée
// ============================================================

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Configuration complète du système
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub project: ProjectConfig,
    pub symbols: SymbolsConfig,
    pub timeframes: TimeframesConfig,
    pub providers: ProvidersConfig,
    pub mapping: MappingConfig,
    pub timeframe_mapping: HashMap<String, HashMap<String, String>>,
    pub strategies: StrategiesConfig,
    pub hybrid: HybridConfig,
    pub redis: RedisConfig,
    pub trading: TradingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolsConfig {
    pub forex: Vec<String>,
    pub metals: Vec<String>,
    pub crypto: Vec<String>,
}

impl SymbolsConfig {
    pub fn all(&self) -> Vec<String> {
        let mut all = Vec::new();
        all.extend(self.forex.clone());
        all.extend(self.metals.clone());
        all.extend(self.crypto.clone());
        all
    }

    pub fn count(&self) -> usize {
        self.forex.len() + self.metals.len() + self.crypto.len()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeframesConfig {
    pub all: Vec<String>,
    pub scalping: Vec<String>,
    pub daytrading: Vec<String>,
    pub swing: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvidersConfig {
    pub forex: AssetProviders,
    pub metals: AssetProviders,
    pub crypto: AssetProviders,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetProviders {
    pub primary: ProviderConfig,
    pub secondary: ProviderConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    pub ws_url: String,
    pub api_url: String,
    pub key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MappingConfig {
    pub itick: HashMap<String, String>,
    pub fcs_api: HashMap<String, String>,
    pub binance: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategiesConfig {
    pub ict: StrategyConfig,
    pub vsa: StrategyConfig,
    pub orderflow: StrategyConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyConfig {
    pub enabled: bool,
    pub confidence_threshold: f64,
    pub min_risk_reward: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridConfig {
    pub weekday_validation: u8,
    pub weekend_validation: u8,
    pub min_risk_reward: f64,
    pub adaptive_weights: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisConfig {
    pub mode: String,
    pub host: String,
    pub port: u16,
    pub password: String,
    pub db: u8,
    pub key_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingConfig {
    pub killzone_timezone: String,
    pub default_capital: f64,
    pub max_risk_percent: f64,
}

/// Charge la configuration depuis un fichier JSON
pub fn load_config<P: AsRef<Path>>(path: P) -> anyhow::Result<Config> {
    let content = fs::read_to_string(path)?;
    let config: Config = serde_json::from_str(&content)?;
    Ok(config)
}

/// Charge la configuration depuis une chaîne JSON
pub fn load_config_from_str(json: &str) -> anyhow::Result<Config> {
    let config: Config = serde_json::from_str(json)?;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_config() {
        let json = r#"
        {
            "project": { "name": "test", "version": "1.0" },
            "symbols": {
                "forex": ["EUR/USD"],
                "metals": ["XAU/USD"],
                "crypto": ["BTC/USDT"]
            },
            "timeframes": {
                "all": ["1m", "5m"],
                "scalping": ["1m"],
                "daytrading": ["5m"],
                "swing": []
            },
            "providers": {},
            "mapping": { "itick": {}, "fcs_api": {}, "binance": {} },
            "timeframe_mapping": {},
            "strategies": {},
            "hybrid": { "weekday_validation": 2, "weekend_validation": 1, "min_risk_reward": 2.0, "adaptive_weights": true },
            "redis": { "mode": "local", "host": "localhost", "port": 6379, "password": "", "db": 0, "key_prefix": "test" },
            "trading": { "killzone_timezone": "UTC", "default_capital": 10000.0, "max_risk_percent": 2.0 }
        }
        "#;
        let config = load_config_from_str(json).unwrap();
        assert_eq!(config.symbols.all().len(), 3);
        assert_eq!(config.symbols.count(), 3);
    }
}