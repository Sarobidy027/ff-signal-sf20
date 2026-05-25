// ============================================================
// ff-signal-sf1 — Health Check Endpoint
// ============================================================

import { CacheService } from '../services/cache_service';
import { ConnectionPool } from '../websocket/connection_pool';
import { SignalGenerator } from '../engine/signal_generator';

export interface HealthStatus {
  healthy: boolean;
  timestamp: number;
  uptime: number;
  services: {
    redis: boolean;
    websockets: {
      itick: boolean;
      binance: boolean;
      fcs_api: boolean;
    };
    signalGenerator: boolean;
  };
  stats: {
    providersConnected: number;
    signalsGenerated: number;
    memoryUsageMB: number;
  };
}

export class HealthCheck {
  private cacheService: CacheService;
  private connectionPool: ConnectionPool;
  private signalGenerator: SignalGenerator;
  private startTime: number;
  
  constructor(
    cacheService: CacheService,
    connectionPool: ConnectionPool,
    signalGenerator: SignalGenerator
  ) {
    this.cacheService = cacheService;
    this.connectionPool = connectionPool;
    this.signalGenerator = signalGenerator;
    this.startTime = Date.now();
  }
  
  check(): HealthStatus {
    const wsStatus = this.connectionPool.getStatus();
    const genStats = this.signalGenerator.getStats();
    
    const healthy =
      this.cacheService.isConnected() &&
      wsStatus.get('itick') === true &&
      wsStatus.get('binance') === true &&
      this.signalGenerator.isRunning();
    
    const memoryUsage = process.memoryUsage();
    
    return {
      healthy,
      timestamp: Date.now(),
      uptime: Math.floor((Date.now() - this.startTime) / 1000),
      services: {
        redis: true,
        websockets: {
          itick: wsStatus.get('itick') || false,
          binance: wsStatus.get('binance') || false,
          fcs_api: wsStatus.get('fcs_api') || false,
        },
        signalGenerator: this.signalGenerator.isRunning(),
      },
      stats: {
        providersConnected: this.connectionPool.getActiveProviders().length,
        signalsGenerated: genStats.signalCount,
        memoryUsageMB: Math.round(memoryUsage.heapUsed / 1024 / 1024),
      },
    };
  }
  
  isHealthy(): boolean {
    return this.check().healthy;
  }
}