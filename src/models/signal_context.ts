// ============================================================
// ff-signal-sf1 — Signal Context Model
// ============================================================

import { Candle } from '../types/native_types';

export interface SignalContext {
  symbol: string;
  timeframe: string;
  timestamp: number;
  recentCandles: Candle[];
  atr: number;
  volumeSMA: number;
  lastSwingHigh ? : number;
  lastSwingLow ? : number;
  trendDirection: 'up' | 'down' | 'sideways';
  volatilityRegime: 'low' | 'normal' | 'high';
  volumeRegime: 'low' | 'normal' | 'high';
  isKillzone: boolean;
  isWeekend: boolean;
}

export function createSignalContext(data: Partial < SignalContext > ): SignalContext {
  return {
    symbol: data.symbol || '',
    timeframe: data.timeframe || '',
    timestamp: data.timestamp || Date.now(),
    recentCandles: data.recentCandles || [],
    atr: data.atr || 0,
    volumeSMA: data.volumeSMA || 0,
    lastSwingHigh: data.lastSwingHigh,
    lastSwingLow: data.lastSwingLow,
    trendDirection: data.trendDirection || 'sideways',
    volatilityRegime: data.volatilityRegime || 'normal',
    volumeRegime: data.volumeRegime || 'normal',
    isKillzone: data.isKillzone || false,
    isWeekend: data.isWeekend || false,
  };
}