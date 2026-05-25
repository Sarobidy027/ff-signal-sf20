// ============================================================
// ff-signal-sf1 — Signals Endpoints
// ============================================================

import { Router, Request, Response } from 'express';
import { optionalAuth } from '../dependencies';
import { SignalService } from '../../services/signal_service';
import { Signal } from '../../types/native_types';

export function createSignalsRouter(signalService: SignalService): Router {
  const router = Router();
  
  // Récupérer les signaux avec filtres
  router.get('/signals', optionalAuth, async (req: Request, res: Response) => {
    try {
      const filters = {
        tag: req.query.tag as string,
        symbol: req.query.symbol as string,
        direction: req.query.direction as string,
        timeframe: req.query.timeframe as string,
        strategy: req.query.strategy as string,
        minScore: req.query.minScore ? parseInt(req.query.minScore as string) : undefined,
        minRR: req.query.minRR ? parseFloat(req.query.minRR as string) : undefined,
        from: req.query.from ? parseInt(req.query.from as string) : undefined,
        to: req.query.to ? parseInt(req.query.to as string) : undefined,
        limit: req.query.limit ? parseInt(req.query.limit as string) : 100,
        offset: req.query.offset ? parseInt(req.query.offset as string) : 0,
      };
      
      const result = await signalService.querySignals(filters);
      res.json(result);
    } catch (error: any) {
      res.status(500).json({ error: 'Failed to fetch signals' });
    }
  });
  
  // Signaux actifs (non expirés)
  router.get('/signals/active', optionalAuth, async (_req: Request, res: Response) => {
    try {
      const signals = await signalService.getActiveSignals();
      res.json({ count: signals.length, signals });
    } catch (error: any) {
      res.status(500).json({ error: 'Failed to fetch active signals' });
    }
  });
  
  // Statistiques
  router.get('/signals/stats', optionalAuth, async (_req: Request, res: Response) => {
    try {
      const stats = await signalService.getStats();
      res.json(stats);
    } catch (error: any) {
      res.status(500).json({ error: 'Failed to fetch stats' });
    }
  });
  
  // Détail d'un signal
  router.get('/signals/:id', optionalAuth, async (req: Request, res: Response) => {
    try {
      const signal = await signalService.getSignalById(req.params.id);
      if (!signal) {
        res.status(404).json({ error: 'Signal not found' });
        return;
      }
      res.json(signal);
    } catch (error: any) {
      res.status(500).json({ error: 'Failed to fetch signal' });
    }
  });
  
  return router;
}