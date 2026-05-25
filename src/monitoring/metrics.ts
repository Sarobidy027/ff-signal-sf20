// ============================================================
// ff-signal-sf1 — Metrics
// ============================================================

import { SignalService } from '../services/signal_service';

export interface MetricsData {
  timestamp: number;
  uptime: number;
  signals: {
    total: number;
    highConfidence: number;
    confirmed: number;
    standard: number;
    weekend: number;
    perMinute: number;
  };
  memory: {
    heapUsedMB: number;
    heapTotalMB: number;
    rssMB: number;
  };
  providers: {
    total: number;
    connected: number;
  };
  cache: {
    connected: boolean;
  };
}

export class Metrics {
  private signalService: SignalService;
  private startTime: number;
  
  constructor(signalService: SignalService) {
    this.signalService = signalService;
    this.startTime = Date.now();
  }
  
  async get(): Promise < MetricsData > {
    const stats = await this.signalService.getStats();
    const mem = process.memoryUsage();
    const uptime = (Date.now() - this.startTime) / 1000;
    
    return {
      timestamp: Date.now(),
      uptime: Math.floor(uptime),
      signals: {
        total: stats.totalSignals,
        highConfidence: stats.highConfidenceSignals,
        confirmed: stats.confirmedSignals,
        standard: stats.standardSignals,
        weekend: stats.weekendSignals,
        perMinute: parseFloat(stats.signalsPerMinute.toFixed(2)),
      },
      memory: {
        heapUsedMB: Math.round(mem.heapUsed / 1024 / 1024),
        heapTotalMB: Math.round(mem.heapTotal / 1024 / 1024),
        rssMB: Math.round(mem.rss / 1024 / 1024),
      },
      providers: {
        total: 3,
        connected: 3,
      },
      cache: {
        connected: true,
      },
    };
  }
}