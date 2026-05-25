// ============================================================
// ff-signal-sf1 — Order Flow Analyzer (CORRIGÉ FINAL v2)
// ============================================================

use crate::engine::orderflow::absorption::breakdown::AbsorptionBreakdown;
use crate::engine::orderflow::absorption::detector::AbsorptionDetector;
use crate::engine::orderflow::absorption::iceberg::IcebergDetector;
use crate::engine::orderflow::confidence::OrderFlowConfidence;
use crate::engine::orderflow::delta::cumulative::CumulativeDelta;
use crate::engine::orderflow::delta::divergence::DeltaDivergence;
use crate::engine::orderflow::delta::exhaustion::DeltaExhaustion;
use crate::engine::orderflow::footprint::cluster::VolumeCluster;
use crate::engine::orderflow::footprint::poc::PointOfControl;
use crate::engine::orderflow::footprint::profile::FootprintProfile;
use crate::engine::orderflow::order_book::imbalance::OrderBookImbalance;
use crate::engine::orderflow::order_book::liquidity_levels::LiquidityLevels;
use crate::engine::orderflow::order_book::spoofing::SpoofingDetector;
use crate::engine::orderflow::signal_builder::OrderFlowSignalBuilder;
use crate::shared_types::{Candle, OrderBook, Tick};
use crate::types::{Direction, MarketContext, StrategyResult};

pub struct OrderFlowAnalyzer {
    pub cumulative_delta: CumulativeDelta,
    pub delta_divergence: DeltaDivergence,
    pub delta_exhaustion: DeltaExhaustion,
    pub absorption_detector: AbsorptionDetector,
    pub absorption_breakdown: AbsorptionBreakdown,
    pub iceberg_detector: IcebergDetector,
    pub footprint_profile: FootprintProfile,
    pub poc: PointOfControl,
    pub volume_cluster: VolumeCluster,
    pub order_book_imbalance: OrderBookImbalance,
    pub liquidity_levels: LiquidityLevels,
    pub spoofing_detector: SpoofingDetector,
    pub confidence: OrderFlowConfidence,
    pub signal_builder: OrderFlowSignalBuilder,
}

impl OrderFlowAnalyzer {
    pub fn new() -> Self {
        Self {
            cumulative_delta: CumulativeDelta::new(),
            delta_divergence: DeltaDivergence::new(),
            delta_exhaustion: DeltaExhaustion::new(),
            absorption_detector: AbsorptionDetector::new(),
            absorption_breakdown: AbsorptionBreakdown::new(),
            iceberg_detector: IcebergDetector::new(),
            footprint_profile: FootprintProfile::new(),
            poc: PointOfControl::new(),
            volume_cluster: VolumeCluster::new(),
            order_book_imbalance: OrderBookImbalance::new(),
            liquidity_levels: LiquidityLevels::new(),
            spoofing_detector: SpoofingDetector::new(),
            confidence: OrderFlowConfidence::new(),
            signal_builder: OrderFlowSignalBuilder::new(),
        }
    }

    pub fn analyze_enhanced(
        &self,
        _symbol: &str,
        _timeframe: &str,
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

        let mut tools = Vec::new();
        let mut score = 0.0f64;

        let last = candles.last().unwrap();
        let delta = self.cumulative_delta.compute(ticks);
        let delta_direction = self.cumulative_delta.direction(delta);
        if delta_direction != "Neutral" {
            tools.push(format!("Delta_{}", delta_direction));
            score += 20.0;
        }

        if self.delta_divergence.detect(ticks, candles) {
            tools.push("Delta_Divergence".to_string());
            score += 28.0;
        }

        if self.delta_exhaustion.detect(ticks) {
            tools.push("Delta_Exhaustion".to_string());
            score += 20.0;
        }

        if let Some(ob) = order_book {
            if self.absorption_detector.detect(ob, ticks, last) {
                tools.push("Absorption".to_string());
                score += 30.0;
            }
            if self.absorption_breakdown.detect(ob, last) {
                tools.push("Absorption_Breakdown".to_string());
                score += 25.0;
            }
            if self.iceberg_detector.detect(ob) {
                tools.push("Iceberg".to_string());
                score += 15.0;
            }
            let (imbalanced, imb_direction) = self.order_book_imbalance.detect(ob);
            if imbalanced {
                tools.push(format!("OB_Imbalance_{}", imb_direction));
                score += 22.0;
            }
            if self.spoofing_detector.detect(ob) {
                tools.push("Spoofing".to_string());
                score += 15.0;
            }
        }

        let poc_price = self.poc.compute(ticks);
        if poc_price > 0.0 {
            tools.push("POC".to_string());
            score += 8.0;
        }

        let clusters = self.volume_cluster.detect(ticks);
        if !clusters.is_empty() {
            tools.push("Volume_Cluster".to_string());
            score += 12.0;
        }

        let direction = self.determine_direction(&tools, delta);
        if direction == Direction::Neutral {
            return None;
        }

        let final_score = self.confidence.compute(&tools, score, direction, context);
        if final_score < 75.0 {
            return None;
        }

        let mut result = self.signal_builder.build(
            _symbol, _timeframe, direction, final_score, tools, candles,
            nearest_support, nearest_resistance,
        );

        if result.risk_reward_ratio < 2.0 {
            return None;
        }

        result.is_valid = true;
        Some(result)
    }

    fn determine_direction(&self, tools: &[String], delta: f64) -> Direction {
        let bullish_keywords = ["Bullish", "Bid_Heavy", "Absorption"];
        let bearish_keywords = ["Bearish", "Ask_Heavy"];

        let bullish_count = tools.iter().filter(|t| bullish_keywords.iter().any(|k| t.contains(k))).count();
        let bearish_count = tools.iter().filter(|t| bearish_keywords.iter().any(|k| t.contains(k))).count();

        if delta > 0.0 && bullish_count >= bearish_count { Direction::Long }
        else if delta < 0.0 && bearish_count >= bullish_count { Direction::Short }
        else if bullish_count > bearish_count { Direction::Long }
        else if bearish_count > bullish_count { Direction::Short }
        else { Direction::Neutral }
    }
}

impl Default for OrderFlowAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}