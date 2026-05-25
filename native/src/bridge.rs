// ============================================================
// ff-signal-sf1 — Bridge NAPI (CORRIGÉ FINAL)
// ============================================================

use napi_derive::napi;
use std::sync::Arc;
use parking_lot::Mutex;

use crate::pipeline::Pipeline;
use crate::shared_types::Signal;

/// État global du moteur natif
static mut PIPELINE: Option<Arc<Mutex<Pipeline>>> = None;

/// Initialise le pipeline natif
#[napi]
pub fn init_pipeline(_config_path: Option<String>) -> napi::Result<bool> {
    let pipeline = Pipeline::new();
    unsafe {
        PIPELINE = Some(Arc::new(Mutex::new(pipeline)));
    }
    Ok(true)
}

/// Traite un tick et retourne un signal si détecté
#[napi]
pub fn process_tick(symbol: String, timeframe: String, tick_json: String) -> napi::Result<Option<Signal>> {
    let pipeline = unsafe {
        PIPELINE
            .as_ref()
            .ok_or_else(|| napi::Error::from_reason("Pipeline non initialisé"))?
    };

    let result = pipeline.lock().process_tick(&symbol, &timeframe, &tick_json);
    Ok(result)
}

/// Retourne la version du moteur natif
#[napi]
pub fn native_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Vérifie si le moteur est initialisé
#[napi]
pub fn is_initialized() -> bool {
    unsafe { PIPELINE.is_some() }
}