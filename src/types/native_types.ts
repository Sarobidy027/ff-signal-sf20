// ============================================================
// ff-signal-sf1 — Types partagés (miroir TypeScript des structs Rust)
// ============================================================

export interface Candle {
  symbol: string;
  timeframe: string;
  timestamp: number;
  open: number;
  high: number;
  low: number;
  close: number;
  volume: number;
  bid ? : number;
  ask ? : number;
  tickCount ? : number;
}

export interface Tick {
  symbol: string;
  provider: string;
  timestamp: number;
  price: number;
  volume: number;
  direction ? : number;
  bid ? : number;
  ask ? : number;
}

export interface OrderBookLevel {
  price: number;
  volume: number;
}

export interface OrderBook {
  symbol: string;
  timestamp: number;
  bids: OrderBookLevel[];
  asks: OrderBookLevel[];
}

export interface Signal {
  id: string;
  symbol: string;
  direction: 'LONG' | 'SHORT' | 'NEUTRAL';
  entryPrice: number;
  stopLoss: number;
  takeProfit: number;
  riskRewardRatio: number;
  score: number;
  confidence: string;
  strategiesAligned: string[];
  toolsTriggered: string[];
  timeframe: string;
  timestamp: number;
  expiresAt: number;
  tag: string;
  metadata ? : string;
}

export interface SwingPoint {
  symbol: string;
  timeframe: string;
  timestamp: number;
  price: number;
  swingType: 'high' | 'low';
}

export interface PerformanceStats {
  totalSignals: number;
  highConfidenceSignals: number;
  confirmedSignals: number;
  standardSignals: number;
  weekendSignals: number;
  signalsPerMinute: number;
  avgScore: number;
  avgRiskReward: number;
  uptimeSeconds: number;
}

export type SignalTag = '3of3' | '2of3' | '1of3' | 'weekend';

export type StrategyName = 'ICT' | 'VSA' | 'OrderFlow';

export type AssetClass = 'forex' | 'metal' | 'crypto';

export type ProviderName = 'itick' | 'binance' | 'fcs_api';