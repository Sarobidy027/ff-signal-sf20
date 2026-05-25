// ============================================================
// ff-signal-sf1 — Performance Model
// ============================================================

export interface PerformanceRecord {
    signalId: string;
    symbol: string;
    direction: 'LONG' | 'SHORT';
    entryPrice: number;
    exitPrice?: number;
    stopLoss: number;
    takeProfit: number;
    result?: 'WIN' | 'LOSS' | 'BREAKEVEN' | 'EXPIRED';
    pnl?: number;
    pnlPercent?: number;
    timestamp: number;
    closedAt?: number;
}

export interface PerformanceSummary {
    totalSignals: number;
    wins: number;
    losses: number;
    breakeven: number;
    expired: number;
    winRate: number;
    totalPnl: number;
    avgPnl: number;
    bestTrade: number;
    worstTrade: number;
    avgRR: number;
    bySymbol: Record<string, { total: number; wins: number; losses: number }>;
    byStrategy: Record<string, { total: number; wins: number; losses: number }>;
    byTimeframe: Record<string, { total: number; wins: number; losses: number }>;
}