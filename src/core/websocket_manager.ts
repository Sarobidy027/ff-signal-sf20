// ============================================================
// ff-signal-sf1 — WebSocket Manager (orchestrateur TS)
// ============================================================

import { ConnectionPool } from '../websocket/connection_pool';
import { DataMerger } from '../websocket/data_merger';
import { ReconnectManager } from '../websocket/reconnect_manager';
import { StreamSubscriber } from '../websocket/stream_subscriber';
import { HeartbeatMonitor } from '../websocket/heartbeat_monitor';
import { Config } from './config_loader';
import { logger } from '../utils/logger';
import { Candle, Tick, OrderBook } from '../types/native_types';

export class WebSocketManager {
  private connectionPool: ConnectionPool;
  private dataMerger: DataMerger;
  private reconnectManager: ReconnectManager;
  private streamSubscriber: StreamSubscriber;
  private heartbeatMonitor: HeartbeatMonitor;
  private isConnected: boolean = false;
  
  constructor(
    connectionPool: ConnectionPool,
    dataMerger: DataMerger,
    reconnectManager: ReconnectManager,
    streamSubscriber: StreamSubscriber,
    heartbeatMonitor: HeartbeatMonitor
  ) {
    this.connectionPool = connectionPool;
    this.dataMerger = dataMerger;
    this.reconnectManager = reconnectManager;
    this.streamSubscriber = streamSubscriber;
    this.heartbeatMonitor = heartbeatMonitor;
  }
  
  async connectAll(): Promise < void > {
    logger.info('🔌 Connexion aux providers WebSocket...');
    
    try {
      await this.streamSubscriber.subscribeAll();
      this.isConnected = true;
      logger.info('✅ Tous les providers sont connectés');
    } catch (error) {
      logger.error('❌ Erreur de connexion:', error);
      throw error;
    }
  }
  
  async disconnectAll(): Promise < void > {
    logger.info('🔌 Déconnexion des providers...');
    await this.connectionPool.closeAll();
    this.isConnected = false;
    logger.info('✅ Tous les providers sont déconnectés');
  }
  
  getConnectionStatus(): Map < string, boolean > {
    return this.connectionPool.getStatus();
  }
  
  isReady(): boolean {
    return this.isConnected;
  }
}