// ============================================================
// ff-signal-sf1 — Cross Validator (CORRIGÉ FINAL)
// ============================================================

use crate::types::{Direction, SignalConfidence, StrategyResult};
use std::collections::HashMap;

pub struct CrossValidator {
    weekday_threshold: u8,
    weekend_threshold: u8,
    pub require_higher_tf_alignment: bool,
}

impl CrossValidator {
    pub fn new() -> Self {
        Self {
            weekday_threshold: 2,
            weekend_threshold: 1,
            require_higher_tf_alignment: true,
        }
    }

    pub fn validate(
        &self,
        ict: Option<&StrategyResult>,
        vsa: Option<&StrategyResult>,
        orderflow: Option<&StrategyResult>,
        is_weekend: bool,
    ) -> Option<(Direction, u8, SignalConfidence)> {
        let threshold = if is_weekend { self.weekend_threshold } else { self.weekday_threshold };
        let mut votes: HashMap<Direction, u8> = HashMap::new();

        for result in [ict, vsa, orderflow].iter() {
            if let Some(r) = result {
                if r.is_valid && r.direction != Direction::Neutral {
                    *votes.entry(r.direction).or_insert(0) += 1;
                }
            }
        }

        let (best_dir, count) = votes.into_iter()
            .max_by_key(|(_, c)| *c)
            .unwrap_or((Direction::Neutral, 0));

        if count >= threshold && best_dir != Direction::Neutral {
            let confidence = SignalConfidence::from_validations(count, is_weekend);
            Some((best_dir, count, confidence))
        } else {
            None
        }
    }

    pub fn validate_multi_tf(
        &self,
        current_tf_result: (Direction, u8, SignalConfidence),
        higher_tf_direction: Option<Direction>,
        _lower_tf_direction: Option<Direction>,
    ) -> bool {
        if !self.require_higher_tf_alignment {
            return true;
        }

        let (dir, _count, _) = current_tf_result;

        if let Some(htf_dir) = higher_tf_direction {
            if htf_dir != Direction::Neutral && htf_dir != dir {
                return false;
            }
        }

        true
    }

    pub fn count_valid(
        &self,
        ict: Option<&StrategyResult>,
        vsa: Option<&StrategyResult>,
        orderflow: Option<&StrategyResult>,
    ) -> u8 {
        [ict, vsa, orderflow]
            .iter()
            .filter(|r| r.map(|r| r.is_valid).unwrap_or(false))
            .count() as u8
    }
}

impl Default for CrossValidator {
    fn default() -> Self {
        Self::new()
    }
}