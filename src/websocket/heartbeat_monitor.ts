// ============================================================
// ff-signal-sf1 — Heartbeat Monitor (surveillance santé WS)
// ============================================================

import { ConnectionPool } from './connection_pool';
import { logger } from '../utils/logger';

interface HeartbeatStatus {
  provider: string;
  lastPing: number;
  lastPong: number;
  missedHeartbeats: number;
  healthy: boolean;
}

export class HeartbeatMonitor {
  private connectionPool: ConnectionPool;
  private statuses: Map < string, HeartbeatStatus > = new Map();
  private interval: NodeJS.Timeout | null = null;
  private readonly checkIntervalMs: number = 30000;
  private readonly maxMissedHeartbeats: number = 3;
  
  constructor(connectionPool: ConnectionPool) {
    this.connectionPool = connectionPool;
    
    const providers = ['itick', 'binance', 'fcs_api'];
    for (const provider of providers) {
      this.statuses.set(provider, {
        provider,
        lastPing: 0,
        lastPong: 0,
        missedHeartbeats: 0,
        healthy: true,
      });
    }
  }
  
  start(): void {
    this.interval = setInterval(() => this.checkAll(), this.checkIntervalMs);
    logger.info('💓 Heartbeat monitor started');
  }
  
  stop(): void {
    if (this.interval) {
      clearInterval(this.interval);
      this.interval = null;
    }
    logger.info('💓 Heartbeat monitor stopped');
  }
  
  recordPong(provider: string): void {
    const status = this.statuses.get(provider);
    if (status) {
      status.lastPong = Date.now();
      status.missedHeartbeats = 0;
      status.healthy = true;
    }
  }
  
  private checkAll(): void {
    const now = Date.now();
    const activeProviders = this.connectionPool.getActiveProviders();
    
    for (const [provider, status] of this.statuses) {
      status.lastPing = now;
      
      if (!activeProviders.includes(provider)) {
        status.missedHeartbeats++;
        if (status.missedHeartbeats >= this.maxMissedHeartbeats) {
          status.healthy = false;
          logger.warn(`⚠️  ${provider} heartbeat missed (${status.missedHeartbeats}/${this.maxMissedHeartbeats})`);
        }
      } else {
        status.missedHeartbeats = 0;
        status.healthy = true;
      }
    }
  }
  
  getStatus(): Map < string, HeartbeatStatus > {
    return new Map(this.statuses);
  }
  
  isHealthy(provider: string): boolean {
    return this.statuses.get(provider)?.healthy ?? false;
  }
  
  areAllHealthy(): boolean {
    return Array.from(this.statuses.values()).every((s) => s.healthy);
  }
}