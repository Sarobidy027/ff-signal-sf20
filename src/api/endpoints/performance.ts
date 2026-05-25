// ============================================================
// ff-signal-sf1 — Performance Endpoints
// ============================================================

import { Router, Request, Response } from 'express';
import { optionalAuth } from '../dependencies';
import { SignalService } from '../../services/signal_service';

export function createPerformanceRouter(signalService: SignalService): Router {
  const router = Router();
  
  router.get('/performance/summary', optionalAuth, async (_req: Request, res: Response) => {
    try {
      const stats = await signalService.getStats();
      res.json(stats);
    } catch (error: any) {
      res.status(500).json({ error: 'Failed to fetch performance summary' });
    }
  });
  
  router.get('/performance/by-symbol', optionalAuth, async (_req: Request, res: Response) => {
    try {
      const breakdown = await signalService.getPerformanceBySymbol();
      res.json(breakdown);
    } catch (error: any) {
      res.status(500).json({ error: 'Failed to fetch symbol performance' });
    }
  });
  
  router.get('/performance/by-strategy', optionalAuth, async (_req: Request, res: Response) => {
    try {
      const breakdown = await signalService.getPerformanceByStrategy();
      res.json(breakdown);
    } catch (error: any) {
      res.status(500).json({ error: 'Failed to fetch strategy performance' });
    }
  });
  
  return router;
}