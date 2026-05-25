// ============================================================
// ff-signal-sf1 — Chargeur de configuration depuis shared/config.json
// ============================================================

import * as fs from 'fs';
import * as path from 'path';
import { logger } from '../utils/logger';

export interface Config {
    project: ProjectConfig;
    symbols: SymbolsConfig;
    timeframes: TimeframesConfig;
    providers: ProvidersConfig;
    mapping: MappingConfig;
    timeframe_mapping: Record<string, Record<string, string>>;
    strategies: StrategiesConfig;
    hybrid: HybridConfig;
    redis: RedisConfig;
    trading: TradingConfig;
    monitoring: MonitoringConfig;
}

export interface ProjectConfig {
    name: string;
    version: string;
    environment: string;
}

export interface SymbolsConfig {
    forex: string[];
    metals: string[];
    crypto: string[];
}

export interface TimeframesConfig {
    all: string[];
    scalping: string[];
    daytrading: string[];
    swing: string[];
}

export interface ProvidersConfig {
    forex: AssetProviders;
    metals: AssetProviders;
    crypto: AssetProviders;
}

export interface AssetProviders {
    primary: ProviderConfig;
    secondary: ProviderConfig;
}

export interface ProviderConfig {
    name: string;
    ws_url: string;
    api_url: string;
    key?: string;
}

export interface MappingConfig {
    itick: Record<string, string>;
    fcs_api: Record<string, string>;
    binance: Record<string, string>;
}

export interface StrategiesConfig {
    ict: StrategyConfig;
    vsa: StrategyConfig;
    orderflow: StrategyConfig;
}

export interface StrategyConfig {
    enabled: boolean;
    confidence_threshold: number;
    min_risk_reward: number;
}

export interface HybridConfig {
    weekday_validation: number;
    weekend_validation: number;
    min_risk_reward: number;
    adaptive_weights: boolean;
}

export interface RedisConfig {
    mode: string;
    host: string;
    port: number;
    password: string;
    db: number;
    key_prefix: string;
    ttl: {
        candles: number;
        zones: number;
        signals: number;
    };
}

export interface TradingConfig {
    killzone_timezone: string;
    default_capital: number;
    max_risk_percent: number;
}

export interface MonitoringConfig {
    health_check: boolean;
    metrics_port: number;
    log_level: string;
}

export function loadConfig(): Config {
    const configPaths = [
        path.join(__dirname, '..', '..', 'shared', 'config.json'),
        path.join(__dirname, '..', 'shared', 'config.json'),
        path.join(process.cwd(), 'shared', 'config.json'),
    ];

    for (const configPath of configPaths) {
        if (fs.existsSync(configPath)) {
            try {
                const raw = fs.readFileSync(configPath, 'utf-8');
                const config: Config = JSON.parse(raw);
                logger.info(`Configuration chargée depuis: ${configPath}`);
                return config;
            } catch (error) {
                logger.error(`Erreur parsing config ${configPath}:`, error);
            }
        }
    }

    // Fallback: config en dur
    logger.warn('⚠️  shared/config.json non trouvé, utilisation du fallback intégré');
    return getDefaultConfig();
}

