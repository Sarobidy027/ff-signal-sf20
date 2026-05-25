// ============================================================
// ff-signal-sf1 — FCS API WebSocket Provider (CORRIGÉ)
// ============================================================

import WebSocket from 'ws';
import { BaseProvider, ProviderConfig, ProviderStream } from './base_provider';
import { logger } from '../../utils/logger';

export class FCSProvider extends BaseProvider {
  private pendingSubscriptions: ProviderStream[] = [];
  
  constructor(config: ProviderConfig) {
    super(config, 'fcs_api');
  }
  
  async connect(): Promise < void > {
    return new Promise((resolve, reject) => {
      if (this.ws) {
        try { this.ws.close(); } catch {}
      }
      
      const key = this.config.key || '9AIcg2dzqrIsfIK0DiBSDy';
      const url = `${this.config.wsUrl}?access_key=${key}`;
      logger.info(`🔗 FCS API connexion à ${this.config.wsUrl}`);
      
      this.ws = new WebSocket(url);
      
      this.ws.on('open', () => {
        this.connected = true;
        this.reconnectAttempts = 0;
        logger.info('🔗 FCS API WebSocket connecté');
        
        // Souscrire aux symboles en attente
        for (const sub of this.pendingSubscriptions) {
          this.subscribe(sub);
        }
        this.pendingSubscriptions = [];
        
        this.emit('connected');
        resolve();
      });
      
      this.ws.on('message', (data: WebSocket.Data) => {
        try {
          const msg = JSON.parse(data.toString());
          
          if (msg.type === 'price' && msg.symbol && msg.prices) {
            this.emit('candle', {
              symbol: msg.symbol,
              prices: {
                open: msg.prices.o,
                high: msg.prices.h,
                low: msg.prices.l,
                close: msg.prices.c,
                volume: msg.prices.v,
              },
              raw: msg,
            });
          }
        } catch {}
      });
      
      this.ws.on('error', (error) => {
        logger.error('❌ FCS API WebSocket error:', error.message);
        this.emit('error', error);
        reject(error);
      });
      
      this.ws.on('close', () => {
        logger.warn('⚠️  FCS API WebSocket fermé');
        this.connected = false;
        this.emit('disconnected');
        this.handleReconnect();
      });
    });
  }
  
  subscribe(stream: ProviderStream): void {
    const subKey = `${stream.symbol}:${stream.timeframe || '60'}`;
    
    if (!this.connected) {
      this.pendingSubscriptions.push(stream);
      return;
    }
    
    if (!this.subscriptions.has(subKey)) {
      this.subscriptions.add(subKey);
      this.ws?.send(JSON.stringify({
        type: 'subscribe',
        symbol: stream.symbol,
        timeframe: stream.timeframe || '60',
      }));
      logger.info(`📡 FCS API souscrit à ${subKey}`);
    }
  }
  
  unsubscribe(stream: ProviderStream): void {
    const subKey = `${stream.symbol}:${stream.timeframe || '60'}`;
    this.subscriptions.delete(subKey);
  }
  
  close(): void {
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
    this.connected = false;
  }
}