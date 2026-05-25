// ============================================================
// ff-signal-sf1 — Reconnect Manager
// ============================================================

import { EventEmitter } from 'events';
import { logger } from '../utils/logger';

interface ReconnectEntry {
  provider: string;
  attempts: number;
  maxAttempts: number;
  baseDelay: number;
  maxDelay: number;
  connected: boolean;
  lastAttempt: number;
}

export class ReconnectManager extends EventEmitter {
  private entries: Map < string, ReconnectEntry > = new Map();
  
  constructor() {
    super();
  }
  
  register(provider: string, maxAttempts: number = 50, baseDelay: number = 1000): void {
    this.entries.set(provider, {
      provider,
      attempts: 0,
      maxAttempts,
      baseDelay,
      maxDelay: 30000,
      connected: false,
      lastAttempt: 0,
    });
  }
  
  markConnected(provider: string): void {
    const entry = this.entries.get(provider);
    if (entry) {
      entry.connected = true;
      entry.attempts = 0;
      entry.lastAttempt = Date.now();
    }
  }
  
  markDisconnected(provider: string): void {
    const entry = this.entries.get(provider);
    if (entry) {
      entry.connected = false;
    }
  }
  
  getRetryDelay(provider: string): number | null {
    const entry = this.entries.get(provider);
    if (!entry || entry.connected) return null;
    if (entry.attempts >= entry.maxAttempts) return null;
    
    const delay = Math.min(
      entry.baseDelay * Math.pow(2, entry.attempts),
      entry.maxDelay
    );
    
    entry.attempts++;
    entry.lastAttempt = Date.now();
    
    logger.info(`🔄 Reconnect ${provider} attempt ${entry.attempts}/${entry.maxAttempts} in ${delay}ms`);
    return delay;
  }
  
  shouldReconnect(provider: string): boolean {
    const entry = this.entries.get(provider);
    if (!entry) return false;
    return !entry.connected && entry.attempts < entry.maxAttempts;
  }
  
  getStatus(provider: string): ReconnectEntry | undefined {
    return this.entries.get(provider);
  }
  
  getAllStatus(): Map < string, ReconnectEntry > {
    return new Map(this.entries);
  }
  
  reset(provider: string): void {
    const entry = this.entries.get(provider);
    if (entry) {
      entry.attempts = 0;
    }
  }
}