function getDefaultConfig(): Config {
    return {
        project: { name: 'ff-signal-sf1', version: '1.0.0', environment: 'production' },
        symbols: {
            forex: ['EUR/USD', 'USD/JPY', 'GBP/USD', 'USD/CHF', 'AUD/USD', 'USD/CAD', 'NZD/USD', 'EUR/GBP', 'EUR/JPY', 'GBP/JPY', 'EUR/CHF', 'AUD/JPY', 'GBP/CHF'],
            metals: ['XAU/USD'],
            crypto: ['BTC/USDT', 'ETH/USDT', 'BNB/USDT', 'XRP/USDT', 'SOL/USDT', 'ADA/USDT'],
        },
        timeframes: {
            all: ['1m', '5m', '15m', '30m', '1h', '2h', '4h', '1d'],
            scalping: ['1m', '5m', '15m'],
            daytrading: ['30m', '1h', '2h', '4h'],
            swing: ['4h', '1d'],
        },
        providers: {
            forex: {
                primary: { name: 'itick', ws_url: 'wss://api-free.itick.org/forex', api_url: 'https://api0.itick.org' },
                secondary: { name: 'fcs_api', ws_url: 'wss://ws-v4.fcsapi.com/ws', api_url: 'https://api-v4.fcsapi.com', key: '9AIcg2dzqrIsfIK0DiBSDy' },
            },
            metals: {
                primary: { name: 'itick', ws_url: 'wss://api-free.itick.org/forex', api_url: 'https://api0.itick.org' },
                secondary: { name: 'fcs_api', ws_url: 'wss://ws-v4.fcsapi.com/ws', api_url: 'https://api-v4.fcsapi.com', key: '9AIcg2dzqrIsfIK0DiBSDy' },
            },
            crypto: {
                primary: { name: 'binance', ws_url: 'wss://stream.binance.com:9443/ws', api_url: 'https://api.binance.com' },
                secondary: { name: 'fcs_api', ws_url: 'wss://ws-v4.fcsapi.com/ws', api_url: 'https://api-v4.fcsapi.com', key: '9AIcg2dzqrIsfIK0DiBSDy' },
            },
        },
        mapping: {
            itick: {
                'EUR/USD': 'EURUSD', 'USD/JPY': 'USDJPY', 'GBP/USD': 'GBPUSD',
                'USD/CHF': 'USDCHF', 'AUD/USD': 'AUDUSD', 'USD/CAD': 'USDCAD',
                'NZD/USD': 'NZDUSD', 'EUR/GBP': 'EURGBP', 'EUR/JPY': 'EURJPY',
                'GBP/JPY': 'GBPJPY', 'EUR/CHF': 'EURCHF', 'AUD/JPY': 'AUDJPY',
                'GBP/CHF': 'GBPCHF', 'XAU/USD': 'XAUUSD',
            },
            fcs_api: {
                'EUR/USD': 'FX:EURUSD', 'USD/JPY': 'FX:USDJPY', 'GBP/USD': 'FX:GBPUSD',
                'USD/CHF': 'FX:USDCHF', 'AUD/USD': 'FX:AUDUSD', 'USD/CAD': 'FX:USDCAD',
                'NZD/USD': 'FX:NZDUSD', 'EUR/GBP': 'FX:EURGBP', 'EUR/JPY': 'FX:EURJPY',
                'GBP/JPY': 'FX:GBPJPY', 'EUR/CHF': 'FX:EURCHF', 'AUD/JPY': 'FX:AUDJPY',
                'GBP/CHF': 'FX:GBPCHF', 'XAU/USD': 'FX:XAUUSD',
                'BTC/USDT': 'BINANCE:BTCUSDT', 'ETH/USDT': 'BINANCE:ETHUSDT',
                'BNB/USDT': 'BINANCE:BNBUSDT', 'XRP/USDT': 'BINANCE:XRPUSDT',
                'SOL/USDT': 'BINANCE:SOLUSDT', 'ADA/USDT': 'BINANCE:ADAUSDT',
            },
            binance: {
                'BTC/USDT': 'btcusdt', 'ETH/USDT': 'ethusdt', 'BNB/USDT': 'bnbusdt',
                'XRP/USDT': 'xrpusdt', 'SOL/USDT': 'solusdt', 'ADA/USDT': 'adausdt',
            },
        },
        timeframe_mapping: {
            itick: { '1m': '1', '5m': '2', '15m': '3', '30m': '4', '1h': '5', '2h': '6', '4h': '7', '1d': '8' },
            fcs_api: { '1m': '1', '5m': '5', '15m': '15', '30m': '30', '1h': '60', '2h': '120', '4h': '240', '1d': '1D' },
            binance: { '1m': '1m', '5m': '5m', '15m': '15m', '30m': '30m', '1h': '1h', '2h': '2h', '4h': '4h', '1d': '1d' },
        },
        strategies: {
            ict: { enabled: true, confidence_threshold: 75, min_risk_reward: 2.0 },
            vsa: { enabled: true, confidence_threshold: 75, min_risk_reward: 2.0 },
            orderflow: { enabled: true, confidence_threshold: 75, min_risk_reward: 2.0 },
        },
        hybrid: {
            weekday_validation: 2,
            weekend_validation: 1,
            min_risk_reward: 2.0,
            adaptive_weights: true,
        },
        redis: {
            mode: 'local',
            host: 'localhost',
            port: 6379,
            password: '',
            db: 0,
            key_prefix: 'ff_signal_sf1',
            ttl: { candles: 604800, zones: 86400, signals: 3600 },
        },
        trading: {
            killzone_timezone: 'UTC',
            default_capital: 10000,
            max_risk_percent: 2.0,
        },
        monitoring: {
            health_check: true,
            metrics_port: 9090,
            log_level: 'info',
        },
    };
}