// ============================================================
// ff-signal-sf1 — Logging Configuration
// ============================================================

export interface LoggingConfig {
  level: string;
  pretty: boolean;
  timestamp: boolean;
}

export function getLoggingConfig(): LoggingConfig {
  return {
    level: process.env.LOG_LEVEL || 'info',
    pretty: process.env.NODE_ENV !== 'production',
    timestamp: true,
  };
}