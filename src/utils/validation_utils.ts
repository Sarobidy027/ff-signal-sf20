// ============================================================
// ff-signal-sf1 — Validation Utilities
// ============================================================

import { Signal } from '../types/native_types';

/**
 * Valide un signal selon les critères stricts
 */
export function validateSignal(
  signal: Signal,
  isWeekend: boolean,
  minScore: number = 75,
  minRR: number = 2.0,
  minStrategiesWeekday: number = 2,
  minStrategiesWeekend: number = 1
): { valid: boolean;reasons: string[] } {
  const reasons: string[] = [];
  
  if (signal.score < minScore) {
    reasons.push(`Score ${signal.score}% < ${minScore}% minimum`);
  }
  
  if (signal.riskRewardRatio < minRR) {
    reasons.push(`R:R ${signal.riskRewardRatio.toFixed(2)} < 1:${minRR} minimum`);
  }
  
  if (signal.direction === 'NEUTRAL') {
    reasons.push('Direction NEUTRAL non valide');
  }
  
  const required = isWeekend ? minStrategiesWeekend : minStrategiesWeekday;
  if (signal.strategiesAligned.length < required) {
    reasons.push(
      `Stratégies alignées ${signal.strategiesAligned.length} < ${required} minimum`
    );
  }
  
  if (Date.now() > signal.expiresAt) {
    reasons.push('Signal expiré');
  }
  
  if (signal.entryPrice <= 0) {
    reasons.push('Prix d\'entrée invalide');
  }
  
  if (signal.stopLoss <= 0) {
    reasons.push('Stop loss invalide');
  }
  
  if (signal.takeProfit <= 0) {
    reasons.push('Take profit invalide');
  }
  
  return {
    valid: reasons.length === 0,
    reasons,
  };
}

/**
 * Vérifie qu'un symbole est valide
 */
export function isValidSymbol(symbol: string, validSymbols: string[]): boolean {
  return validSymbols.includes(symbol);
}

/**
 * Vérifie qu'un timeframe est valide
 */
export function isValidTimeframe(tf: string, validTFs: string[]): boolean {
  return validTFs.includes(tf);
}

/**
 * Vérifie qu'une direction est valide
 */
export function isValidDirection(dir: string): boolean {
  return dir === 'LONG' || dir === 'SHORT';
}

/**
 * Vérifie la cohérence des niveaux de prix
 */
export function arePriceLevelsConsistent(
  direction: string,
  entry: number,
  stopLoss: number,
  takeProfit: number
): boolean {
  if (direction === 'LONG') {
    return stopLoss < entry && takeProfit > entry;
  }
  if (direction === 'SHORT') {
    return stopLoss > entry && takeProfit < entry;
  }
  return false;
}

/**
 * Calcule la taille de position basée sur le risque
 */
export function calculatePositionSize(
  capital: number,
  riskPercent: number,
  entry: number,
  stopLoss: number
): number {
  const riskAmount = capital * (riskPercent / 100);
  const pipRisk = Math.abs(entry - stopLoss);
  if (pipRisk === 0) return 0;
  return riskAmount / pipRisk;
}