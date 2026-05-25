// ============================================================
// ff-signal-sf1 — Signal Model
// ============================================================

import { Signal } from '../types/native_types';

export type SignalModel = Signal;

export function createSignal(data: Partial < Signal > ): Signal {
  return {
    id: data.id || crypto.randomUUID(),
    symbol: data.symbol || '',
    direction: data.direction || 'NEUTRAL',
    entryPrice: data.entryPrice || 0,
    stopLoss: data.stopLoss || 0,
    takeProfit: data.takeProfit || 0,
    riskRewardRatio: data.riskRewardRatio || 0,
    score: data.score || 0,
    confidence: data.confidence || 'standard',
    strategiesAligned: data.strategiesAligned || [],
    toolsTriggered: data.toolsTriggered || [],
    timeframe: data.timeframe || '',
    timestamp: data.timestamp || Date.now(),
    expiresAt: data.expiresAt || Date.now() + 300000,
    tag: data.tag || '1of3',
    metadata: data.metadata,
  };
}

export function isExpired(signal: Signal): boolean {
  return Date.now() > signal.expiresAt;
}

export function getTimeRemaining(signal: Signal): number {
  return Math.max(0, signal.expiresAt - Date.now());
}

export function formatSignal(signal: Signal): string {
  const rr = signal.riskRewardRatio.toFixed(2);
  const score = signal.score.toFixed(1);
  const timeLeft = Math.floor(getTimeRemaining(signal) / 1000);
  return `[${signal.tag}] ${signal.symbol} ${signal.direction} | Score: ${score}% | R:R 1:${rr} | Expire dans ${timeLeft}s`;
}