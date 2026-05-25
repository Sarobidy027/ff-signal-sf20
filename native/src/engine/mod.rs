// ============================================================
// ff-signal-sf1 — Module Engine (CORRIGÉ FINAL v2)
// ============================================================

pub mod data;
pub mod hybrid;
pub mod ict;
pub mod orderflow;
pub mod pipeline;
pub mod vsa;

use crate::types::{Direction, StrategyResult};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct CombinedAnalysis {
    pub symbol: String,
    pub timeframe: String,
    pub timestamp: i64,
    pub ict_result: Option<StrategyResult>,
    pub vsa_result: Option<StrategyResult>,
    pub orderflow_result: Option<StrategyResult>,
}

impl CombinedAnalysis {
    pub fn new(symbol: &str, timeframe: &str) -> Self {
        Self {
            symbol: symbol.to_string(),
            timeframe: timeframe.to_string(),
            timestamp: chrono::Utc::now().timestamp_millis(),
            ict_result: None,
            vsa_result: None,
            orderflow_result: None,
        }
    }

    pub fn count_valid_aligned(&self) -> (u8, Option<Direction>) {
        let mut direction_votes: HashMap<Direction, u8> = HashMap::new();

        for result in [&self.ict_result, &self.vsa_result, &self.orderflow_result] {
            if let Some(r) = result {
                if r.is_valid && r.direction != Direction::Neutral {
                    *direction_votes.entry(r.direction).or_insert(0) += 1;
                }
            }
        }

        let (best_dir, count) = direction_votes
            .into_iter()
            .max_by_key(|(_, c)| *c)
            .unwrap_or((Direction::Neutral, 0));

        (count, if count > 0 { Some(best_dir) } else { None })
    }
}