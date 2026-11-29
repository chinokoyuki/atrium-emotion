// SPDX-License-Identifier: MIT
//! Replay — snapshot + seed = full replay state.
//!
//! Runs a simulation, takes a snapshot, then rebuilds a second engine from
//! the snapshot alone and shows that both continue bit-identically.

use atrium_emotion::{
    CircadianModulator, DriftParams, EmotionEngine, EmotionState, EmotionalInertia,
};

fn build(seed: u64) -> EmotionEngine {
    EmotionEngine::new(EmotionState::new(0.0, 0.0, 0.0), 0.08)
        .with_seed(seed)
        .with_drift(DriftParams::new(0.02, 0.02))
        .with_circadian(CircadianModulator::default())
        .with_inertia(EmotionalInertia::default())
}

fn run(engine: &mut EmotionEngine, ticks: u32) -> String {
    for h in 0..ticks {
        engine.tick_with_hour(8 + h % 12);
    }
    let s = engine.current();
    format!(
        "({:+.4}, {:+.4}, {:+.4})",
        s.pleasure, s.arousal, s.dominance
    )
}

fn main() {
    let mut original = build(0xC0FFEE);
    original.affect(&EmotionState::new(0.3, 0.1, 0.0));
    println!("warm-up 100 ticks -> {}", run(&mut original, 100));

    // Persist everything: snapshot (state + seed) as JSON.
    let snap = original.snapshot();
    let json = serde_json::to_string(&snap).expect("snapshot serializes");
    println!("snapshot JSON: {} bytes", json.len());

    // A fresh process would start here: deserialize, restore, continue.
    let restored_snap =
        serde_json::from_str::<atrium_emotion::EmotionSnapshot>(&json).expect("snapshot parses");
    let mut resumed = build(0xDEAD); // seed here gets overwritten by restore
    resumed.restore(&restored_snap);
    println!("resumed from snapshot (seed {})", resumed.seed());

    println!("original 100 more -> {}", run(&mut original, 100));
    println!("resumed  100 more -> {}", run(&mut resumed, 100));

    let a = run(&mut original, 1);
    let b = run(&mut resumed, 1);
    assert_eq!(a, b, "replay must match bit-for-bit");
    println!("continuations match bit-for-bit: {}", a);
}
