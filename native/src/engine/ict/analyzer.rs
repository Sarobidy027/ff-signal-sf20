// ============================================================
// ff-signal-sf1 — ICT Analyzer (version finale corrigée)
// ============================================================

use crate::engine::ict::confluence::multi_tf_alignment::MultiTFAlignment;
use crate::engine::ict::confluence::smr::SMRDetector;
use crate::engine::ict::confluence::turtle_soup::TurtleSoupDetector;
use crate::engine::ict::confidence::{IctConfidence, ToolResult};
use crate::engine::ict::imbalances::fvg::FVGDetector;
use crate::engine::ict::imbalances::gap_detector::GapDetector;
use crate::engine::ict::imbalances::ifvg::InverseFVGDetector;
use crate::engine::ict::imbalances::volume_imbalance::VolumeImbalanceDetector;
use crate::engine::ict::liquidity::inducement::InducementDetector;
use crate::engine::ict::liquidity::pools::LiquidityPoolsDetector;
use crate::engine::ict::liquidity::stop_hunt_detector::StopHuntDetector;
use crate::engine::ict::market_structure::bos_choch::BosChochDetector;
use crate::engine::ict::market_structure::mss::MarketStructureShift;
use crate::engine::ict::market_structure::swing_points::SwingPointsDetector;
use crate::engine::ict::order_blocks::base_ob::OrderBlockDetector;
use crate::engine::ict::order_blocks::breaker::BreakerBlockDetector;
use crate::engine::ict::order_blocks::mitigation::MitigationDetector;
use crate::engine::ict::order_blocks::rejection::RejectionBlockDetector;
use crate::engine::ict::order_blocks::vacuum::VacuumDetector;
use crate::engine::ict::signal_builder::IctSignalBuilder;
use crate::engine::ict::time_price::fib_tools::FibTools;
use crate::engine::ict::time_price::killzone::KillzoneManager;
use crate::engine::ict::time_price::premium_discount::PremiumDiscount;
use crate::shared_types::Candle;
use crate::types::{Direction, MarketContext, StrategyResult};

pub struct IctAnalyzer {
    pub ob_detector: OrderBlockDetector,
    pub breaker_detector: BreakerBlockDetector,
    pub mitigation_detector: MitigationDetector,
    pub rejection_detector: RejectionBlockDetector,
    pub vacuum_detector: VacuumDetector,
    pub fvg_detector: FVGDetector,
    pub ifvg_detector: InverseFVGDetector,
    pub gap_detector: GapDetector,
    pub volume_imbalance_detector: VolumeImbalanceDetector,
    pub inducement_detector: InducementDetector,
    pub liquidity_pools: LiquidityPoolsDetector,
    pub stop_hunt_detector: StopHuntDetector,
    pub bos_choch: BosChochDetector,
    pub mss_detector: MarketStructureShift,
    pub swing_points: SwingPointsDetector,
    pub fib_tools: FibTools,
    pub killzone_manager: KillzoneManager,
    pub premium_discount: PremiumDiscount,
    pub smr_detector: SMRDetector,
    pub turtle_soup: TurtleSoupDetector,
    pub multi_tf: MultiTFAlignment,
    pub confidence: IctConfidence,
    pub signal_builder: IctSignalBuilder,
}

impl IctAnalyzer {
    pub fn new() -> Self {
        Self {
            ob_detector: OrderBlockDetector::new(),
            breaker_detector: BreakerBlockDetector::new(),
            mitigation_detector: MitigationDetector::new(),
            rejection_detector: RejectionBlockDetector::new(),
            vacuum_detector: VacuumDetector::new(),
            fvg_detector: FVGDetector::new(),
            ifvg_detector: InverseFVGDetector::new(),
            gap_detector: GapDetector::new(),
            volume_imbalance_detector: VolumeImbalanceDetector::new(),
            inducement_detector: InducementDetector::new(),
            liquidity_pools: LiquidityPoolsDetector::new(),
            stop_hunt_detector: StopHuntDetector::new(),
            bos_choch: BosChochDetector::new(),
            mss_detector: MarketStructureShift::new(),
            swing_points: SwingPointsDetector::new(),
            fib_tools: FibTools::new(),
            killzone_manager: KillzoneManager::new(),
            premium_discount: PremiumDiscount::new(),
            smr_detector: SMRDetector::new(),
            turtle_soup: TurtleSoupDetector::new(),
            multi_tf: MultiTFAlignment::new(),
            confidence: IctConfidence::new(),
            signal_builder: IctSignalBuilder::new(),
        }
    }

