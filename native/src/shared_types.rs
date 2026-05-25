// ============================================================
// ff-signal-sf1 — Types partagés entre Rust et TypeScript
// ============================================================

use napi_derive::napi;
use serde::{Deserialize, Serialize};

/// Représente une bougie OHLCV normalisée
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candle {
    pub symbol: String,
    pub timeframe: String,
    pub timestamp: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub bid: Option<f64>,
    pub ask: Option<f64>,
    pub tick_count: Option<i64>,
}

/// Représente un tick brut d'un provider
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tick {
    pub symbol: String,
    pub provider: String,
    pub timestamp: i64,
    pub price: f64,
    pub volume: f64,
    pub direction: Option<i8>,
    pub bid: Option<f64>,
    pub ask: Option<f64>,
}

/// Représente un niveau du carnet d'ordres
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookLevel {
    pub price: f64,
    pub volume: f64,
}

/// Représente le carnet d'ordres
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBook {
    pub symbol: String,
    pub timestamp: i64,
    pub bids: Vec<OrderBookLevel>,
    pub asks: Vec<OrderBookLevel>,
}

/// Représente un signal de trading complet
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    pub id: String,
    pub symbol: String,
    pub direction: String,
    pub entry_price: f64,
    pub stop_loss: f64,
    pub take_profit: f64,
    pub risk_reward_ratio: f64,
    pub score: f64,
    pub confidence: String,
    pub strategies_aligned: Vec<String>,
    pub tools_triggered: Vec<String>,
    pub timeframe: String,
    pub timestamp: i64,
    pub expires_at: i64,
    pub tag: String,
    pub metadata: Option<String>,
}

/// Représente un point de swing (haut ou bas)
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwingPoint {
    pub symbol: String,
    pub timeframe: String,
    pub timestamp: i64,
    pub price: f64,
    pub swing_type: String,
}

/// Représente un Order Block
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBlock {
    pub symbol: String,
    pub timeframe: String,
    pub ob_type: String,
    pub high: f64,
    pub low: f64,
    pub open: f64,
    pub close: f64,
    pub timestamp: i64,
    pub mitigated: bool,
    pub broken: bool,
}

/// Représente un Fair Value Gap
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FairValueGap {
    pub symbol: String,
    pub timeframe: String,
    pub fvg_type: String,
    pub top: f64,
    pub bottom: f64,
    pub timestamp: i64,
    pub filled: bool,
}

/// Représente le delta cumulatif pour l'Order Flow
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaData {
    pub symbol: String,
    pub timeframe: String,
    pub timestamp: i64,
    pub cumulative_delta: f64,
    pub buy_volume: f64,
    pub sell_volume: f64,
    pub net_delta: f64,
    pub delta_divergence: bool,
}

/// Statistiques de performance
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceStats {
    pub total_signals: i64,
    pub high_confidence_signals: i64,
    pub confirmed_signals: i64,
    pub standard_signals: i64,
    pub weekend_signals: i64,
    pub signals_per_minute: f64,
    pub avg_score: f64,
    pub avg_risk_reward: f64,
    pub uptime_seconds: f64,
}