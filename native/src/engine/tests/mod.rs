// ============================================================
// ff-signal-sf1 — Tests unitaires du moteur natif
// ============================================================

#[cfg(test)]
mod tests {
    use crate::shared_types::Candle;
    use crate::engine::ict::imbalances::fvg::FVGDetector;
    use crate::engine::ict::order_blocks::base_ob::OrderBlockDetector;
    use crate::engine::ict::market_structure::swing_points::SwingPointsDetector;
    use crate::engine::vsa::volume::stopping::StoppingVolumeDetector;
    use crate::engine::vsa::bars::upthrust::UpthrustDetector;
    use crate::engine::vsa::effort_result::wyckoff_law::WyckoffLaw;
    use crate::engine::orderflow::delta::cumulative::CumulativeDelta;
    use crate::engine::orderflow::delta::divergence::DeltaDivergence;
    use crate::engine::hybrid::cross_validator::CrossValidator;
    use crate::engine::hybrid::risk_reward::RiskRewardCalculator;

    fn make_candle(
        symbol: &str,
        timeframe: &str,
        ts: i64,
        o: f64,
        h: f64,
        l: f64,
        c: f64,
        v: f64,
    ) -> Candle {
        Candle {
            symbol: symbol.to_string(),
            timeframe: timeframe.to_string(),
            timestamp: ts,
            open: o,
            high: h,
            low: l,
            close: c,
            volume: v,
            bid: None,
            ask: None,
            tick_count: Some(1),
        }
    }

    #[test]
    fn test_fvg_detection() {
        let detector = FVGDetector::new();
        let candles = vec![
            make_candle("TEST", "1m", 1000, 1.1000, 1.1010, 1.0990, 1.1005, 1.0),
            make_candle("TEST", "1m", 2000, 1.1005, 1.1020, 1.1000, 1.1015, 1.0),
            make_candle("TEST", "1m", 3000, 1.1020, 1.1040, 1.1020, 1.1035, 1.0),
        ];
        let fvgs = detector.detect(&candles);
        assert!(!fvgs.is_empty());
    }

    #[test]
    fn test_ob_detection() {
        let detector = OrderBlockDetector::new();
        let mut candles = Vec::new();
        for i in 0..50 {
            candles.push(make_candle("TEST", "1m", i * 1000, 1.1000, 1.1010, 1.0990, 1.1005, 1.0));
        }
        candles.push(make_candle("TEST", "1m", 50000, 1.1000, 1.1200, 1.0990, 1.1190, 5.0));
        candles.push(make_candle("TEST", "1m", 51000, 1.1190, 1.1300, 1.1180, 1.1250, 3.0));
        let obs = detector.detect(&candles);
        assert!(!obs.is_empty());
    }

    #[test]
    fn test_swing_points() {
        let detector = SwingPointsDetector::new();
        let mut candles = Vec::new();
        let prices = [1.100, 1.102, 1.104, 1.101, 1.099, 1.103, 1.106, 1.104, 1.101, 1.098, 1.100, 1.105];
        for (i, price) in prices.iter().enumerate() {
            candles.push(make_candle("TEST", "1m", i as i64 * 1000, price - 0.001, price + 0.001, price - 0.002, *price, 1.0));
        }
        let swings = detector.detect(&candles);
        assert!(!swings.is_empty());
    }

    #[test]
    fn test_stopping_volume() {
        let detector = StoppingVolumeDetector::new();
        let candle = make_candle("TEST", "1m", 1000, 1.1000, 1.1005, 1.0990, 1.0992, 10.0);
        let avg_vol = 2.0;
        let avg_range = 0.003;
        assert!(detector.detect(&candle, avg_vol, avg_range));
    }

    #[test]
    fn test_wyckoff_law() {
        let law = WyckoffLaw::new();
        let candle = make_candle("TEST", "1m", 1000, 1.1000, 1.1003, 1.0997, 1.1000, 10.0);
        let (valid, desc) = law.evaluate(&candle, 2.0, 0.003);
        assert!(valid);
    }

    #[test]
    fn test_risk_reward() {
        let calc = RiskRewardCalculator::new();
        let rr = calc.compute(1.1000, 1.0950, 1.1100, crate::types::Direction::Long);
        assert_eq!(rr, 2.0);
        assert!(calc.is_acceptable(rr));
    }

    #[test]
    fn test_cross_validator() {
        let validator = CrossValidator::new();
        let ict = crate::types::StrategyResult {
            strategy_name: "ICT".to_string(),
            direction: crate::types::Direction::Long,
            score: 85.0,
            tools_triggered: vec!["OB".to_string()],
            entry_price: 1.1000,
            stop_loss: 1.0950,
            take_profit: 1.1100,
            risk_reward_ratio: 3.0,
            is_valid: true,
        };
        let vsa = crate::types::StrategyResult {
            strategy_name: "VSA".to_string(),
            direction: crate::types::Direction::Long,
            score: 80.0,
            tools_triggered: vec!["Stopping".to_string()],
            entry_price: 1.1000,
            stop_loss: 1.0950,
            take_profit: 1.1100,
            risk_reward_ratio: 3.0,
            is_valid: true,
        };
        let of = crate::types::StrategyResult::new("OrderFlow");

        let result = validator.validate(Some(&ict), Some(&vsa), Some(&of), false);
        assert!(result.is_some());
    }
}