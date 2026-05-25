// ============================================================
// ff-signal-sf1 — Types internes du moteur (CORRIGÉ FINAL)
// ============================================================

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::Hash;

/// Direction d'un trade ou signal
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Direction {
    Long,
    Short,
    Neutral,
}

impl Direction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Direction::Long => "LONG",
            Direction::Short => "SHORT",
            Direction::Neutral => "NEUTRAL",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "LONG" | "BUY" | "UP" => Direction::Long,
            "SHORT" | "SELL" | "DOWN" => Direction::Short,
            _ => Direction::Neutral,
        }
    }
}

/// Type de signal selon le niveau de confirmation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SignalConfidence {
    Premium,
    Confirmed,
    Standard,
    Weekend,
}

impl SignalConfidence {
    pub fn as_tag(&self) -> &'static str {
        match self {
            SignalConfidence::Premium => "3of3",
            SignalConfidence::Confirmed => "2of3",
            SignalConfidence::Standard => "1of3",
            SignalConfidence::Weekend => "weekend",
        }
    }

    pub fn from_validations(valid: u8, is_weekend: bool) -> Self {
        if is_weekend {
            SignalConfidence::Weekend
        } else {
            match valid {
                3 => SignalConfidence::Premium,
                2 => SignalConfidence::Confirmed,
                _ => SignalConfidence::Standard,
            }
        }
    }
}

/// Classe d'actif
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AssetClass {
    Forex,
    Metal,
    Crypto,
}

impl AssetClass {
    pub fn from_symbol(symbol: &str) -> Self {
        if symbol.contains("USD") && !symbol.contains("USDT") {
            if symbol == "XAU/USD" {
                AssetClass::Metal
            } else {
                AssetClass::Forex
            }
        } else {
            AssetClass::Crypto
        }
    }
}

/// Type de provider
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProviderType {
    ITick,
    Binance,
    FcsApi,
}

impl ProviderType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProviderType::ITick => "itick",
            ProviderType::Binance => "binance",
            ProviderType::FcsApi => "fcs_api",
        }
    }
}

/// Type d'outil ICT
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IctTool {
    OrderBlock,
    BreakerBlock,
    FairValueGap,
    InversionFVG,
    LiquidityPool,
    StopHunt,
    BOS,
    CHoCH,
    MSS,
    SwingPoint,
    Killzone,
    FibOTE,
    PremiumDiscount,
    TurtleSoup,
    SMRegister,
    MultiTFAlignment,
}

/// Type d'outil VSA
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VsaTool {
    StoppingVolume,
    ClimaxVolume,
    NoDemand,
    NoSupply,
    Upthrust,
    ReverseUpthrust,
    Absorption,
    EffortResult,
    NarrowSpread,
    WideSpread,
}

/// Type d'outil Order Flow
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrderFlowTool {
    CumulativeDelta,
    DeltaDivergence,
    DeltaExhaustion,
    AbsorptionDetection,
    AbsorptionBreakdown,
    Iceberg,
    FootprintProfile,
    POC,
    VolumeCluster,
    OrderBookImbalance,
    LiquidityLevel,
    Spoofing,
}

/// Configuration d'un symbole
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolConfig {
    pub symbol: String,
    pub asset_class: AssetClass,
    pub primary_provider: ProviderType,
    pub secondary_provider: ProviderType,
    pub provider_symbols: HashMap<ProviderType, String>,
}

/// Résultat d'analyse d'une stratégie
#[derive(Debug, Clone)]
pub struct StrategyResult {
    pub strategy_name: String,
    pub direction: Direction,
    pub score: f64,
    pub tools_triggered: Vec<String>,
    pub entry_price: f64,
    pub stop_loss: f64,
    pub take_profit: f64,
    pub risk_reward_ratio: f64,
    pub is_valid: bool,
}

impl StrategyResult {
    pub fn new(strategy_name: &str) -> Self {
        Self {
            strategy_name: strategy_name.to_string(),
            direction: Direction::Neutral,
            score: 0.0,
            tools_triggered: Vec::new(),
            entry_price: 0.0,
            stop_loss: 0.0,
            take_profit: 0.0,
            risk_reward_ratio: 0.0,
            is_valid: false,
        }
    }
}

/// Contexte de marché pour la pondération adaptative
#[derive(Debug, Clone)]
pub struct MarketContext {
    pub symbol: String,
    pub timeframe: String,
    pub atr: f64,
    pub atr_percentile: f64,
    pub volume_ratio: f64,
    pub volatility_regime: VolatilityRegime,
    pub trend_strength: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolatilityRegime {
    Low,
    Normal,
    High,
}

impl MarketContext {
    pub fn new() -> Self {
        Self {
            symbol: String::new(),
            timeframe: String::new(),
            atr: 0.0,
            atr_percentile: 50.0,
            volume_ratio: 1.0,
            volatility_regime: VolatilityRegime::Normal,
            trend_strength: 0.0,
        }
    }

    pub fn determine_weights(&self) -> (f64, f64, f64) {
        match self.volatility_regime {
            VolatilityRegime::Low => (0.40, 0.25, 0.35),
            VolatilityRegime::Normal => (0.33, 0.34, 0.33),
            VolatilityRegime::High => (0.25, 0.45, 0.30),
        }
    }
}