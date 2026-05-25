// ============================================================
// ff-signal-sf1 — Bridge TypeScript vers le moteur natif Rust
// ============================================================

import { logger } from './utils/logger';

let nativeModule: any = null;

export function initNativeEngine(): boolean {
  try {
    // Essayer de charger le module natif
    nativeModule = require('../native/index.js');
    
    // Vérifier que le module exporte bien les fonctions attendues
    if (nativeModule && typeof nativeModule.initPipeline === 'function') {
      const version = nativeModule.nativeVersion();
      logger.info(`🦀 Native engine loaded v${version}`);
      nativeModule.initPipeline();
      return true;
    }
    
    if (nativeModule && typeof nativeModule.initNativeEngine === 'function') {
      const version = nativeModule.getNativeVersion();
      logger.info(`🦀 Native engine loaded v${version}`);
      nativeModule.initNativeEngine();
      return true;
    }
    
    logger.warn('⚠️  Module natif chargé mais fonctions attendues manquantes');
    return false;
  } catch (error: any) {
    logger.warn(`⚠️  Native module not available: ${error.message}`);
    logger.warn('⚠️  Using TypeScript fallback engine');
    nativeModule = null;
  }
  return false;
}

export function isInitialized(): boolean {
  if (!nativeModule) return false;
  try {
    if (typeof nativeModule.isInitialized === 'function') {
      return nativeModule.isInitialized();
    }
    if (typeof nativeModule.is_initialized === 'function') {
      return nativeModule.is_initialized();
    }
  } catch {}
  return nativeModule !== null;
}

export function processTick(symbol: string, timeframe: string, tickJson: string): any {
  if (!nativeModule) return null;
  try {
    if (typeof nativeModule.processTick === 'function') {
      return nativeModule.processTick(symbol, timeframe, tickJson);
    }
    if (typeof nativeModule.process_tick === 'function') {
      return nativeModule.process_tick(symbol, timeframe, tickJson);
    }
  } catch (error: any) {
    logger.warn(`processTick error: ${error.message}`);
  }
  return null;
}

export function getNativeVersion(): string {
  if (!nativeModule) return 'ts-fallback';
  try {
    if (typeof nativeModule.nativeVersion === 'function') {
      return nativeModule.nativeVersion();
    }
    if (typeof nativeModule.get_native_version === 'function') {
      return nativeModule.get_native_version();
    }
  } catch {}
  return 'ts-fallback';
}