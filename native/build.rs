// ============================================================
// ff-signal-sf1 — Build Script pour NAPI
// ============================================================

extern crate napi_build;

fn main() {
    napi_build::setup();
    println!("cargo:rerun-if-changed=src/");
}