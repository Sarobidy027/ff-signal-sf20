// ============================================================
// ff-signal-sf1 — Order Flow Models
// ============================================================

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaData {
    pub symbol: String,
    pub timestamp: i64,
    pub buy_volume: f64,
    pub sell_volume: f64,
    pub net_delta: f64,
    pub cumulative_delta: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FootprintLevel {
    pub price: f64,
    pub buy_volume: f64,
    pub sell_volume: f64,
    pub total_volume: f64,
    pub delta: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbsorptionZone {
    pub price: f64,
    pub volume_absorbed: f64,
    pub duration_seconds: f64,
    pub broken: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeCluster {
    pub price_low: f64,
    pub price_high: f64,
    pub total_volume: f64,
    pub vpoc: f64,
}