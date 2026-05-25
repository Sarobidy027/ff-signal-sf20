// ============================================================
// ff-signal-sf1 — iTick WebSocket Provider (AVEC CLÉ API)
// ============================================================

import WebSocket from 'ws';
import { BaseProvider, ProviderConfig, ProviderStream } from './base_provider';
import { logger } from '../../utils/logger';

export class ITickProvider extends BaseProvider {
  private pendingSubscriptions: ProviderStream[] = [];
  private apiKey: string;
  
  constructor(config: ProviderConfig) {
    super(config, 'itick');
    this.apiKey = config.key || 'bc6ade71f8cd4afda3bfec093337e659eebcc359ab624c27965db9ea532dd297';
  }
  
  async connect(): Promise < void > {
    return new Promise((resolve, reject) => {
      if (this.ws) {
        try { this.ws.close(); } catch {}
      }
      
      // Ajouter la clé API dans l'URL
      const url = `${this.config.wsUrl}?api_key=${this.apiKey}`;
      logger.info(`🔗 iTick connexion à ${this.config.wsUrl}`);
      
      const ws = new WebSocket(url);
      this.ws = ws;
      
      const connectionTimeout = setTimeout(() => {
        logger.error('❌ iTick timeout connexion (15s)');
        ws.close();
        reject(new Error('iTick connection timeout'));
      }, 15000);
      
      ws.on('open', () => {
        clearTimeout(connectionTimeout);
        this.connected = true;
        this.reconnectAttempts = 0;
        logger.info('🔗 iTick WebSocket connecté');
        
        // Souscrire aux symboles en attente
        for (const sub of this.pendingSubscriptions) {
          this.subscribe(sub);
        }
        this.pendingSubscriptions = [];
        
        this.emit('connected');
        resolve();
      });
      
      ws.on('message', (data: WebSocket.Data) => {
        try {
          const msg = JSON.parse(data.toString());
          if (msg.s && msg.ld !== undefined) {
            this.emit('tick', {
              symbol: msg.s,
              price: msg.ld,
              volume: msg.v || 0,
              direction: msg.d,
              bid: msg.b,
              ask: msg.a,
              timestamp: msg.t,
              raw: msg,
            });
          }
        } catch {}
      });
      
      ws.on('error', (error: Error) => {
        clearTimeout(connectionTimeout);
        logger.error(`❌ iTick WebSocket error: ${error?.message || 'erreur vide'}`);
        this.connected = false;
        this.emit('error', error);
        reject(error);
      });
      
      ws.on('close', (code: number, reason: Buffer) => {
        clearTimeout(connectionTimeout);
        const reasonStr = reason?.toString() || 'aucune';
        logger.warn(`⚠️  iTick fermé - code: ${code}, raison: ${reasonStr}`);
        this.connected = false;
        this.emit('disconnected');
        
        if (this.reconnectAttempts < this.maxReconnectAttempts) {
          const delay = Math.min(1000 * Math.pow(2, this.reconnectAttempts), 30000);
          this.reconnectAttempts++;
          logger.info(`🔄 iTick reconnexion #${this.reconnectAttempts} dans ${delay}ms`);
          setTimeout(() => this.connect(), delay);
        }
      });
      
      ws.on('unexpected-response', (req, res) => {
        clearTimeout(connectionTimeout);
        logger.error(`❌ iTick réponse inattendue: ${res.statusCode} ${res.statusMessage}`);
        reject(new Error(`iTick HTTP ${res.statusCode}: ${res.statusMessage}`));
      });
    });
  }
  
  subscribe(stream: ProviderStream): void {
    const symbolKey = stream.symbol;
    
    if (!this.connected || !this.ws || this.ws.readyState !== WebSocket.OPEN) {
      if (!this.pendingSubscriptions.find(s => s.symbol === stream.symbol)) {
        this.pendingSubscriptions.push(stream);
      }
      return;
    }
    
    if (!this.subscriptions.has(symbolKey)) {
      this.subscriptions.add(symbolKey);
      this.ws.send(JSON.stringify({
        type: 'subscribe',
        symbol: stream.symbol,
      }), (err) => {
        if (err) {
          logger.warn(`⚠️  iTick échec souscription ${symbolKey}: ${err.message}`);
        } else {
          logger.info(`📡 iTick souscrit à ${symbolKey}`);
        }
      });
    }
  }
  
  unsubscribe(stream: ProviderStream): void {
    this.subscriptions.delete(stream.symbol);
  }
  
  close(): void {
    if (this.ws) {
      try { this.ws.close(); } catch {}
      this.ws = null;
    }
    this.connected = false;
  }
}