// ============================================================
// ff-signal-sf1 — Pipeline Stage 5 : Confirmation Order Flow (enrichie)
// ============================================================

use crate::engine::orderflow::analyzer::OrderFlowAnalyzer;
use crate::shared_types::{Candle, OrderBook, Tick};
use crate::types::{MarketContext, StrategyResult};
use std::sync::Arc;

pub struct Stage5OrderFlowConfirm {
    analyzer: Arc<OrderFlowAnalyzer>,
}

impl Stage5OrderFlowConfirm {
    pub fn new(analyzer: Arc<OrderFlowAnalyzer>) -> Self {
        Self { analyzer }
    }

    /// Analyse avec l'Order Flow (carnet d'ordres + delta + niveaux)
    pub fn analyze(
        &self,
        symbol: &str,
        timeframe: &str,
        candles: &[Candle],
        ticks: &[Tick],
        order_book: Option<&OrderBook>,
        context: &MarketContext,
        nearest_support: Option<f64>,
        nearest_resistance: Option<f64>,
    ) -> Option<StrategyResult> {
        if candles.len() < 10 {
            return None;
        }

        self.analyzer.analyze_enhanced(
            symbol,
            timeframe,
            candles,
            ticks,
            order_book,
            context,
            nearest_support,
            nearest_resistance,
        )
    }
}