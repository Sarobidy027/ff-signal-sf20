// ============================================================
// ff-signal-sf1 — Math Utilities
// ============================================================

/**
 * Calcule la moyenne simple d'un tableau
 */
export function sma(values: number[], period ? : number): number {
  const slice = period ? values.slice(-period) : values;
  if (slice.length === 0) return 0;
  return slice.reduce((sum, v) => sum + v, 0) / slice.length;
}

/**
 * Calcule l'ATR (Average True Range)
 */
export function atr(
  highs: number[],
  lows: number[],
  closes: number[],
  period: number = 14
): number {
  if (highs.length < 2) return 0;
  const trueRanges: number[] = [];
  for (let i = 1; i < highs.length; i++) {
    const tr = Math.max(
      highs[i] - lows[i],
      Math.abs(highs[i] - closes[i - 1]),
      Math.abs(lows[i] - closes[i - 1])
    );
    trueRanges.push(tr);
  }
  return sma(trueRanges, period);
}

/**
 * Calcule l'écart-type
 */
export function standardDeviation(values: number[]): number {
  if (values.length === 0) return 0;
  const mean = sma(values);
  const squaredDiffs = values.map((v) => Math.pow(v - mean, 2));
  return Math.sqrt(squaredDiffs.reduce((sum, v) => sum + v, 0) / values.length);
}

/**
 * Calcule le Z-Score d'une valeur
 */
export function zScore(value: number, values: number[]): number {
  const mean = sma(values);
  const stdDev = standardDeviation(values);
  if (stdDev === 0) return 0;
  return (value - mean) / stdDev;
}

/**
 * Arrondit un nombre au nombre de décimales spécifié
 */
export function round(value: number, decimals: number = 5): number {
  const factor = Math.pow(10, decimals);
  return Math.round(value * factor) / factor;
}

/**
 * Calcule le retracement de Fibonacci
 */
export function fibonacciLevel(
  high: number,
  low: number,
  level: number
): number {
  const range = high - low;
  return high - range * level;
}

/**
 * Calcule le ratio risque/récompense
 */
export function riskRewardRatio(
  entry: number,
  stopLoss: number,
  takeProfit: number
): number {
  const risk = Math.abs(entry - stopLoss);
  const reward = Math.abs(takeProfit - entry);
  if (risk === 0) return 0;
  return reward / risk;
}

/**
 * Vérifie si une valeur est dans une plage
 */
export function inRange(
  value: number,
  low: number,
  high: number
): boolean {
  return value >= low && value <= high;
}

/**
 * Normalise une valeur entre 0 et 100
 */
export function normalize(value: number, min: number, max: number): number {
  if (max === min) return 50;
  return ((value - min) / (max - min)) * 100;
}

/**
 * Calcule la moyenne mobile exponentielle
 */
export function ema(values: number[], period: number): number {
  if (values.length === 0) return 0;
  const k = 2 / (period + 1);
  let ema = values[0];
  for (let i = 1; i < values.length; i++) {
    ema = values[i] * k + ema * (1 - k);
  }
  return ema;
}