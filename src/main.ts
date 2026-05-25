// ============================================================
// ff-signal-sf1 — Point d'entrée principal (CORRIGÉ)
// ============================================================

import { App } from './app';
import { logger } from './utils/logger';
import { loadConfig } from './core/config_loader';
import { initNativeEngine, isInitialized } from './native_bridge';

async function bootstrap(): Promise < void > {
  logger.info('🚀 ff-signal-sf1 starting...');
  
  const config = loadConfig();
  logger.info(`📋 Configuration chargée: ${config.project.name} v${config.project.version}`);
  logger.info(`📊 Symboles: ${config.symbols.forex.length + config.symbols.metals.length + config.symbols.crypto.length} paires`);
  logger.info(`⏱️  Timeframes: ${config.timeframes.all.length}`);
  logger.info(`🎯 Stratégies: ICT, VSA, OrderFlow`);
  
  const nativeOk = initNativeEngine();
  if (nativeOk) {
    logger.info('🦀 Moteur natif Rust initialisé');
  } else {
    logger.warn('⚠️  Moteur natif non disponible, fallback TypeScript');
  }
  
  const app = new App(config);
  await app.start();
  
  logger.info('✅ ff-signal-sf1 ready');
}

process.on('uncaughtException', (error) => {
  logger.error('❌ Uncaught Exception:', error?.message || error);
});

process.on('unhandledRejection', (reason: any) => {
  logger.error('❌ Unhandled Rejection:', reason?.message || reason);
});

process.on('SIGTERM', async () => {
  logger.info('🛑 SIGTERM reçu');
  process.exit(0);
});

process.on('SIGINT', async () => {
  logger.info('🛑 SIGINT reçu');
  process.exit(0);
});

bootstrap().catch((error) => {
  logger.error('❌ Erreur au démarrage:', error?.message || error);
});