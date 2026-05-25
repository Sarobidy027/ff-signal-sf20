// ============================================================
// ff-signal-sf1 — Time Utilities
// ============================================================

/**
 * Retourne le timestamp actuel en millisecondes
 */
export function nowMs(): number {
  return Date.now();
}

/**
 * Retourne le timestamp actuel en secondes
 */
export function nowSec(): number {
  return Math.floor(Date.now() / 1000);
}

/**
 * Convertit un timeframe en minutes
 */
export function timeframeToMinutes(tf: string): number {
  const map: Record < string, number > = {
    '1m': 1,
    '5m': 5,
    '15m': 15,
    '30m': 30,
    '1h': 60,
    '2h': 120,
    '4h': 240,
    '1d': 1440,
    '1w': 10080,
  };
  return map[tf] || 0;
}

/**
 * Convertit un timeframe en millisecondes
 */
export function timeframeToMs(tf: string): number {
  return timeframeToMinutes(tf) * 60 * 1000;
}

/**
 * Calcule le début de la bougie pour un timestamp donné
 */
export function barStartTimestamp(timestamp: number, tf: string): number {
  const tfMs = timeframeToMs(tf);
  if (tfMs === 0) return timestamp;
  return Math.floor(timestamp / tfMs) * tfMs;
}

/**
 * Vérifie si un signal est expiré
 */
export function isExpired(expiresAt: number): boolean {
  return Date.now() > expiresAt;
}

/**
 * Retourne le temps restant en secondes
 */
export function timeRemaining(expiresAt: number): number {
  return Math.max(0, Math.floor((expiresAt - Date.now()) / 1000));
}

/**
 * Formate un timestamp en chaîne lisible
 */
export function formatTimestamp(ts: number): string {
  return new Date(ts).toISOString();
}

/**
 * Formate une durée en secondes en chaîne lisible
 */
export function formatDuration(seconds: number): string {
  if (seconds < 60) return `${seconds}s`;
  if (seconds < 3600) return `${Math.floor(seconds / 60)}m`;
  if (seconds < 86400) return `${Math.floor(seconds / 3600)}h`;
  return `${Math.floor(seconds / 86400)}d`;
}

/**
 * Vérifie si on est le week-end
 */
export function isWeekend(): boolean {
  const day = new Date().getUTCDay();
  return day === 0 || day === 6;
}

/**
 * Vérifie si l'heure actuelle est dans une plage UTC
 */
export function isInTimeRange(startHour: number, endHour: number): boolean {
  const hour = new Date().getUTCHours();
  return hour >= startHour && hour < endHour;
}

/**
 * Heures des killzones ICT (UTC)
 */
export const KILLZONES = {
  ASIAN: { start: 0, end: 3 },
  LONDON_OPEN: { start: 7, end: 9 },
  NY_AM: { start: 12, end: 14 },
  NY_PM: { start: 17, end: 19 },
};

export function isKillzoneActive(): boolean {
  for (const zone of Object.values(KILLZONES)) {
    if (isInTimeRange(zone.start, zone.end)) return true;
  }
  return false;
}