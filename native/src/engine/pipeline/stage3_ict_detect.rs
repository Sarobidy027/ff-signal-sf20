// ============================================================
// ff-signal-sf1 — Pipeline Stage 3 : Détection ICT (enrichie)
// ============================================================

use crate::engine::ict::analyzer::IctAnalyzer;
use crate::shared_types::Candle;
use crate::types::{MarketContext, StrategyResult};
use std::sync::Arc;

pub struct Stage3IctDetect {
    analyzer: Arc<IctAnalyzer>,
}

impl Stage3IctDetect {
    pub fn new(analyzer: Arc<IctAnalyzer>) -> Self {
        Self { analyzer }
    }

    /// Analyse un symbole/timeframe avec ICT en passant ATR et volume moyen
    pub fn analyze(
        &self,
        symbol: &str,
        timeframe: &str,
        candles: &[Candle],
        context: &MarketContext,
        atr: f64,
        avg_volume: f64,
    ) -> Option<StrategyResult> {
        if candles.len() < 20 {
            return None;
        }
        if atr <= 0.0 || avg_volume <= 0.0 {
            return None;
        }

        self.analyzer.analyze_enhanced(symbol, timeframe, candles, context, atr, avg_volume)
    }
}