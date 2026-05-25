// ============================================================
// ff-signal-sf1 — Application principale (CORRIGÉ FINAL)
// ============================================================

import express from 'express';
import cors from 'cors';
import helmet from 'helmet';
import compression from 'compression';
import { Server as HttpServer } from 'http';
import { WebSocketServer } from 'ws';
import { logger } from './utils/logger';
import { Config } from './core/config_loader';
import { WebSocketManager } from './core/websocket_manager';
import { SignalGenerator } from './engine/signal_generator';
import { SignalScheduler } from './engine/signal_scheduler';
import { CacheService } from './services/cache_service';
import { PersistenceService } from './services/persistence_service';
import { SignalService } from './services/signal_service';
import { ConnectionPool } from './websocket/connection_pool';
import { DataMerger } from './websocket/data_merger';
import { ReconnectManager } from './websocket/reconnect_manager';
import { StreamSubscriber } from './websocket/stream_subscriber';
import { HeartbeatMonitor } from './websocket/heartbeat_monitor';
import { HealthCheck } from './monitoring/health_check';
import { Metrics } from './monitoring/metrics';
import { setupRoutes } from './api/routes';

export class App {
  private config: Config;
  private app: express.Application;
  private server!: HttpServer;
  private wss!: WebSocketServer;
  private cacheService!: CacheService;
  private persistenceService!: PersistenceService;
  private signalService!: SignalService;
  private connectionPool!: ConnectionPool;
  private dataMerger!: DataMerger;
  private reconnectManager!: ReconnectManager;
  private streamSubscriber!: StreamSubscriber;
  private heartbeatMonitor!: HeartbeatMonitor;
  private wsManager!: WebSocketManager;
  private signalGenerator!: SignalGenerator;
  private signalScheduler!: SignalScheduler;
  private healthCheck!: HealthCheck;
  private metrics!: Metrics;
  
  constructor(config: Config) {
    this.config = config;
    this.app = express();
    this.setupMiddleware();
  }
  
  private setupMiddleware(): void {
    this.app.use(helmet());
    this.app.use(cors());
    this.app.use(compression());
    this.app.use(express.json());
  }
  
  async start(): Promise < void > {
    const port = parseInt(process.env.PORT || '3000', 10);
    
    // Services
    this.cacheService = new CacheService();
    await this.cacheService.connect();
    this.persistenceService = new PersistenceService(this.cacheService);
    this.signalService = new SignalService(this.cacheService, this.persistenceService);
    
    // WebSocket providers
    this.connectionPool = new ConnectionPool(this.config);
    this.dataMerger = new DataMerger();
    this.reconnectManager = new ReconnectManager();
    this.streamSubscriber = new StreamSubscriber(this.config, this.connectionPool);
    this.heartbeatMonitor = new HeartbeatMonitor(this.connectionPool);
    this.wsManager = new WebSocketManager(
      this.connectionPool, this.dataMerger, this.reconnectManager,
      this.streamSubscriber, this.heartbeatMonitor
    );
    
    // Signal engine
    this.signalGenerator = new SignalGenerator(this.config, this.wsManager, this.signalService);
    this.signalScheduler = new SignalScheduler(this.signalGenerator, this.config);
    
    // Monitoring
    this.healthCheck = new HealthCheck(this.cacheService, this.connectionPool, this.signalGenerator);
    this.metrics = new Metrics(this.signalService);
    
    // HTTP server
    this.server = new HttpServer(this.app);
    this.wss = new WebSocketServer({ server: this.server, path: '/ws' });
    setupRoutes(this.app, this.wss, this.signalService, this.healthCheck, this.metrics, this.signalGenerator);
    
    // Connecter les providers
    await this.wsManager.connectAll();
    await new Promise(resolve => setTimeout(resolve, 2000));
    
    // Démarrer le générateur
    await this.signalGenerator.start();
    this.signalScheduler.start();
    this.heartbeatMonitor.start();
    
    // Démarrer le serveur HTTP
    this.server.listen(port, () => {
      logger.info(`🌐 API Server listening on port ${port}`);
    });
  }
  
  async stop(): Promise < void > {
    this.signalScheduler.stop();
    this.heartbeatMonitor.stop();
    await this.signalGenerator.stop();
    await this.wsManager.disconnectAll();
    await this.cacheService.close();
    this.wss.close();
    this.server.close();
  }
}