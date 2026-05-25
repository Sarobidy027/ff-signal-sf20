// ============================================================
// ff-signal-sf1 — Pipeline principal (corrigé)
// ============================================================

use crate::engine::data::bar_builder::BarBuilder;
use crate::engine::data::feature_store::FeatureStore;
use crate::engine::data::normalizer::DataNormalizer;
use crate::engine::data::symbols::SymbolManager;
use crate::engine::hybrid::adaptive_weights::AdaptiveWeights;
use crate::engine::hybrid::cross_validator::CrossValidator;
use crate::engine::hybrid::fusion_engine::FusionEngine;
use crate::engine::hybrid::risk_reward::RiskRewardCalculator;
use crate::engine::ict::analyzer::IctAnalyzer;
use crate::engine::orderflow::analyzer::OrderFlowAnalyzer;
use crate::engine::pipeline::stage1_bar_builder::Stage1BarBuilder;
use crate::engine::pipeline::stage2_feature_compute::Stage2FeatureCompute;
use crate::engine::pipeline::stage3_ict_detect::Stage3IctDetect;
use crate::engine::pipeline::stage4_vsa_validate::Stage4VsaValidate;
use crate::engine::pipeline::stage5_orderflow_confirm::Stage5OrderFlowConfirm;
use crate::engine::pipeline::stage6_aggregate::Stage6Aggregate;
use crate::engine::vsa::analyzer::VsaAnalyzer;
use crate::shared_types::Signal;
use std::sync::Arc;

pub struct Pipeline {
    stage1: Stage1BarBuilder,
    stage2: Stage2FeatureCompute,
    stage3: Stage3IctDetect,
    stage4: Stage4VsaValidate,
    stage5: Stage5OrderFlowConfirm,
    stage6: Stage6Aggregate,
    symbol_manager: Arc<SymbolManager>,
    normalizer: Arc<DataNormalizer>,
    killzone_manager: Arc<crate::engine::ict::time_price::killzone::KillzoneManager>,
}

impl Pipeline {
    pub fn new() -> Self {
        let bar_builder = Arc::new(BarBuilder::new());
        let feature_store = Arc::new(FeatureStore::new());
        let symbol_manager = Arc::new(SymbolManager::new());
        let normalizer = Arc::new(DataNormalizer::new());
        let killzone_manager = Arc::new(crate::engine::ict::time_price::killzone::KillzoneManager::new());

        let ict_analyzer = Arc::new(IctAnalyzer::new());
        let vsa_analyzer = Arc::new(VsaAnalyzer::new());
        let orderflow_analyzer = Arc::new(OrderFlowAnalyzer::new());

        let cross_validator = Arc::new(CrossValidator::new());
        let fusion_engine = Arc::new(FusionEngine::new());
        let risk_calculator = Arc::new(RiskRewardCalculator::new());
        let adaptive_weights = Arc::new(AdaptiveWeights::new());

        Self {
            stage1: Stage1BarBuilder::new(bar_builder),
            stage2: Stage2FeatureCompute::new(feature_store),
            stage3: Stage3IctDetect::new(ict_analyzer),
            stage4: Stage4VsaValidate::new(vsa_analyzer),
            stage5: Stage5OrderFlowConfirm::new(orderflow_analyzer),
            stage6: Stage6Aggregate::new(cross_validator, fusion_engine, risk_calculator, adaptive_weights),
            symbol_manager,
            normalizer,
            killzone_manager,
        }
    }

    pub fn process_tick(
        &self,
        symbol: &str,
        timeframe: &str,
        tick_json: &str,
    ) -> Option<Signal> {
        let tick = self.normalizer.normalize_itick_tick(
            &serde_json::from_str(tick_json).unwrap_or_default(),
        )?;

        let completed = self.stage1.process_tick(&tick);
        if completed.is_empty() {
            return None;
        }

        let candles = self.stage1.get_recent_bars(symbol, timeframe, 100);
        let (features, context) = self.stage2.compute(symbol, timeframe, &candles);
        let atr = features.get("atr").copied().unwrap_or(0.0);
        let avg_volume = features.get("volume_sma").copied().unwrap_or(0.0);

        let is_weekend = self.killzone_manager.is_weekend();

        let ict_result = self.stage3.analyze(symbol, timeframe, &candles, &context, atr, avg_volume);

        let nearest_swing_low = self.stage2.get_last_swing_low(symbol, timeframe);
        let nearest_swing_high = self.stage2.get_last_swing_high(symbol, timeframe);
        let vsa_result = self.stage4.analyze(symbol, timeframe, &candles, &context, nearest_swing_low, nearest_swing_high);

        let ticks_history = Vec::new();
        let order_book = None;
        let orderflow_result = self.stage5.analyze(symbol, timeframe, &candles, &ticks_history, order_book, &context, None, None);

        self.stage6.aggregate(symbol, timeframe, ict_result, vsa_result, orderflow_result, &context, is_weekend, None)
    }
}

impl Default for Pipeline {
    fn default() -> Self {
        Self::new()
    }
}