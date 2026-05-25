// ============================================================
// ff-signal-sf1 — Cache Service (Stockage local — sans Redis)
// ============================================================

import { logger } from '../utils/logger';
import { Signal, Candle } from '../types/native_types';
import * as fs from 'fs';
import * as path from 'path';

export class CacheService {
  private dataDir: string;
  private signalsFile: string;
  private candlesDir: string;
  private signals: Map < string, Signal > = new Map();
  private candles: Map < string, Candle[] > = new Map();
  private connected: boolean = false;
  
  constructor() {
    // Stockage dans /app/data (persistant sur Render si volume monté)
    this.dataDir = process.env.DATA_DIR || path.join(process.cwd(), 'data');
    this.signalsFile = path.join(this.dataDir, 'signals.json');
    this.candlesDir = path.join(this.dataDir, 'candles');
    
    // Créer les dossiers
    if (!fs.existsSync(this.dataDir)) {
      fs.mkdirSync(this.dataDir, { recursive: true });
    }
    if (!fs.existsSync(this.candlesDir)) {
      fs.mkdirSync(this.candlesDir, { recursive: true });
    }
  }
  
  async connect(): Promise < void > {
    try {
      // Charger les signaux sauvegardés
      if (fs.existsSync(this.signalsFile)) {
        const raw = fs.readFileSync(this.signalsFile, 'utf-8');
        const data = JSON.parse(raw);
        for (const [key, value] of Object.entries(data)) {
          this.signals.set(key, value as Signal);
        }
        logger.info(`📂 ${this.signals.size} signaux chargés depuis le stockage local`);
      }
      
      // Charger les bougies sauvegardées
      if (fs.existsSync(this.candlesDir)) {
        const files = fs.readdirSync(this.candlesDir);
        for (const file of files) {
          if (file.endsWith('.json')) {
            const raw = fs.readFileSync(path.join(this.candlesDir, file), 'utf-8');
            const data = JSON.parse(raw);
            const key = file.replace('.json', '').replace(/_/g, ':');
            this.candles.set(key, data);
          }
        }
        logger.info(`📂 ${this.candles.size} séries de bougies chargées`);
      }
      
      this.connected = true;
      logger.info('💾 Cache local connecté');
    } catch (error: any) {
      logger.error('❌ Erreur cache local:', error.message);
      this.connected = false;
    }
  }
  
  isConnected(): boolean {
    return this.connected;
  }
  
  async get(key: string): Promise < string | null > {
    if (!this.connected) return null;
    try {
      // Chercher dans les signaux
      if (this.signals.has(key)) {
        return JSON.stringify(this.signals.get(key));
      }
      // Chercher dans les bougies
      if (this.candles.has(key)) {
        return JSON.stringify(this.candles.get(key));
      }
      return null;
    } catch {
      return null;
    }
  }
  
  async set(key: string, value: string, _ttlSeconds ? : number): Promise < void > {
    if (!this.connected) return;
    try {
      // Sauvegarder en mémoire
      const parsed = JSON.parse(value);
      if (key.startsWith('signal:')) {
        this.signals.set(key, parsed);
        await this.persistSignals();
      } else if (key.startsWith('candles:')) {
        this.candles.set(key, parsed);
        await this.persistCandles(key, value);
      }
    } catch (error: any) {
      logger.warn('Cache set error:', error.message);
    }
  }
  
  async del(key: string): Promise < void > {
    if (!this.connected) return;
    this.signals.delete(key);
    this.candles.delete(key);
  }
  
  async keys(pattern: string): Promise < string[] > {
    if (!this.connected) return [];
    const allKeys: string[] = [];
    
    if (pattern === 'signal:*') {
      for (const key of this.signals.keys()) {
        allKeys.push(key);
      }
    }
    
    return allKeys;
  }
  
  async getJSON < T > (key: string): Promise < T | null > {
    const raw = await this.get(key);
    if (!raw) return null;
    try {
      return JSON.parse(raw) as T;
    } catch {
      return null;
    }
  }
  
  async setJSON(key: string, value: any, ttlSeconds ? : number): Promise < void > {
    await this.set(key, JSON.stringify(value), ttlSeconds);
  }
  
  // --- Helpers spécifiques ---
  
  async cacheSignal(signal: Signal): Promise < void > {
    const key = `signal:${signal.id}`;
    this.signals.set(key, signal);
    await this.persistSignals();
    // Nettoyer les signaux expirés
    this.cleanupExpiredSignals();
  }
  
  async getCachedSignal(id: string): Promise < Signal | null > {
    const key = `signal:${id}`;
    if (this.signals.has(key)) {
      const signal = this.signals.get(key) !;
      if (signal.expiresAt > Date.now()) {
        return signal;
      }
    }
    return null;
  }
  
  async cacheCandles(symbol: string, timeframe: string, candles: Candle[]): Promise < void > {
    const key = `candles:${symbol}:${timeframe}`;
    this.candles.set(key, candles);
    await this.persistCandles(key, JSON.stringify(candles));
  }
  
  async getCachedCandles(symbol: string, timeframe: string): Promise < Candle[] > {
    const key = `candles:${symbol}:${timeframe}`;
    const result = this.candles.get(key);
    return result || [];
  }
  
  async getActiveSignals(): Promise < Signal[] > {
    const active: Signal[] = [];
    for (const [key, signal] of this.signals) {
      if (signal.expiresAt > Date.now()) {
        active.push(signal);
      }
    }
    return active;
  }
  
  // --- Persistance ---
  
  private async persistSignals(): Promise < void > {
    try {
      const data: Record < string, Signal > = {};
      for (const [key, value] of this.signals) {
        data[key] = value;
      }
      fs.writeFileSync(this.signalsFile, JSON.stringify(data, null, 2));
    } catch (error: any) {
      logger.warn('Erreur sauvegarde signaux:', error.message);
    }
  }
  
  private async persistCandles(key: string, value: string): Promise < void > {
    try {
      const fileName = key.replace(/:/g, '_') + '.json';
      const filePath = path.join(this.candlesDir, fileName);
      fs.writeFileSync(filePath, value);
    } catch (error: any) {
      logger.warn('Erreur sauvegarde bougies:', error.message);
    }
  }
  
  private cleanupExpiredSignals(): void {
    const now = Date.now();
    for (const [key, signal] of this.signals) {
      if (signal.expiresAt <= now) {
        this.signals.delete(key);
      }
    }
    // Persister après nettoyage
    this.persistSignals();
  }
  
  async close(): Promise < void > {
    await this.persistSignals();
    this.connected = false;
    logger.info('💾 Cache local déconnecté');
  }
}