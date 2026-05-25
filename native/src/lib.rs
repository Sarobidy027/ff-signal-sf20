// ============================================================
// ff-signal-sf1 — Librairie principale (CORRIGÉ FINAL)
// ============================================================

pub mod bridge;
pub mod config;
pub mod engine;
pub mod pipeline;
pub mod shared_types;
pub mod types;

use napi_derive::napi;
use std::sync::Once;
use log::info;

static INIT: Once = Once::new();

/// Initialise le moteur natif (logging, configuration).
/// Doit être appelé une fois au démarrage.
#[napi]
pub fn init_native_engine(config_path: Option<String>) -> napi::Result<bool> {
    let mut success = true;
    INIT.call_once(|| {
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
            .format_timestamp_millis()
            .init();

        info!("🚀 ff-signal-sf1 native engine initializing...");

        if let Some(path) = config_path {
            match config::load_config(&path) {
                Ok(cfg) => {
                    info!("Configuration chargée depuis: {}", path);
                    info!("Symboles forex: {}", cfg.symbols.forex.len());
                    info!("Symboles crypto: {}", cfg.symbols.crypto.len());
                    info!("Timeframes: {}", cfg.timeframes.all.len());
                }
                Err(e) => {
                    log::error!("Erreur chargement config: {}", e);
                    success = false;
                }
            }
        }

        info!("✅ Native engine ready");
    });
    Ok(success)
}

/// Retourne la version du moteur natif
#[napi]
pub fn get_native_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Calcule un score de confiance pour une stratégie donnée
#[napi]
pub fn compute_confidence(
    strategy: String,
    tools_triggered: Vec<String>,
    score: f64,
    risk_reward: f64,
) -> napi::Result<f64> {
    let result = engine::hybrid::compute_confidence(&strategy, &tools_triggered, score, risk_reward);
    Ok(result)
}