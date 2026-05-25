// ============================================================
// ff-signal-sf1 — Instruments Configuration (20 paires)
// ============================================================

import { Config, SymbolsConfig } from '../core/config_loader';

export interface Instrument {
  symbol: string;
  assetClass: 'forex' | 'metal' | 'crypto';
  primaryProvider: 'itick' | 'binance';
  secondaryProvider: 'fcs_api';
  itickSymbol ? : string;
  fcsSymbol: string;
  binanceSymbol ? : string;
}

export function loadInstruments(config: Config): Instrument[] {
  const instruments: Instrument[] = [];
  
  // Forex → iTick (primaire) + FCS API (secondaire)
  for (const pair of config.symbols.forex) {
    instruments.push({
      symbol: pair,
      assetClass: 'forex',
      primaryProvider: 'itick',
      secondaryProvider: 'fcs_api',
      itickSymbol: config.mapping.itick[pair] || pair.replace('/', ''),
      fcsSymbol: config.mapping.fcs_api[pair] || `FX:${pair.replace('/', '')}`,
    });
  }
  
  // Métaux → iTick (primaire) + FCS API (secondaire)
  for (const pair of config.symbols.metals) {
    instruments.push({
      symbol: pair,
      assetClass: 'metal',
      primaryProvider: 'itick',
      secondaryProvider: 'fcs_api',
      itickSymbol: config.mapping.itick[pair] || pair.replace('/', ''),
      fcsSymbol: config.mapping.fcs_api[pair] || `FX:${pair.replace('/', '')}`,
    });
  }
  
  // Crypto → Binance (primaire) + FCS API (secondaire)
  for (const pair of config.symbols.crypto) {
    instruments.push({
      symbol: pair,
      assetClass: 'crypto',
      primaryProvider: 'binance',
      secondaryProvider: 'fcs_api',
      binanceSymbol: config.mapping.binance[pair] || pair.replace('/', '').toLowerCase(),
      fcsSymbol: config.mapping.fcs_api[pair] || `BINANCE:${pair.replace('/', '').toUpperCase()}`,
    });
  }
  
  return instruments;
}

export function getInstrumentsByAssetClass(instruments: Instrument[], assetClass: string): Instrument[] {
  return instruments.filter((i) => i.assetClass === assetClass);
}

export function getForexInstruments(instruments: Instrument[]): Instrument[] {
  return instruments.filter((i) => i.assetClass === 'forex' || i.assetClass === 'metal');
}

export function getCryptoInstruments(instruments: Instrument[]): Instrument[] {
  return instruments.filter((i) => i.assetClass === 'crypto');
}

export function getInstrumentBySymbol(instruments: Instrument[], symbol: string): Instrument | undefined {
  return instruments.find((i) => i.symbol === symbol);
}

export function isWeekendInstrument(instrument: Instrument): boolean {
  return instrument.assetClass === 'crypto';
}