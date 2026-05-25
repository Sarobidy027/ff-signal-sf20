// ============================================================
// ff-signal-sf1 — Provider Factory
// ============================================================

import { BaseProvider, ProviderConfig } from './base_provider';
import { BinanceProvider } from './binance_provider';
import { ITickProvider } from './itick_provider';
import { FCSProvider } from './fcs_provider';
import { Config } from '../../core/config_loader';

export function createProvider(name: string, config: Config): BaseProvider {
    switch (name) {
        case 'itick': {
            const cfg: ProviderConfig = {
                name: 'iTick',
                wsUrl: config.providers.forex.primary.ws_url,
                apiUrl: config.providers.forex.primary.api_url,
            };
            return new ITickProvider(cfg);
        }

        case 'binance': {
            const cfg: ProviderConfig = {
                name: 'Binance',
                wsUrl: config.providers.crypto.primary.ws_url,
                apiUrl: config.providers.crypto.primary.api_url,
            };
            return new BinanceProvider(cfg);
        }

        case 'fcs_api': {
            const cfg: ProviderConfig = {
                name: 'FCS API',
                wsUrl: config.providers.forex.secondary.ws_url,
                apiUrl: config.providers.forex.secondary.api_url,
                key: config.providers.forex.secondary.key,
            };
            return new FCSProvider(cfg);
        }

        default:
            throw new Error(`Unknown provider: ${name}`);
    }
}

export function createAllProviders(config: Config): Map<string, BaseProvider> {
    const providers = new Map<string, BaseProvider>();

    providers.set('itick', createProvider('itick', config));
    providers.set('binance', createProvider('binance', config));
    providers.set('fcs_api', createProvider('fcs_api', config));

    return providers;
}