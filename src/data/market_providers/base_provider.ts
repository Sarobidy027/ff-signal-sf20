// ============================================================
// ff-signal-sf1 — Base Provider Interface
// ============================================================

import { EventEmitter } from 'events';
import WebSocket from 'ws';

export interface ProviderConfig {
  name: string;
  wsUrl: string;
  apiUrl: string;
  key ? : string;
}

export interface ProviderStream {
  symbol: string;
  timeframe ? : string;
  streamType: 'tick' | 'kline' | 'depth' | 'quote';
}

export abstract class BaseProvider extends EventEmitter {
  protected config: ProviderConfig;
  protected ws: WebSocket | null = null;
  protected connected: boolean = false;
  protected reconnectAttempts: number = 0;
  protected maxReconnectAttempts: number = 50;
  protected reconnectDelay: number = 1000;
  protected subscriptions: Set < string > = new Set();
  protected name: string;
  
  constructor(config: ProviderConfig, name: string) {
    super();
    this.config = config;
    this.name = name;
  }
  
  abstract connect(): Promise < void > ;
  abstract subscribe(stream: ProviderStream): void;
  abstract unsubscribe(stream: ProviderStream): void;
  abstract close(): void;
  
  isConnected(): boolean {
    return this.connected;
  }
  
  getSubscriptions(): string[] {
    return Array.from(this.subscriptions);
  }
  
  getName(): string {
    return this.name;
  }
  
  protected handleReconnect(): void {
    if (this.reconnectAttempts >= this.maxReconnectAttempts) {
      this.emit('max_reconnect_attempts', this.name);
      return;
    }
    
    this.reconnectAttempts++;
    const delay = this.reconnectDelay * Math.min(this.reconnectAttempts, 30);
    
    setTimeout(() => {
      this.emit('reconnecting', { provider: this.name, attempt: this.reconnectAttempts });
      this.connect();
    }, delay);
  }
}