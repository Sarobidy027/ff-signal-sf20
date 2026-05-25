// ============================================================
// ff-signal-sf1 — Stream Subscriber (CORRIGÉ — Connexion avant souscription)
// ============================================================

import { ConnectionPool } from './connection_pool';
import { Config } from '../core/config_loader';
import { Instrument, loadInstruments } from '../data/instruments';
import { ProviderStream } from '../data/market_providers/base_provider';
import { logger } from '../utils/logger';

export class StreamSubscriber {
  private config: Config;
  private connectionPool: ConnectionPool;
  private instruments: Instrument[];
  private subscribed: Map < string, ProviderStream[] > = new Map();
  
  constructor(config: Config, connectionPool: ConnectionPool) {
    this.config = config;
    this.connectionPool = connectionPool;
    this.instruments = loadInstruments(config);
  }
  
  async subscribeAll(): Promise < void > {
    logger.info(`📡 Connexion aux providers pour ${this.instruments.length} instruments...`);
    
    // 1. D'ABORD connecter tous les providers
    await this.connectionPool.connectAll();
    logger.info('✅ Providers connectés');
    
    // 2. Attendre que les connexions soient stables
    await new Promise(resolve => setTimeout(resolve, 2000));
    
    // 3. ENSUITE souscrire aux symboles
    for (const instrument of this.instruments) {
      await this.subscribeInstrument(instrument);
    }
    
    logger.info(`✅ Souscriptions terminées (${this.subscribed.size} providers)`);
  }
  
  private async subscribeInstrument(instrument: Instrument): Promise < void > {
    const timeframes = this.config.timeframes.all;
    
    // --- Provider primaire ---
    const primaryProvider = this.connectionPool.getProvider(instrument.primaryProvider);
    if (primaryProvider && primaryProvider.isConnected()) {
      for (const tf of timeframes) {
        const stream: ProviderStream = {
          symbol: instrument.primaryProvider === 'itick' ?
            instrument.itickSymbol || instrument.symbol :
            instrument.binanceSymbol || instrument.symbol,
          timeframe: tf,
          streamType: instrument.primaryProvider === 'itick' ? 'tick' : 'kline',
        };
        primaryProvider.subscribe(stream);
        this.addSubscription(instrument.primaryProvider, stream);
      }
    } else {
      logger.warn(`⚠️  Provider primaire ${instrument.primaryProvider} non connecté pour ${instrument.symbol}`);
    }
    
    // --- Provider secondaire (FCS API) ---
    const secondaryProvider = this.connectionPool.getProvider('fcs_api');
    if (secondaryProvider && secondaryProvider.isConnected()) {
      for (const tf of timeframes) {
        const stream: ProviderStream = {
          symbol: instrument.fcsSymbol,
          timeframe: this.config.timeframe_mapping.fcs_api[tf] || tf,
          streamType: 'kline',
        };
        secondaryProvider.subscribe(stream);
        this.addSubscription('fcs_api', stream);
      }
    } else {
      logger.warn(`⚠️  Provider secondaire fcs_api non connecté pour ${instrument.symbol}`);
    }
  }
  
  private addSubscription(providerName: string, stream: ProviderStream): void {
    const existing = this.subscribed.get(providerName) || [];
    existing.push(stream);
    this.subscribed.set(providerName, existing);
  }
  
  getSubscriptions(): Map < string, ProviderStream[] > {
    return new Map(this.subscribed);
  }
}