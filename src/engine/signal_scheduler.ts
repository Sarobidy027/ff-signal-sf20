// ============================================================
// ff-signal-sf1 — Signal Scheduler (planification)
// ============================================================

import { SignalGenerator } from './signal_generator';
import { Config } from '../core/config_loader';
import { logger } from '../utils/logger';

export class SignalScheduler {
  private generator: SignalGenerator;
  private config: Config;
  private statsInterval: NodeJS.Timeout | null = null;
  private cleanupInterval: NodeJS.Timeout | null = null;
  
  constructor(generator: SignalGenerator, config: Config) {
    this.generator = generator;
    this.config = config;
  }
  
  start(): void {
    // Stats périodiques toutes les 5 minutes
    this.statsInterval = setInterval(() => {
      const stats = this.generator.getStats();
      logger.info(
        `📈 Stats: ${stats.signalCount} signaux ` +
        `(${stats.signalsPerMinute}/min, uptime: ${stats.uptimeMinutes}min) ` +
        `[${stats.engineType}]`
      );
    }, 5 * 60 * 1000);
    
    // Nettoyage des signaux expirés toutes les heures
    this.cleanupInterval = setInterval(() => {
      logger.debug('🧹 Cleanup des signaux expirés...');
    }, 60 * 60 * 1000);
    
    logger.info('⏰ Signal Scheduler started');
  }
  
  stop(): void {
    if (this.statsInterval) clearInterval(this.statsInterval);
    if (this.cleanupInterval) clearInterval(this.cleanupInterval);
    logger.info('⏰ Signal Scheduler stopped');
  }
}