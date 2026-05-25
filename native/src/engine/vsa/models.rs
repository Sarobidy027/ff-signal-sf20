// ============================================================
// ff-signal-sf1 — VSA Models
// ============================================================

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VsaBar {
    pub symbol: String,
    pub timeframe: String,
    pub timestamp: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub spread: f64,
    pub bar_type: VsaBarType,
    pub volume_ratio: f64,
    pub effort_result: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VsaBarType {
    StoppingVolume,
    ClimaxBuy,
    ClimaxSell,
    NoDemand,
    NoSupply,
    Upthrust,
    ReverseUpthrust,
    Normal,
    WideSpread,
    NarrowSpread,
    Absorption,
}

impl VsaBarType {
    pub fn as_str(&self) -> &'static str {
        match self {
            VsaBarType::StoppingVolume => "stopping_volume",
            VsaBarType::ClimaxBuy => "climax_buy",
            VsaBarType::ClimaxSell => "climax_sell",
            VsaBarType::NoDemand => "no_demand",
            VsaBarType::NoSupply => "no_supply",
            VsaBarType::Upthrust => "upthrust",
            VsaBarType::ReverseUpthrust => "reverse_upthrust",
            VsaBarType::Normal => "normal",
            VsaBarType::WideSpread => "wide_spread",
            VsaBarType::NarrowSpread => "narrow_spread",
            VsaBarType::Absorption => "absorption",
        }
    }
}