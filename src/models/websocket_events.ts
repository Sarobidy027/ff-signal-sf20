// ============================================================
// ff-signal-sf1 — WebSocket Events Model
// ============================================================

export type WSEventType = |
  'tick' |
  'candle' |
  'orderbook' |
  'signal' |
  'error' |
  'heartbeat' |
  'subscribe' |
  'unsubscribe' |
  'connection_status';

export interface WSEvent {
  type: WSEventType;
  provider: string;
  symbol: string;
  data: any;
  timestamp: number;
}

export function createWSEvent(
  type: WSEventType,
  provider: string,
  symbol: string,
  data: any
): WSEvent {
  return {
    type,
    provider,
    symbol,
    data,
    timestamp: Date.now(),
  };
}

export interface WSSubscription {
  provider: string;
  symbol: string;
  timeframe: string;
  streamType: 'tick' | 'kline' | 'depth' | 'quote';
}

export function createSubscription(
  provider: string,
  symbol: string,
  timeframe: string,
  streamType: 'tick' | 'kline' | 'depth' | 'quote' = 'tick'
): WSSubscription {
  return { provider, symbol, timeframe, streamType };
}