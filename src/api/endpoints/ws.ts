// ============================================================
// ff-signal-sf1 — WebSocket Frontend Endpoint
// ============================================================

import { WebSocketServer, WebSocket } from 'ws';
import { SignalService } from '../../services/signal_service';
import { logger } from '../../utils/logger';

interface WSClient {
  ws: WebSocket;
  filters ? : {
    tags ? : string[];
    symbols ? : string[];
    timeframes ? : string[];
    minScore ? : number;
    minRR ? : number;
  };
}

const clients = new Set < WSClient > ();

export function setupWebSocket(wss: WebSocketServer, signalService: SignalService): void {
  wss.on('connection', (ws: WebSocket) => {
    const client: WSClient = { ws };
    clients.add(client);
    
    logger.info(`📡 Frontend client connected (total: ${clients.size})`);
    
    // Envoyer les signaux actifs au nouveau client
    signalService.getActiveSignals().then((signals) => {
      if (signals.length > 0 && ws.readyState === WebSocket.OPEN) {
        ws.send(JSON.stringify({
          type: 'initial_signals',
          data: signals,
          timestamp: Date.now(),
        }));
      }
    });
    
    // Gérer les filtres du client
    ws.on('message', (data: string) => {
      try {
        const msg = JSON.parse(data.toString());
        if (msg.type === 'set_filters') {
          client.filters = msg.filters;
          ws.send(JSON.stringify({
            type: 'filters_updated',
            filters: client.filters,
          }));
        }
      } catch (e) {
        // Ignorer les messages invalides
      }
    });
    
    ws.on('close', () => {
      clients.delete(client);
      logger.info(`📡 Frontend client disconnected (total: ${clients.size})`);
    });
    
    ws.on('error', (error) => {
      logger.error('❌ WebSocket error:', error.message);
      clients.delete(client);
    });
  });
  
  // Fonction pour broadcaster un signal à tous les clients
  signalService.onNewSignal((signal) => {
    const message = JSON.stringify({
      type: 'new_signal',
      data: signal,
      timestamp: Date.now(),
    });
    
    for (const client of clients) {
      if (client.ws.readyState === WebSocket.OPEN) {
        if (client.filters) {
          if (client.filters.tags && !client.filters.tags.includes(signal.tag)) continue;
          if (client.filters.symbols && !client.filters.symbols.includes(signal.symbol)) continue;
          if (client.filters.timeframes && !client.filters.timeframes.includes(signal.timeframe)) continue;
          if (client.filters.minScore && signal.score < client.filters.minScore) continue;
          if (client.filters.minRR && signal.riskRewardRatio < client.filters.minRR) continue;
        }
        client.ws.send(message);
      }
    }
  });
  
  logger.info('✅ WebSocket frontend ready');
}