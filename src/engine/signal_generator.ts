// ============================================================
// ff-signal-sf1 — Signal Generator (orchestrateur principal)
// ============================================================

import { EventEmitter } from 'events';
import { Config } from '../core/config_loader';
import { WebSocketManager } from '../core/websocket_manager';
import { SignalService } from '../services/signal_service';
import { Signal } from '../types/native_types';
import { processTick, isInitialized } from '../native_bridge';
import { logger } from '../utils/logger';

export class SignalGenerator extends EventEmitter {
  private config: Config;
  private wsManager: WebSocketManager;
  private signalService: SignalService;
  private running: boolean = false;
  private signalCount: number = 0;
  private startTime: number = 0;
  
  constructor(config: Config, wsManager: WebSocketManager, signalService: SignalService) {
    super();
    this.config = config;
    this.wsManager = wsManager;
    this.signalService = signalService;
  }
  
  async start(): Promise < void > {
    this.running = true;
    this.startTime = Date.now();
    logger.info('🎯 Signal Generator started');
    
    // Écouter les signaux natifs
    if (isInitialized()) {
      logger.info('🦀 Using native Rust engine for signal generation');
    } else {
      logger.info('📝 Using TypeScript fallback engine');
    }
    
    this.emit('started');
  }
  
  async stop(): Promise < void > {
    this.running = false;
    logger.info(`🛑 Signal Generator stopped. Total signals: ${this.signalCount}`);
    this.emit('stopped');
  }
  
  isRunning(): boolean {
    return this.running;
  }
  
  getConnectionStatus(): Record < string, boolean > {
    const status = this.wsManager.getConnectionStatus();
    const result: Record < string, boolean > = {};
    for (const [key, value] of status.entries()) {
      result[key] = value;
    }
    return result;
  }
  
  async processIncomingData(
    symbol: string,
    timeframe: string,
    rawData: any,
    provider: string
  ): Promise < Signal | null > {
    if (!this.running) return null;
    
    try {
      let signal: Signal | null = null;
      
      if (isInitialized()) {
        signal = processTick(symbol, timeframe, JSON.stringify(rawData));
      }
      
      if (signal) {
        await this.onSignalGenerated(signal);
      }
      
      return signal;
    } catch (error: any) {
      logger.error(`Error processing ${symbol}/${timeframe}:`, error.message);
      return null;
    }
  }
  
  private async onSignalGenerated(signal: Signal): Promise < void > {
    this.signalCount++;
    await this.signalService.saveSignal(signal);
    this.emit('signal', signal);
    logger.info(
      `📊 Signal #${this.signalCount}: ${signal.symbol} ${signal.direction} ` +
      `[${signal.tag}] score=${signal.score}% rr=${signal.riskRewardRatio.toFixed(2)}`
    );
  }
  
  getStats() {
    const uptime = (Date.now() - this.startTime) / 1000;
    return {
      running: this.running,
      signalCount: this.signalCount,
      signalsPerMinute: uptime > 0 ? (this.signalCount / (uptime / 60)).toFixed(2) : '0',
      uptimeMinutes: (uptime / 60).toFixed(1),
      engineType: isInitialized() ? 'Rust' : 'TypeScript',
    };
  }
}