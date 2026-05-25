// ============================================================
// ff-signal-sf1 — Swing Point Model
// ============================================================

export interface SwingPoint {
  symbol: string;
  timeframe: string;
  timestamp: number;
  price: number;
  swingType: 'high' | 'low';
  strength: number;
}

export function createSwingPoint(data: Partial < SwingPoint > ): SwingPoint {
  return {
    symbol: data.symbol || '',
    timeframe: data.timeframe || '',
    timestamp: data.timestamp || Date.now(),
    price: data.price || 0,
    swingType: data.swingType || 'high',
    strength: data.strength || 0,
  };
}

export function swingDistance(sw1: SwingPoint, sw2: SwingPoint): number {
  return Math.abs(sw1.price - sw2.price);
}

export function isHigherHigh(prev: SwingPoint, current: SwingPoint): boolean {
  return current.swingType === 'high' && current.price > prev.price;
}

export function isLowerLow(prev: SwingPoint, current: SwingPoint): boolean {
  return current.swingType === 'low' && current.price < prev.price;
}