// ============================================================
// ff-signal-sf1 — Strategy Analyzer (coordination TS)
// ============================================================

import { Config } from '../core/config_loader';
import { Candle, StrategyName } from '../types/native_types';

export interface StrategyResult {
  strategyName: StrategyName;
  direction: 'LONG' | 'SHORT' | 'NEUTRAL';
  score: number;
  toolsTriggered: string[];
  entryPrice: number;
  stopLoss: number;
  takeProfit: number;
  riskRewardRatio: number;
  isValid: boolean;
}

export class StrategyAnalyzer {
  private config: Config;
  
  constructor(config: Config) {
    this.config = config;
  }
  
  validateResult(result: StrategyResult): boolean {
    const strategyConfig = this.config.strategies[result.strategyName.toLowerCase() as keyof typeof this.config.strategies];
    if (!strategyConfig?.enabled) return false;
    if (result.score < strategyConfig.confidence_threshold) return false;
    if (result.riskRewardRatio < strategyConfig.min_risk_reward) return false;
    if (result.direction === 'NEUTRAL') return false;
    return true;
  }
  
  countAligned(
    ict: StrategyResult | null,
    vsa: StrategyResult | null,
    orderflow: StrategyResult | null,
    direction: 'LONG' | 'SHORT'
  ): number {
    let count = 0;
    if (ict?.isValid && ict.direction === direction) count++;
    if (vsa?.isValid && vsa.direction === direction) count++;
    if (orderflow?.isValid && orderflow.direction === direction) count++;
    return count;
  }
}