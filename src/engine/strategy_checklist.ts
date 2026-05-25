// ============================================================
// ff-signal-sf1 — Strategy Checklist (validation finale)
// ============================================================

import { Signal } from '../types/native_types';

export interface ValidationChecklist {
  scoreAboveThreshold: boolean;
  riskRewardAboveMinimum: boolean;
  directionNotNeutral: boolean;
  atLeastTwoStrategiesAligned: boolean;
  notExpired: boolean;
  validSymbol: boolean;
  validTimeframe: boolean;
}

export class StrategyChecklist {
  private readonly validSymbols: Set < string > ;
  private readonly validTimeframes: Set < string > ;
  
  constructor(validSymbols: string[], validTimeframes: string[]) {
    this.validSymbols = new Set(validSymbols);
    this.validTimeframes = new Set(validTimeframes);
  }
  
  validate(signal: Signal, isWeekend: boolean): ValidationChecklist {
    const requiredStrategies = isWeekend ? 1 : 2;
    const now = Date.now();
    
    return {
      scoreAboveThreshold: signal.score >= 75,
      riskRewardAboveMinimum: signal.riskRewardRatio >= 2.0,
      directionNotNeutral: signal.direction !== 'NEUTRAL',
      atLeastTwoStrategiesAligned: signal.strategiesAligned.length >= requiredStrategies,
      notExpired: signal.expiresAt > now,
      validSymbol: this.validSymbols.has(signal.symbol),
      validTimeframe: this.validTimeframes.has(signal.timeframe),
    };
  }
  
  isFullyValid(checklist: ValidationChecklist): boolean {
    return Object.values(checklist).every((v) => v === true);
  }
  
  getFailingChecks(checklist: ValidationChecklist): string[] {
    return Object.entries(checklist)
      .filter(([_, value]) => !value)
      .map(([key]) => key);
  }
}