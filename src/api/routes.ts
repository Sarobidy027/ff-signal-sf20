// ============================================================
// ff-signal-sf1 — Routes API
// ============================================================

import { Application, Request, Response } from 'express';
import { WebSocketServer } from 'ws';
import { authMiddleware, optionalAuth } from './dependencies';
import { rateLimiter } from './rate_limiter';
import { SignalService } from '../services/signal_service';
import { HealthCheck } from '../monitoring/health_check';
import { Metrics } from '../monitoring/metrics';
import { SignalGenerator } from '../engine/signal_generator';
import { setupWebSocket } from './endpoints/ws';
import { logger } from '../utils/logger';

export function setupRoutes(
  app: Application,
  wss: WebSocketServer,
  signalService: SignalService,
  healthCheck: HealthCheck,
  metrics: Metrics,
  signalGenerator: SignalGenerator
): void {
  // Rate limiter sur toutes les routes API
  app.use('/api', rateLimiter);
  
  // --- Santé ---
  app.get('/health', (_req: Request, res: Response) => {
    const status = healthCheck.check();
    res.status(status.healthy ? 200 : 503).json(status);
  });
  
  // --- Métriques ---
  app.get('/metrics', (_req: Request, res: Response) => {
    res.json(metrics.get());
  });
  
  // --- Signaux ---
  app.get('/api/signals', optionalAuth, async (req: Request, res: Response) => {
    try {
      const filters = {
        tag: req.query.tag as string | undefined,
        symbol: req.query.symbol as string | undefined,
        direction: req.query.direction as string | undefined,
        timeframe: req.query.timeframe as string | undefined,
        minScore: req.query.minScore ? parseFloat(req.query.minScore as string) : undefined,
        minRR: req.query.minRR ? parseFloat(req.query.minRR as string) : undefined,
        limit: req.query.limit ? parseInt(req.query.limit as string, 10) : 100,
        offset: req.query.offset ? parseInt(req.query.offset as string, 10) : 0,
      };
      
      const signals = await signalService.getSignals(filters);
      res.json({ total: signals.length, signals });
    } catch (error: any) {
      logger.error('Error fetching signals:', error.message);
      res.status(500).json({ error: 'Failed to fetch signals' });
    }
  });
  
  app.get('/api/signals/active', optionalAuth, async (_req: Request, res: Response) => {
    try {
      const signals = await signalService.getActiveSignals();
      res.json({ total: signals.length, signals });
    } catch (error: any) {
      res.status(500).json({ error: 'Failed to fetch active signals' });
    }
  });
  
  app.get('/api/signals/stats', optionalAuth, async (_req: Request, res: Response) => {
    try {
      const stats = await signalService.getStats();
      res.json(stats);
    } catch (error: any) {
      res.status(500).json({ error: 'Failed to fetch stats' });
    }
  });
  
  // --- Contrôle ---
  app.get('/api/status', optionalAuth, (_req: Request, res: Response) => {
    res.json({
      running: signalGenerator.isRunning(),
      connections: signalGenerator.getConnectionStatus(),
      uptime: process.uptime(),
    });
  });
  
  // --- WebSocket ---
  setupWebSocket(wss, signalService);
  
  // --- 404 ---
  app.use((_req: Request, res: Response) => {
    res.status(404).json({ error: 'Not found' });
  });
}