// ============================================================
// ff-signal-sf1 — Provider Priority Matrix
// ============================================================

import { Instrument } from './instruments';
import { Config } from '../core/config_loader';

export interface ProviderAssignment {
  instrument: Instrument;
  primary: {
    name: string;
    wsUrl: string;
    symbolFormat: string;
    key ? : string;
  };
  secondary: {
    name: string;
    wsUrl: string;
    symbolFormat: string;
    key ? : string;
  };
}

export function buildProviderAssignments(
  instruments: Instrument[],
  config: Config
): ProviderAssignment[] {
  return instruments.map((instrument) => ({
    instrument,
    primary: {
      name: instrument.primaryProvider,
      wsUrl: instrument.primaryProvider === 'itick' ?
        config.providers.forex.primary.ws_url :
        config.providers.crypto.primary.ws_url,
      symbolFormat: instrument.primaryProvider === 'itick' ?
        instrument.itickSymbol || instrument.symbol :
        instrument.binanceSymbol || instrument.symbol,
    },
    secondary: {
      name: 'fcs_api',
      wsUrl: config.providers.forex.secondary.ws_url,
      symbolFormat: instrument.fcsSymbol,
      key: config.providers.forex.secondary.key,
    },
  }));
}

export function getProviderUrl(provider: string, config: Config): string {
  switch (provider) {
    case 'itick':
      return config.providers.forex.primary.ws_url;
    case 'binance':
      return config.providers.crypto.primary.ws_url;
    case 'fcs_api':
      return config.providers.forex.secondary.ws_url;
    default:
      return '';
  }
}