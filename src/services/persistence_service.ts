// ============================================================
// ff-signal-sf1 — Persistence Service (sauvegarde historique)
// ============================================================

import { CacheService } from './cache_service';
import { Signal } from '../types/native_types';
import { logger } from '../utils/logger';

export class PersistenceService {
  private cacheService: CacheService;
  private signalHistory: Signal[] = [];
  private maxHistorySize: number = 10000;
  
  constructor(cacheService: CacheService) {
    this.cacheService = cacheService;
  }
  
  async saveSignal(signal: Signal): Promise < void > {
    // Sauvegarder dans le cache
    await this.cacheService.cacheSignal(signal);
    
    // Ajouter à l'historique en mémoire
    this.signalHistory.push(signal);
    if (this.signalHistory.length > this.maxHistorySize) {
      this.signalHistory = this.signalHistory.slice(-this.maxHistorySize);
    }
  }
  
  async getSignals(limit: number = 100, offset: number = 0): Promise < Signal[] > {
    return this.signalHistory
      .slice()
      .reverse()
      .slice(offset, offset + limit);
  }
  
  async getSignalById(id: string): Promise < Signal | null > {
    const cached = await this.cacheService.getCachedSignal(id);
    if (cached) return cached;
    
    return this.signalHistory.find((s) => s.id === id) || null;
  }
  
  getSignalsBySymbol(symbol: string): Signal[] {
    return this.signalHistory.filter((s) => s.symbol === symbol);
  }
  
  getSignalsByTag(tag: string): Signal[] {
    return this.signalHistory.filter((s) => s.tag === tag);
  }
  
  getSignalsByTimeframe(timeframe: string): Signal[] {
    return this.signalHistory.filter((s) => s.timeframe === timeframe);
  }
  
  getSignalsByDirection(direction: string): Signal[] {
    return this.signalHistory.filter((s) => s.direction === direction);
  }
  
  getRecentSignals(minutes: number = 60): Signal[] {
    const cutoff = Date.now() - minutes * 60 * 1000;
    return this.signalHistory.filter((s) => s.timestamp > cutoff);
  }
  
  getStats() {
    const total = this.signalHistory.length;
    const wins = 0;
    const losses = 0;
    const avgScore = total > 0 ?
      this.signalHistory.reduce((sum, s) => sum + s.score, 0) / total :
      0;
    const avgRR = total > 0 ?
      this.signalHistory.reduce((sum, s) => sum + s.riskRewardRatio, 0) / total :
      0;
    
    const bySymbol: Record < string, number > = {};
    const byTimeframe: Record < string, number > = {};
    const byTag: Record < string, number > = {};
    
    for (const signal of this.signalHistory) {
      bySymbol[signal.symbol] = (bySymbol[signal.symbol] || 0) + 1;
      byTimeframe[signal.timeframe] = (byTimeframe[signal.timeframe] || 0) + 1;
      byTag[signal.tag] = (byTag[signal.tag] || 0) + 1;
    }
    
    return { total, wins, losses, avgScore, avgRR, bySymbol, byTimeframe, byTag };
  }
  
  clearHistory(): void {
    this.signalHistory = [];
    logger.info('🧹 Signal history cleared');
  }
}