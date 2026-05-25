// ============================================================
// ff-signal-sf1 — Database (Redis Client Wrapper)
// ============================================================

import Redis, { Redis as RedisClient } from 'ioredis';
import { logger } from '../utils/logger';
import { RedisConfig } from './config_loader';

let redisClient: RedisClient | null = null;

export function createRedisConnection(config: RedisConfig): RedisClient {
  const client = new Redis({
    host: config.host,
    port: config.port,
    password: config.password || undefined,
    db: config.db,
    keyPrefix: `${config.key_prefix}:`,
    retryStrategy(times: number) {
      const delay = Math.min(times * 50, 2000);
      logger.warn(`Redis retry ${times}, delay ${delay}ms`);
      return delay;
    },
    maxRetriesPerRequest: 3,
    lazyConnect: true,
  });
  
  client.on('connect', () => {
    logger.info('🔴 Redis connected');
  });
  
  client.on('error', (err) => {
    logger.error('❌ Redis error:', err.message);
  });
  
  client.on('close', () => {
    logger.warn('⚠️  Redis connection closed');
  });
  
  return client;
}

export function getRedisClient(): RedisClient {
  if (!redisClient) {
    throw new Error('Redis client not initialized. Call createRedisConnection first.');
  }
  return redisClient;
}

export function setRedisClient(client: RedisClient): void {
  redisClient = client;
}

export async function closeRedisConnection(): Promise < void > {
  if (redisClient) {
    await redisClient.quit();
    redisClient = null;
    logger.info('🔴 Redis disconnected');
  }
}