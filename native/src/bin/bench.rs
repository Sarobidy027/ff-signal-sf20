// ============================================================
// ff-signal-sf1 — Benchmark binaire (optionnel)
// ============================================================

use std::time::Instant;

fn main() {
    println!("=== ff-signal-sf1 Benchmark ===");

    // Benchmark FVG detection
    let start = Instant::now();
    let iterations = 100_000;
    for _ in 0..iterations {
        // Simuler un calcul
        let _x: f64 = (0..100).map(|i| (i as f64).sin()).sum();
    }
    let duration = start.elapsed();
    println!("{} iterations en {:?}", iterations, duration);
    println!("Latence moyenne: {:?} par opération", duration / iterations as u32);
    println!("Throughput: {} ops/sec", iterations as f64 / duration.as_secs_f64());
}