// ============================================================
// ff-signal-sf1 — Pipeline Stage 6 : Agrégation finale (multi-TF)
// ============================================================

use crate::engine::hybrid::adaptive_weights::AdaptiveWeights;
use crate::engine::hybrid::cross_validator::CrossValidator;
use crate::engine::hybrid::fusion_engine::FusionEngine;
use crate::engine::hybrid::risk_reward::RiskRewardCalculator;
use crate::shared_types::Signal;
use crate::types::{Direction, MarketContext, SignalConfidence, StrategyResult};
use chrono::Utc;
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

pub struct Stage6Aggregate {
    cross_validator: Arc<CrossValidator>,
    fusion_engine: Arc<FusionEngine>,
    risk_calculator: Arc<RiskRewardCalculator>,
    adaptive_weights: Arc<AdaptiveWeights>,
}

impl Stage6Aggregate {
    pub fn new(
        cross_validator: Arc<CrossValidator>,
        fusion_engine: Arc<FusionEngine>,
        risk_calculator: Arc<RiskRewardCalculator>,
        adaptive_weights: Arc<AdaptiveWeights>,
    ) -> Self {
        Self {
            cross_validator,
            fusion_engine,
            risk_calculator,
            adaptive_weights,
        }
    }

    /// Agrège les résultats des 3 stratégies et produit un signal final
    /// avec validation multi-timeframe
    pub fn aggregate(
        &self,
        symbol: &str,
        timeframe: &str,
        ict_result: Option<StrategyResult>,
        vsa_result: Option<StrategyResult>,
        orderflow_result: Option<StrategyResult>,
        context: &MarketContext,
        is_weekend: bool,
        higher_tf_direction: Option<Direction>,
    ) -> Option<Signal> {
        // 1. Vérification de confluence multi-timeframe
        if let Some(htf_dir) = higher_tf_direction {
            let current_dir =
                self.dominant_direction(&ict_result, &vsa_result, &orderflow_result);
            if current_dir != Direction::Neutral
                && htf_dir != Direction::Neutral
                && current_dir != htf_dir
            {
                return None; // Conflit multi-TF → rejet
            }
        }

        // 2. Pondération adaptative
        let (w_ict, w_vsa, w_of) = if is_weekend {
            (0.40, 0.30, 0.30)
        } else {
            self.adaptive_weights.determine_with_volume(context)
        };

        // 3. Validation individuelle des stratégies
        let ict_valid = ict_result
            .as_ref()
            .map(|r| r.is_valid && r.score >= 75.0 && r.risk_reward_ratio >= 2.0)
            .unwrap_or(false);
        let vsa_valid = vsa_result
            .as_ref()
            .map(|r| r.is_valid && r.score >= 75.0 && r.risk_reward_ratio >= 2.0)
            .unwrap_or(false);
        let of_valid = orderflow_result
            .as_ref()
            .map(|r| r.is_valid && r.score >= 75.0 && r.risk_reward_ratio >= 2.0)
            .unwrap_or(false);

        let valid_count =
            [ict_valid, vsa_valid, of_valid].iter().filter(|&&v| v).count() as u8;

        // 4. Seuil de validation selon le jour
        let required = if is_weekend { 1 } else { 2 };
        if valid_count < required {
            return None;
        }

        // 5. Direction consensuelle
        let direction =
            self.dominant_direction(&ict_result, &vsa_result, &orderflow_result);
        if direction == Direction::Neutral {
            return None;
        }

        // 6. Fusion des niveaux de prix
        let entry_price = self.fusion_engine.compute_entry(
            ict_result.as_ref(),
            vsa_result.as_ref(),
            orderflow_result.as_ref(),
        );

        let stop_loss = self.fusion_engine.compute_stop_loss(
            ict_result.as_ref(),
            vsa_result.as_ref(),
            orderflow_result.as_ref(),
            direction,
        );

        let take_profit = self.fusion_engine.compute_take_profit(
            ict_result.as_ref(),
            vsa_result.as_ref(),
            orderflow_result.as_ref(),
            direction,
        );

        if entry_price <= 0.0 || stop_loss <= 0.0 || take_profit <= 0.0 {
            return None;
        }

        // 7. Vérification cohérence des niveaux
        match direction {
            Direction::Long => {
                if stop_loss >= entry_price || take_profit <= entry_price {
                    return None;
                }
            }
            Direction::Short => {
                if stop_loss <= entry_price || take_profit >= entry_price {
                    return None;
                }
            }
            Direction::Neutral => return None,
        }

        // 8. Calcul du ratio R:R
        let rr_ratio = self
            .risk_calculator
            .compute(entry_price, stop_loss, take_profit, direction);

        if !self.risk_calculator.is_acceptable(rr_ratio, timeframe) {
            return None;
        }

        // 9. Score fusionné
        let final_score = self.fusion_engine.compute_score(
            ict_result.as_ref(),
            vsa_result.as_ref(),
            orderflow_result.as_ref(),
            (w_ict, w_vsa, w_of),
        );

        if final_score < 75.0 {
            return None;
        }

        // 10. Construction du signal
        let mut strategies_aligned = Vec::new();
        let mut tools_triggered = Vec::new();

        if let Some(ref r) = ict_result {
            if r.is_valid && r.direction == direction {
                strategies_aligned.push("ICT".to_string());
                tools_triggered.extend(r.tools_triggered.clone());
            }
        }
        if let Some(ref r) = vsa_result {
            if r.is_valid && r.direction == direction {
                strategies_aligned.push("VSA".to_string());
                tools_triggered.extend(r.tools_triggered.clone());
            }
        }
        if let Some(ref r) = orderflow_result {
            if r.is_valid && r.direction == direction {
                strategies_aligned.push("OrderFlow".to_string());
                tools_triggered.extend(r.tools_triggered.clone());
            }
        }

        // 11. Déduplication des outils
        tools_triggered.sort();
        tools_triggered.dedup();

        let confidence = SignalConfidence::from_validations(valid_count, is_weekend);
        let now = Utc::now().timestamp_millis();

        // 12. Durée de vie du signal selon le timeframe
        let ttl_ms = match timeframe {
            "1m" => 60_000,
            "5m" => 180_000,
            "15m" => 300_000,
            "30m" => 600_000,
            "1h" => 1_800_000,
            "2h" => 3_600_000,
            "4h" => 7_200_000,
            "1d" => 43_200_000,
            _ => 300_000,
        };

        Some(Signal {
            id: Uuid::new_v4().to_string(),
            symbol: symbol.to_string(),
            direction: direction.as_str().to_string(),
            entry_price,
            stop_loss,
            take_profit,
            risk_reward_ratio: rr_ratio,
            score: final_score,
            confidence: confidence.as_tag().to_string(),
            strategies_aligned,
            tools_triggered,
            timeframe: timeframe.to_string(),
            timestamp: now,
            expires_at: now + ttl_ms,
            tag: confidence.as_tag().to_string(),
            metadata: None,
        })
    }

    /// Détermine la direction dominante parmi les stratégies valides
    fn dominant_direction(
        &self,
        ict: &Option<StrategyResult>,
        vsa: &Option<StrategyResult>,
        orderflow: &Option<StrategyResult>,
    ) -> Direction {
        let mut votes: HashMap<Direction, u8> = HashMap::new();

        for result in [ict.as_ref(), vsa.as_ref(), orderflow.as_ref()].iter() {
            if let Some(r) = result {
                if r.is_valid && r.direction != Direction::Neutral {
                    *votes.entry(r.direction).or_insert(0) += 1;
                }
            }
        }

        votes
            .into_iter()
            .max_by_key(|(_, c)| *c)
            .map(|(d, _)| d)
            .unwrap_or(Direction::Neutral)
    }
}