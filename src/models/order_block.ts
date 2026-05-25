// ============================================================
// ff-signal-sf1 — Order Block Model
// ============================================================

export interface OrderBlock {
  symbol: string;
  timeframe: string;
  obType: 'bullish' | 'bearish' | 'breaker_bullish' | 'breaker_bearish' | 'rejection_bullish' | 'rejection_bearish' | 'vacuum';
  high: number;
  low: number;
  open: number;
  close: number;
  timestamp: number;
  mitigated: boolean;
  broken: boolean;
}

export function createOrderBlock(data: Partial < OrderBlock > ): OrderBlock {
  return {
    symbol: data.symbol || '',
    timeframe: data.timeframe || '',
    obType: data.obType || 'bullish',
    high: data.high || 0,
    low: data.low || 0,
    open: data.open || 0,
    close: data.close || 0,
    timestamp: data.timestamp || Date.now(),
    mitigated: data.mitigated || false,
    broken: data.broken || false,
  };
}

export function isPriceInOB(ob: OrderBlock, price: number): boolean {
  return price >= ob.low && price <= ob.high;
}

export function obRange(ob: OrderBlock): number {
  return ob.high - ob.low;
}

export function obMidpoint(ob: OrderBlock): number {
  return (ob.high + ob.low) / 2;
}