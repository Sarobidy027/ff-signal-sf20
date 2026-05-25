// ============================================================
// ff-signal-sf1 — Rate Limiter
// ============================================================

import { Request, Response, NextFunction } from 'express';

interface RateLimitEntry {
    count: number;
    resetAt: number;
}

const store = new Map<string, RateLimitEntry>();

const WINDOW_MS = 60 * 1000;
const MAX_REQUESTS = 100;

// Nettoyage périodique
setInterval(() => {
    const now = Date.now();
    for (const [key, entry] of store.entries()) {
        if (now > entry.resetAt) {
            store.delete(key);
        }
    }
}, 60 * 1000);

export function rateLimiter(req: Request, res: Response, next: NextFunction): void {
    const key = req.ip || req.socket.remoteAddress || 'unknown';
    const now = Date.now();

    const entry = store.get(key);

    if (!entry || now > entry.resetAt) {
        store.set(key, { count: 1, resetAt: now + WINDOW_MS });
        next();
        return;
    }

    if (entry.count >= MAX_REQUESTS) {
        res.status(429).json({
            error: 'Too Many Requests',
            retryAfter: Math.ceil((entry.resetAt - now) / 1000),
        });
        return;
    }

    entry.count++;
    next();
}