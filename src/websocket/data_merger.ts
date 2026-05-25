// ============================================================
// ff-signal-sf1 — Data Merger (fusion des flux redondants)
// ============================================================

import { EventEmitter } from 'events';
import { Tick, Candle } from '../types/native_types';
import { logger } from '../utils/logger';

interface DataBuffer {
    ticks: Tick[];
    candles: Map<string, Candle>;
    lastUpdate: number;
}

export class DataMerger extends EventEmitter {
    private buffers: Map<string, DataBuffer> = new Map();
    private dedupWindowMs: number = 100;

    constructor() {
        super();
    }

    /**
     * Fusionne un tick entrant avec le buffer existant
     */
    mergeTick(symbol: string, provider: string, tick: Tick): Tick | null {
        const key = `${symbol}:${provider}`;
        let buffer = this.buffers.get(key);

        if (!buffer) {
            buffer = { ticks: [], candles: new Map(), lastUpdate: Date.now() };
            this.buffers.set(key, buffer);
        }

        // Déduplication : ignorer les ticks trop proches
        const lastTick = buffer.ticks[buffer.ticks.length - 1];
        if (lastTick && Math.abs(tick.timestamp - lastTick.timestamp) < this.dedupWindowMs) {
            return null;
        }

        buffer.ticks.push(tick);
        buffer.lastUpdate = Date.now();

        // Garder seulement les 1000 derniers ticks
        if (buffer.ticks.length > 1000) {
            buffer.ticks = buffer.ticks.slice(-1000);
        }

        return tick;
    }

    /**
     * Fusionne une bougie entrante
     */
    mergeCandle(symbol: string, timeframe: string, provider: string, candle: Candle): Candle | null {
        const key = `${symbol}:${provider}`;
        let buffer = this.buffers.get(key);

        if (!buffer) {
            buffer = { ticks: [], candles: new Map(), lastUpdate: Date.now() };
            this.buffers.set(key, buffer);
        }

        const candleKey = `${timeframe}:${candle.timestamp}`;
        const existing = buffer.candles.get(candleKey);

        if (existing && existing.timestamp === candle.timestamp) {
            return null;
        }

        buffer.candles.set(candleKey, candle);
        buffer.lastUpdate = Date.now();

        return candle;
    }

    /**
     * Compare les données de deux providers pour le même symbole
     * Retourne true si les données sont cohérentes
     */
    validateRedundancy(symbol: string, provider1: string, provider2: string): boolean {
        const key1 = `${symbol}:${provider1}`;
        const key2 = `${symbol}:${provider2}`;
        const buffer1 = this.buffers.get(key1);
        const buffer2 = this.buffers.get(key2);

        if (!buffer1 || !buffer2) return true;
        if (buffer1.ticks.length === 0 || buffer2.ticks.length === 0) return true;

        const tick1 = buffer1.ticks[buffer1.ticks.length - 1];
        const tick2 = buffer2.ticks[buffer2.ticks.length - 1];

        const priceDiff = Math.abs(tick1.price - tick2.price);
        const avgPrice = (tick1.price + tick2.price) / 2;
        const deviation = avgPrice > 0 ? priceDiff / avgPrice : 0;

        return deviation < 0.001;
    }

    /**
     * Récupère le dernier tick pour un symbole
     */
    getLatestTick(symbol: string, provider: string): Tick | null {
        const key = `${symbol}:${provider}`;
        const buffer = this.buffers.get(key);
        if (!buffer || buffer.ticks.length === 0) return null;
        return buffer.ticks[buffer.ticks.length - 1];
    }

    /**
     * Nettoie les buffers inactifs
     */
    cleanup(maxAgeMs: number = 5 * 60 * 1000): void {
        const now = Date.now();
        for (const [key, buffer] of this.buffers) {
            if (now - buffer.lastUpdate > maxAgeMs) {
                this.buffers.delete(key);
            }
        }
    }

    getBufferCount(): number {
        return this.buffers.size;
    }
}