// ============================================================
// ff-signal-sf1 — Binance WebSocket Provider (CORRIGÉ)
// ============================================================

import WebSocket from 'ws';
import { BaseProvider, ProviderConfig, ProviderStream } from './base_provider';
import { logger } from '../../utils/logger';

export class BinanceProvider extends BaseProvider {
  private streamBuffer: string[] = [];
  private pendingSubscriptions: ProviderStream[] = [];
  private combineStreams: boolean = true;
  
  constructor(config: ProviderConfig) {
    super(config, 'binance');
  }
  
  async connect(): Promise < void > {
    return new Promise((resolve, reject) => {
      if (this.ws) {
        try { this.ws.close(); } catch {}
      }
      
      // Utiliser l'URL combinée si des streams sont déjà enregistrés
      const url = this.streamBuffer.length > 0 ?
        `${this.config.wsUrl}/stream?streams=${this.streamBuffer.join('/')}` :
        this.config.wsUrl;
      
      logger.info(`🔗 Binance connexion à ${this.config.wsUrl}`);
      
      this.ws = new WebSocket(url);
      
      this.ws.on('open', () => {
        this.connected = true;
        this.reconnectAttempts = 0;
        logger.info('🔗 Binance WebSocket connecté');
        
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
          
          // Flux combiné
          if (msg.stream && msg.data) {
            this.emit('kline', {
              symbol: msg.data.s || msg.stream.split('@')[0],
              timeframe: msg.data.k?.i || '1m',
              data: msg.data.k || msg.data,
              raw: msg,
            });
          }
          
          // Flux simple (kline)
          if (msg.k) {
            this.emit('kline', {
              symbol: msg.s,
              timeframe: msg.k.i,
              data: msg.k,
              raw: msg,
            });
          }
          
          // Trade
          if (msg.e === 'trade') {
            this.emit('tick', {
              symbol: msg.s,
              price: parseFloat(msg.p),
              volume: parseFloat(msg.q),
              direction: msg.m ? 2 : 1,
              timestamp: msg.T,
              raw: msg,
            });
          }
        } catch {}
      });
      
      this.ws.on('error', (error) => {
        logger.error('❌ Binance WebSocket error:', error.message);
        this.emit('error', error);
        reject(error);
      });
      
      this.ws.on('close', () => {
        logger.warn('⚠️  Binance WebSocket fermé');
        this.connected = false;
        this.emit('disconnected');
        this.handleReconnect();
      });
    });
  }
  
  subscribe(stream: ProviderStream): void {
    const streamType = stream.streamType === 'kline' ?
      `kline_${stream.timeframe || '1m'}` :
      'trade';
    const streamName = `${stream.symbol.toLowerCase()}@${streamType}`;
    
    if (!this.connected) {
      this.pendingSubscriptions.push(stream);
      return;
    }
    
    if (!this.subscriptions.has(streamName)) {
      this.subscriptions.add(streamName);
      
      // Envoyer la souscription
      this.ws?.send(JSON.stringify({
        method: 'SUBSCRIBE',
        params: [streamName],
        id: Date.now(),
      }));
      
      logger.info(`📡 Binance souscrit à ${streamName}`);
    }
  }
  
  unsubscribe(stream: ProviderStream): void {
    const streamType = stream.streamType === 'kline' ?
      `kline_${stream.timeframe || '1m'}` :
      'trade';
    const streamName = `${stream.symbol.toLowerCase()}@${streamType}`;
    this.subscriptions.delete(streamName);
    
    this.ws?.send(JSON.stringify({
      method: 'UNSUBSCRIBE',
      params: [streamName],
      id: Date.now(),
    }));
  }
  
  close(): void {
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
    this.connected = false;
  }
}