// ============================================================
// ff-signal-sf1 — Recovery Manager (CORRIGÉ FINAL v3)
// ============================================================

use crate::shared_types::{Candle, Signal};
use redis::{Client, Commands, Connection, RedisResult};
use serde_json;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct RecoveryManager {
    client: Option<Client>,
    prefix: String,
    ttl_candles: usize,
    ttl_zones: usize,
    ttl_signals: usize,
}

impl RecoveryManager {
    pub fn new(redis_url: Option<&str>, prefix: &str) -> Self {
        let client = redis_url.and_then(|url| Client::open(url).ok());
        Self {
            client,
            prefix: prefix.to_string(),
            ttl_candles: 86400 * 7,
            ttl_zones: 86400,
            ttl_signals: 3600,
        }
    }

    fn get_conn(&self) -> Option<Connection> {
        self.client.as_ref().and_then(|c| c.get_connection().ok())
    }

    pub fn save_candles(&self, symbol: &str, timeframe: &str, candles: &[Candle]) -> bool {
        if let Some(mut conn) = self.get_conn() {
            let key = format!("{}:candles:{}:{}", self.prefix, symbol, timeframe);
            let json = serde_json::to_string(candles).unwrap_or_default();
            let result: RedisResult<()> = conn.set_ex(&key, json, self.ttl_candles);
            result.is_ok()
        } else { false }
    }

    pub fn load_candles(&self, symbol: &str, timeframe: &str) -> Vec<Candle> {
        if let Some(mut conn) = self.get_conn() {
            let key = format!("{}:candles:{}:{}", self.prefix, symbol, timeframe);
            let result: RedisResult<String> = conn.get(&key);
            if let Ok(json) = result { serde_json::from_str(&json).unwrap_or_default() }
            else { Vec::new() }
        } else { Vec::new() }
    }

    pub fn save_signal(&self, signal: &Signal) -> bool {
        if let Some(mut conn) = self.get_conn() {
            let key = format!("{}:signals:{}", self.prefix, signal.id);
            let json = serde_json::to_string(signal).unwrap_or_default();
            let result: RedisResult<()> = conn.set_ex(&key, json, self.ttl_signals);
            result.is_ok()
        } else { false }
    }

    pub fn save_atr(&self, symbol: &str, timeframe: &str, atr: f64) -> bool {
        if let Some(mut conn) = self.get_conn() {
            let key = format!("{}:atr:{}:{}", self.prefix, symbol, timeframe);
            let result: RedisResult<()> = conn.set_ex(&key, atr, self.ttl_zones);
            result.is_ok()
        } else { false }
    }

    pub fn health_check(&self) -> bool {
        if let Some(mut conn) = self.get_conn() {
            let result: RedisResult<String> = redis::cmd("PING").query(&mut conn);
            result.map(|r| r == "PONG").unwrap_or(false)
        } else { false }
    }

    pub fn cleanup(&self) -> bool {
        if let Some(mut conn) = self.get_conn() {
            let _now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let pattern = format!("{}:*", self.prefix);
            let keys: RedisResult<Vec<String>> = conn.keys(&pattern);
            if let Ok(keys) = keys {
                for key in keys {
                    let ttl: RedisResult<i64> = conn.ttl(&key);
                    if let Ok(ttl) = ttl {
                        if ttl < 0 && ttl != -1 {
                            let _: RedisResult<()> = conn.del(&key);
                        }
                    }
                }
            }
            true
        } else { false }
    }
}