    pub fn analyze_enhanced(
        &self,
        symbol: &str,
        timeframe: &str,
        candles: &[Candle],
        context: &MarketContext,
        atr: f64,
        avg_volume: f64,
    ) -> Option<StrategyResult> {
        if candles.len() < 20 || atr <= 0.0 || avg_volume <= 0.0 {
            return None;
        }

        let mut tools: Vec<ToolResult> = Vec::new();

        let in_killzone = self.killzone_manager.is_active();
        if !in_killzone {
            return None;
        }
        tools.push(ToolResult { name: "Killzone_Active".to_string(), direction_bias: None });

        let obs = self.ob_detector.detect(candles, atr, avg_volume);
        let mut ob_touched = false;
        let mut ob_direction = Direction::Neutral;
        for ob in &obs {
            if self.mitigation_detector.is_touched(ob, candles) {
                ob_touched = true;
                ob_direction = if ob.ob_type.contains("bullish") { Direction::Long } else { Direction::Short };
                break;
            }
        }
        if ob_touched {
            tools.push(ToolResult { name: "OB_Touched".to_string(), direction_bias: Some(ob_direction) });
        }

        let breakers = self.breaker_detector.detect(candles, &obs);
        if !breakers.is_empty() {
            let breaker_dir = if breakers[0].ob_type.contains("bullish") { Direction::Long } else { Direction::Short };
            tools.push(ToolResult { name: "Breaker_Block".to_string(), direction_bias: Some(breaker_dir) });
        }

        let fvgs = self.fvg_detector.detect(candles, atr, avg_volume);
        let mut fvg_touched = false;
        let mut fvg_direction = Direction::Neutral;
        for fvg in &fvgs {
            if let Some(last) = candles.last() {
                if last.low <= fvg.top && last.high >= fvg.bottom {
                    fvg_touched = true;
                    fvg_direction = if fvg.fvg_type.contains("bullish") { Direction::Long } else { Direction::Short };
                    break;
                }
            }
        }
        if fvg_touched {
            tools.push(ToolResult { name: "FVG_Touched".to_string(), direction_bias: Some(fvg_direction) });
        }

        if let Some((bos_type, _)) = self.bos_choch.detect(candles, atr) {
            let bos_dir = if bos_type.contains("bullish") { Direction::Long } else { Direction::Short };
            tools.push(ToolResult { name: "BOS_CHoCH".to_string(), direction_bias: Some(bos_dir) });
        }

        if let Some((mss_type, _)) = self.mss_detector.detect(candles, avg_volume) {
            let mss_dir = if mss_type.contains("bullish") { Direction::Long } else { Direction::Short };
            tools.push(ToolResult { name: "MSS_Confirmed".to_string(), direction_bias: Some(mss_dir) });
        }

        let direction = self.determine_direction_from_tools(&tools);
        if direction == Direction::Neutral {
            return None;
        }

        let final_score = self.confidence.compute(&tools, direction, context);
        if final_score < 75.0 {
            return None;
        }

        let nearest_ob = obs.iter().find(|ob| self.mitigation_detector.is_touched(ob, candles));
        let nearest_fvg = fvgs.iter().find(|fvg| {
            if let Some(last) = candles.last() {
                last.low <= fvg.top && last.high >= fvg.bottom
            } else { false }
        });

        let next_swing = match direction {
            Direction::Long => self.swing_points.get_last_high(candles),
            Direction::Short => self.swing_points.get_last_low(candles),
            Direction::Neutral => None,
        };
        let prev_swing = match direction {
            Direction::Long => self.swing_points.get_last_low(candles),
            Direction::Short => self.swing_points.get_last_high(candles),
            Direction::Neutral => None,
        };

        let mut result = self.signal_builder.build(
            symbol, timeframe, direction, final_score,
            tools.iter().map(|t| t.name.clone()).collect(),
            candles, nearest_ob, nearest_fvg, next_swing, prev_swing,
        );

        if result.risk_reward_ratio < 2.0 {
            return None;
        }
        result.is_valid = true;
        Some(result)
    }

    fn determine_direction_from_tools(&self, tools: &[ToolResult]) -> Direction {
        let mut bullish = 0i32;
        let mut bearish = 0i32;
        for tool in tools {
            match tool.direction_bias {
                Some(Direction::Long) => bullish += 1,
                Some(Direction::Short) => bearish += 1,
                _ => {}
            }
        }
        if bullish > bearish { Direction::Long }
        else if bearish > bullish { Direction::Short }
        else { Direction::Neutral }
    }
}

impl Default for IctAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}