// ============================================================
// ff-signal-sf1 — Pipeline Stage 1 : Construction des bougies
// ============================================================

use crate::engine::data::bar_builder::BarBuilder;
use crate::shared_types::{Candle, Tick};
use std::sync::Arc;

/// Stage 1 : Reçoit les ticks bruts et produit des bougies normalisées
pub struct Stage1BarBuilder {
    builder: Arc<BarBuilder>,
}

impl Stage1BarBuilder {
    pub fn new(builder: Arc<BarBuilder>) -> Self {
        Self { builder }
    }

    /// Traite un tick entrant et retourne les bougies complétées
    pub fn process_tick(&self, tick: &Tick) -> Vec<Candle> {
        self.builder.process_tick(tick)
    }

    /// Traite une bougie déjà formée (depuis FCS API ou Binance klines)
    pub fn process_candle(&self, candle: &Candle) -> Vec<Candle> {
        self.builder.process_candle(candle)
    }

    /// Récupère les N dernières bougies pour un symbole/timeframe
    pub fn get_recent_bars(&self, symbol: &str, timeframe: &str, n: usize) -> Vec<Candle> {
        self.builder.get_recent_bars(symbol, timeframe, n)
    }

    /// Récupère l'historique complet
    pub fn get_history(&self, symbol: &str, timeframe: &str) -> Vec<Candle> {
        self.builder.get_history(symbol, timeframe)
    }

    /// Récupère la bougie active (en cours de construction)
    pub fn get_active(&self, symbol: &str, timeframe: &str) -> Option<Candle> {
        self.builder.get_active(symbol, timeframe)
    }
}