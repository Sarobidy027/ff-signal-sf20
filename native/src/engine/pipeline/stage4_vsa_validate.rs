// ============================================================
// ff-signal-sf1 — Pipeline Stage 4 : Validation VSA (enrichie)
// ============================================================

use crate::engine::vsa::analyzer::VsaAnalyzer;
use crate::shared_types::Candle;
use crate::types::{MarketContext, StrategyResult};
use std::sync::Arc;

pub struct Stage4VsaValidate {
    analyzer: Arc<VsaAnalyzer>,
}

impl Stage4VsaValidate {
    pub fn new(analyzer: Arc<VsaAnalyzer>) -> Self {
        Self { analyzer }
    }

    /// Analyse un symbole/timeframe avec VSA en passant les swings
    pub fn analyze(
        &self,
        symbol: &str,
        timeframe: &str,
        candles: &[Candle],
        context: &MarketContext,
        nearest_swing_low: Option<f64>,
        nearest_swing_high: Option<f64>,
    ) -> Option<StrategyResult> {
        if candles.len() < 20 {
            return None;
        }

        self.analyzer.analyze_enhanced(
            symbol,
            timeframe,
            candles,
            context,
            nearest_swing_low,
            nearest_swing_high,
        )
    }
}