// ============================================================
// ff-signal-sf1 — FVG Model
// ============================================================

export interface FVG {
  symbol: string;
  timeframe: string;
  fvgType: 'bullish' | 'bearish' | 'ifvg_bullish' | 'ifvg_bearish';
  top: number;
  bottom: number;
  timestamp: number;
  filled: boolean;
}

export function createFVG(data: Partial < FVG > ): FVG {
  return {
    symbol: data.symbol || '',
    timeframe: data.timeframe || '',
    fvgType: data.fvgType || 'bullish',
    top: data.top || 0,
    bottom: data.bottom || 0,
    timestamp: data.timestamp || Date.now(),
    filled: data.filled || false,
  };
}

export function isPriceInFVG(fvg: FVG, price: number): boolean {
  return price >= fvg.bottom && price <= fvg.top;
}

export function fvgWidth(fvg: FVG): number {
  return fvg.top - fvg.bottom;
}