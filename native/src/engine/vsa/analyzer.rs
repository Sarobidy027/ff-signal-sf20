// ============================================================
// ff-signal-sf1 — VSA Analyzer (CORRIGÉ FINAL)
// ============================================================

use crate::engine::vsa::bars::no_demand::NoDemandDetector;
use crate::engine::vsa::bars::no_supply::NoSupplyDetector;
use crate::engine::vsa::bars::reverse_upthrust::ReverseUpthrustDetector;
use crate::engine::vsa::bars::upthrust::UpthrustDetector;
use crate::engine::vsa::confidence::VsaConfidence;
use crate::engine::vsa::effort_result::absorption::AbsorptionDetector;
use crate::engine::vsa::effort_result::wyckoff_law::WyckoffLaw;
use crate::engine::vsa::signal_builder::VsaSignalBuilder;
use crate::engine::vsa::spread::analysis::SpreadAnalyzer;
use crate::engine::vsa::spread::narrow_spread::NarrowSpreadDetector;
use crate::engine::vsa::spread::wide_spread::WideSpreadDetector;
use crate::engine::vsa::volume::climax::ClimaxVolumeDetector;
use crate::engine::vsa::volume::relative::RelativeVolumeDetector;
use crate::engine::vsa::volume::stopping::StoppingVolumeDetector;
use crate::shared_types::Candle;
use crate::types::{Direction, MarketContext, StrategyResult};

pub struct VsaAnalyzer {
    pub no_demand: NoDemandDetector,
    pub no_supply: NoSupplyDetector,
    pub upthrust: UpthrustDetector,
    pub reverse_upthrust: ReverseUpthrustDetector,
    pub absorption: AbsorptionDetector,
    pub wyckoff_law: WyckoffLaw,
    pub climax_volume: ClimaxVolumeDetector,
    pub relative_volume: RelativeVolumeDetector,
    pub stopping_volume: StoppingVolumeDetector,
    pub spread_analyzer: SpreadAnalyzer,
    pub narrow_spread: NarrowSpreadDetector,
    pub wide_spread: WideSpreadDetector,
    pub confidence: VsaConfidence,
    pub signal_builder: VsaSignalBuilder,
}

impl VsaAnalyzer {
    pub fn new() -> Self {
        Self {
            no_demand: NoDemandDetector::new(),
            no_supply: NoSupplyDetector::new(),
            upthrust: UpthrustDetector::new(),
            reverse_upthrust: ReverseUpthrustDetector::new(),
            absorption: AbsorptionDetector::new(),
            wyckoff_law: WyckoffLaw::new(),
            climax_volume: ClimaxVolumeDetector::new(),
            relative_volume: RelativeVolumeDetector::new(),
            stopping_volume: StoppingVolumeDetector::new(),
            spread_analyzer: SpreadAnalyzer::new(),
            narrow_spread: NarrowSpreadDetector::new(),
            wide_spread: WideSpreadDetector::new(),
            confidence: VsaConfidence::new(),
            signal_builder: VsaSignalBuilder::new(),
        }
    }

    pub fn analyze_enhanced(
        &self,
        _symbol: &str,
        _timeframe: &str,
        candles: &[Candle],
        context: &MarketContext,
        nearest_swing_low: Option<f64>,
        nearest_swing_high: Option<f64>,
    ) -> Option<StrategyResult> {
        if candles.len() < 20 {
            return None;
        }

        let mut tools = Vec::new();
        let mut score = 0.0f64;

        let last = candles.last().unwrap();
        let prev = &candles[candles.len() - 2];
        let avg_volume = self.calculate_avg_volume(candles);
        let avg_range = self.calculate_avg_range(candles);

        if self.stopping_volume.detect(last, avg_volume, avg_range) {
            tools.push("Stopping_Volume".to_string());
            score += 35.0;
        }
        if self.stopping_volume.detect_bullish(last, avg_volume, avg_range) {
            if !tools.contains(&"Stopping_Volume".to_string()) {
                tools.push("Stopping_Volume".to_string());
                score += 35.0;
            }
        }

        if self.climax_volume.is_climax(last, avg_volume, avg_range) {
            let ctype = self.climax_volume.climax_type(last);
            tools.push(format!("Climax_{}", ctype));
            score += 30.0;
        }

        if self.absorption.detect(candles) {
            tools.push("Absorption".to_string());
            score += 28.0;
        }

        let (effort_valid, effort_desc) = self.wyckoff_law.evaluate(last, avg_volume, avg_range);
        if effort_valid {
            tools.push(format!("Effort_Result_{}", effort_desc));
            score += 25.0;
        }

        if self.reverse_upthrust.detect(last, prev, avg_volume) {
            tools.push("Reverse_Upthrust".to_string());
            score += 22.0;
        }

        if self.upthrust.detect(last, prev, avg_volume) {
            tools.push("Upthrust".to_string());
            score += 20.0;
        }

        if self.no_supply.detect(candles) {
            tools.push("No_Supply".to_string());
            score += 18.0;
        }

        if self.no_demand.detect(candles) {
            tools.push("No_Demand".to_string());
            score += 16.0;
        }

        if self.wide_spread.detect(last, avg_range) {
            tools.push("Wide_Spread".to_string());
            score += 10.0;
        }

        if self.narrow_spread.detect(last, avg_range) {
            tools.push("Narrow_Spread".to_string());
            score += 8.0;
        }

        let vol_ratio = self.relative_volume.ratio(last, avg_volume);
        if vol_ratio > 1.5 {
            tools.push("High_Rel_Volume".to_string());
            score += 8.0;
        }
        if vol_ratio < 0.5 {
            tools.push("Low_Rel_Volume".to_string());
            score += 4.0;
        }

        let direction = self.determine_direction(candles, &tools, last);
        if direction == Direction::Neutral {
            return None;
        }

        let final_score = self.confidence.compute(&tools, score, direction, context);
        if final_score < 75.0 {
            return None;
        }

        let mut result = self.signal_builder.build(
            _symbol, _timeframe,
            direction, final_score, tools, candles,
            nearest_swing_low, nearest_swing_high,
        );

        if result.risk_reward_ratio < 2.0 {
            return None;
        }

        result.is_valid = true;
        Some(result)
    }

    fn determine_direction(
        &self,
        _candles: &[Candle],
        tools: &[String],
        last: &Candle,
    ) -> Direction {
        let bullish_keywords = ["Stopping", "No_Supply", "Reverse_Upthrust", "Climax_Buy"];
        let bearish_keywords = ["No_Demand", "Upthrust", "Climax_Sell"];

        let bullish_tools = tools.iter().filter(|t| bullish_keywords.iter().any(|k| t.contains(k))).count();
        let bearish_tools = tools.iter().filter(|t| bearish_keywords.iter().any(|k| t.contains(k))).count();

        if bullish_tools > bearish_tools { Direction::Long }
        else if bearish_tools > bullish_tools { Direction::Short }
        else if last.close > last.open { Direction::Long }
        else { Direction::Short }
    }

    pub fn calculate_avg_volume(&self, candles: &[Candle]) -> f64 {
        let period = 20.min(candles.len());
        let slice = &candles[candles.len() - period..];
        slice.iter().map(|c| c.volume).sum::<f64>() / period as f64
    }

    pub fn calculate_avg_range(&self, candles: &[Candle]) -> f64 {
        let period = 20.min(candles.len());
        let slice = &candles[candles.len() - period..];
        slice.iter().map(|c| c.high - c.low).sum::<f64>() / period as f64
    }
}

impl Default for VsaAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}