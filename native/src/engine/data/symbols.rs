// ============================================================
// ff-signal-sf1 — Gestionnaire de symboles
// ============================================================

use crate::types::{AssetClass, ProviderType, SymbolConfig};
use std::collections::HashMap;

/// Gère les 20 paires et leur mapping vers les providers
pub struct SymbolManager {
    symbols: Vec<SymbolConfig>,
    by_name: HashMap<String, SymbolConfig>,
}

impl SymbolManager {
    /// Crée un nouveau gestionnaire avec les 20 paires configurées
    pub fn new() -> Self {
        let forex_pairs = vec![
            "EUR/USD", "USD/JPY", "GBP/USD", "USD/CHF", "AUD/USD",
            "USD/CAD", "NZD/USD", "EUR/GBP", "EUR/JPY", "GBP/JPY",
            "EUR/CHF", "AUD/JPY", "GBP/CHF",
        ];
        let metal_pairs = vec!["XAU/USD"];
        let crypto_pairs = vec![
            "BTC/USDT", "ETH/USDT", "BNB/USDT", "XRP/USDT", "SOL/USDT", "ADA/USDT",
        ];

        let mut symbols = Vec::new();
        let mut by_name = HashMap::new();

        // Forex → iTick (primaire) + FCS API (secondaire)
        for pair in &forex_pairs {
            let config = SymbolConfig {
                symbol: pair.to_string(),
                asset_class: AssetClass::Forex,
                primary_provider: ProviderType::ITick,
                secondary_provider: ProviderType::FcsApi,
                provider_symbols: {
                    let mut map = HashMap::new();
                    map.insert(ProviderType::ITick, pair.replace("/", ""));
                    map.insert(ProviderType::FcsApi, format!("FX:{}", pair.replace("/", "")));
                    map
                },
            };
            by_name.insert(pair.to_string(), config.clone());
            symbols.push(config);
        }

        // Métaux → iTick (primaire) + FCS API (secondaire)
        for pair in &metal_pairs {
            let config = SymbolConfig {
                symbol: pair.to_string(),
                asset_class: AssetClass::Metal,
                primary_provider: ProviderType::ITick,
                secondary_provider: ProviderType::FcsApi,
                provider_symbols: {
                    let mut map = HashMap::new();
                    map.insert(ProviderType::ITick, pair.replace("/", ""));
                    map.insert(ProviderType::FcsApi, format!("FX:{}", pair.replace("/", "")));
                    map
                },
            };
            by_name.insert(pair.to_string(), config.clone());
            symbols.push(config);
        }

        // Crypto → Binance (primaire) + FCS API (secondaire)
        for pair in &crypto_pairs {
            let config = SymbolConfig {
                symbol: pair.to_string(),
                asset_class: AssetClass::Crypto,
                primary_provider: ProviderType::Binance,
                secondary_provider: ProviderType::FcsApi,
                provider_symbols: {
                    let mut map = HashMap::new();
                    map.insert(
                        ProviderType::Binance,
                        pair.replace("/", "").to_lowercase(),
                    );
                    map.insert(
                        ProviderType::FcsApi,
                        format!("BINANCE:{}", pair.replace("/", "").to_uppercase()),
                    );
                    map
                },
            };
            by_name.insert(pair.to_string(), config.clone());
            symbols.push(config);
        }

        Self { symbols, by_name }
    }

    /// Retourne tous les symboles
    pub fn all(&self) -> &[SymbolConfig] {
        &self.symbols
    }

    /// Retourne un symbole par son nom
    pub fn get(&self, name: &str) -> Option<&SymbolConfig> {
        self.by_name.get(name)
    }

    /// Retourne les symboles par classe d'actif
    pub fn by_asset_class(&self, class: AssetClass) -> Vec<&SymbolConfig> {
        self.symbols.iter().filter(|s| s.asset_class == class).collect()
    }

    /// Retourne les symboles forex + métaux (14)
    pub fn forex_and_metals(&self) -> Vec<&SymbolConfig> {
        self.symbols
            .iter()
            .filter(|s| s.asset_class == AssetClass::Forex || s.asset_class == AssetClass::Metal)
            .collect()
    }

    /// Retourne les symboles crypto (6)
    pub fn crypto(&self) -> Vec<&SymbolConfig> {
        self.symbols
            .iter()
            .filter(|s| s.asset_class == AssetClass::Crypto)
            .collect()
    }

    /// Nombre total de symboles
    pub fn count(&self) -> usize {
        self.symbols.len()
    }

    /// Vérifie si c'est un week-end (crypto uniquement)
    pub fn is_weekend_symbol(&self, name: &str) -> bool {
        if let Some(config) = self.by_name.get(name) {
            config.asset_class == AssetClass::Crypto
        } else {
            false
        }
    }
}

impl Default for SymbolManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_symbol_count() {
        let manager = SymbolManager::new();
        assert_eq!(manager.count(), 20);
    }

    #[test]
    fn test_forex_count() {
        let manager = SymbolManager::new();
        assert_eq!(manager.forex_and_metals().len(), 14);
    }

    #[test]
    fn test_crypto_count() {
        let manager = SymbolManager::new();
        assert_eq!(manager.crypto().len(), 6);
    }

    #[test]
    fn test_provider_mapping() {
        let manager = SymbolManager::new();
        let eur_usd = manager.get("EUR/USD").unwrap();
        assert_eq!(eur_usd.primary_provider, ProviderType::ITick);
        assert_eq!(eur_usd.secondary_provider, ProviderType::FcsApi);
        assert_eq!(
            eur_usd.provider_symbols.get(&ProviderType::ITick).unwrap(),
            "EURUSD"
        );
    }
}