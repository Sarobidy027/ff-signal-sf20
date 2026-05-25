// ============================================================
// ff-signal-sf1 — Signal Service (métier)
// ============================================================

import { EventEmitter } from 'events';
import { CacheService } from './cache_service';
import { PersistenceService } from './persistence_service';
import { Signal, PerformanceStats } from '../types/native_types';
import { logger } from '../utils/logger';

export interface SignalFilters {
  tag ? : string;
  symbol ? : string;
  direction ? : string;
  timeframe ? : string;
  strategy ? : string;
  minScore ? : number;
  minRR ? : number;
  from ? : number;
  to ? : number;
  limit ? : number;
  offset ? : number;
}

export class SignalService extends EventEmitter {
  private cacheService: CacheService;
  private persistenceService: PersistenceService;
  private startTime: number;
  
  constructor(cacheService: CacheService, persistenceService: PersistenceService) {
    super();
    this.cacheService = cacheService;
    this.persistenceService = persistenceService;
    this.startTime = Date.now();
  }
  
  async saveSignal(signal: Signal): Promise < void > {
    await this.persistenceService.saveSignal(signal);
    this.emit('new_signal', signal);
  }
  
  async getSignals(filters: SignalFilters): Promise < Signal[] > {
    let signals = await this.persistenceService.getSignals(
      filters.limit || 100,
      filters.offset || 0
    );
    
    if (filters.symbol) {
      signals = signals.filter((s) => s.symbol === filters.symbol);
    }
    if (filters.direction) {
      signals = signals.filter((s) => s.direction === filters.direction);
    }
    if (filters.timeframe) {
      signals = signals.filter((s) => s.timeframe === filters.timeframe);
    }
    if (filters.tag) {
      signals = signals.filter((s) => s.tag === filters.tag);
    }
    if (filters.minScore) {
      signals = signals.filter((s) => s.score >= filters.minScore!);
    }
    if (filters.minRR) {
      signals = signals.filter((s) => s.riskRewardRatio >= filters.minRR!);
    }
    
    return signals;
  }
  
  async getActiveSignals(): Promise < Signal[] > {
    const cached = await this.cacheService.getActiveSignals();
    if (cached.length > 0) return cached;
    
    const recent = this.persistenceService.getRecentSignals(5);
    return recent.filter((s) => s.expiresAt > Date.now());
  }
  
  async getSignalById(id: string): Promise < Signal | null > {
    return this.persistenceService.getSignalById(id);
  }
  
  async getStats(): Promise < PerformanceStats > {
    const stats = this.persistenceService.getStats();
    const uptime = (Date.now() - this.startTime) / 1000;
    const signalsPerMinute = uptime > 0 ? stats.total / (uptime / 60) : 0;
    
    return {
      totalSignals: stats.total,
      highConfidenceSignals: stats.byTag['3of3'] || 0,
      confirmedSignals: stats.byTag['2of3'] || 0,
      standardSignals: stats.byTag['1of3'] || 0,
      weekendSignals: stats.byTag['weekend'] || 0,
      signalsPerMinute,
      avgScore: stats.avgScore,
      avgRiskReward: stats.avgRR,
      uptimeSeconds: uptime,
    };
  }
  
  async getPerformanceBySymbol() {
    return this.persistenceService.getStats().bySymbol;
  }
  
  async getPerformanceByStrategy() {
    const stats = this.persistenceService.getStats();
    return stats.byTag;
  }
  
  async querySignals(filters: SignalFilters) {
    const signals = await this.getSignals(filters);
    return {
      total: signals.length,
      signals,
      filters,
    };
  }
  
  onNewSignal(callback: (signal: Signal) => void): void {
    this.on('new_signal', callback);
  }
}