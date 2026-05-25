// ============================================================
// ff-signal-sf1 — Logger (Pino)
// ============================================================

import pino from 'pino';

const level = process.env.LOG_LEVEL || 'info';
const isProduction = process.env.NODE_ENV === 'production';

export const logger = pino({
  level,
  ...(isProduction ?
    {} :
    {
      transport: {
        target: 'pino-pretty',
        options: {
          colorize: true,
          translateTime: 'HH:MM:ss',
          ignore: 'pid,hostname',
        },
      },
    }),
  timestamp: pino.stdTimeFunctions.isoTime,
});