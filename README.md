# atrium-emotion

[![crates.io](https://img.shields.io/crates/v/atrium-emotion.svg)](https://crates.io/crates/atrium-emotion)
[![docs.rs](https://docs.rs/atrium-emotion/badge.svg)](https://docs.rs/atrium-emotion)
[![CI](https://github.com/chinokoyuki/atrium-emotion/actions/workflows/ci.yml/badge.svg)](https://github.com/chinokoyuki/atrium-emotion/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[中文说明](README_ZH.md)

A small affective-computing engine for Rust.

It maintains a 3-dimensional emotional state (Pleasure–Arousal–Dominance, after Mehrabian & Russell) and moves it around in ways that hold up to scrutiny: it drifts when idle, follows a daily rhythm, gets sticky when a mood lingers, and classifies the result into discrete labels — 11 basic ones, 22 compound ones.

## Where this fits

- Game NPCs that need an actual mood instead of a mood flag
- Chat agents whose tone should track history instead of resetting every turn
- Social robots, interactive fiction, affective-computing prototypes

## Install

```toml
[dependencies]
atrium-emotion = "0.4"
```

Requires Rust 1.82+.

## The 60-second tour

```rust
use atrium_emotion::{
    classify_compound, CircadianModulator, CompoundContext, DriftParams, EmotionDirection,
    EmotionEngine, EmotionState, EmotionalInertia, ReunionBurst,
};

let mut engine = EmotionEngine::new(EmotionState::new(0.0, 0.0, 0.0), 0.05)
    .with_drift(DriftParams::new(0.02, 0.01))          // idle wobble, bounded
    .with_circadian(CircadianModulator::default())     // morning / evening peaks
    .with_inertia(EmotionalInertia::default())         // moods get sticky
    .with_reunion_burst(ReunionBurst::default());      // return-after-absence response

// Events push the state around.
engine.affect(&EmotionState::new(0.6, 0.4, 0.2));

// Every tick: decay → drift → circadian offset → inertia update.
engine.tick_with_hour(14);

// Read the state.
let label = engine.current_label();
println!("{} {} ({})", label.emoji, label.name, label.en_name);

// Compound classification adds direction-aware nuance.
let ctx = CompoundContext {
    direction: EmotionDirection::UserDirected,
    ..Default::default()
};
if let Some(ce) = classify_compound(engine.current(), &ctx) {
    println!("compound: {} ({})", ce.name, ce.en_name);
}
```

Full runnable version: [`examples/quickstart.rs`](examples/quickstart.rs) (`cargo run --example quickstart`).

## How it works

State is a point in PAD space, each axis clamped to [-1, 1]. Each `tick()` applies, in order:

1. **Decay** — linear interpolation back toward the default state
2. **OU drift** — an Ornstein-Uhlenbeck process adds bounded, mean-reverting noise, so idle states still wobble
3. **Circadian offset** — a bimodal Gaussian (morning + evening peaks, both configurable) shifts arousal and pleasure by time of day
4. **Inertia** — if one label dominates ≥60% of recent history, sensitivity rises (up to 1.5×) and decay slows (down to 0.85×); variety resets it
5. **Longing drift** — if enabled, the baseline interpolates from neutral toward a separation baseline as absence time grows

Events call `affect()` with a PAD delta, scaled by current inertia sensitivity.

**Classification** is weighted nearest-neighbor over label centroids (arousal weighted ×1.2), with a neutral-zone precheck so near-zero states don't get mislabeled. **Compound emotions** layer on top: each has a PAD center, a radius, and a direction constraint (self / other / memory / neutral), so "guilt" and "gratitude" live in adjacent PAD regions but never collide.

## Reproducibility

`EmotionEngine::new` seeds its RNG from the OS, so independent runs diverge. Pin the seed when you need them not to:

```rust
let engine = EmotionEngine::new(default, 0.05)
    .with_seed(0xC0FFEE)
    .with_drift(DriftParams::new(0.02, 0.01));
```

Same seed, same call order — PAD values come out bit-identical, which covers replays and deterministic tests. If you drive a single step yourself, `DriftParams::step_with(&mut rng, current)` and `LongingParams::step_toward_with(&mut rng, current, target)` take any `rand::Rng`.

Since 0.4, snapshots carry the RNG's internal state: `snapshot()` serializes it, `restore()` puts it back, and a persisted simulation resumes the exact noise sequence it paused on — no extra bookkeeping. (`engine.seed()` reports the initial seed for display purposes.) See [`examples/replay.rs`](examples/replay.rs) (`cargo run --example replay`).

## Modules

| Module | What it does |
|---|---|
| `EmotionEngine` | core loop: decay + drift + circadian + inertia, snapshot/restore |
| `compound` | 22 compound emotions, direction-aware classification, mixed-emotion detection |
| `circadian` | bimodal daily rhythm |
| `longing` | separation intensity over time, baseline interpolation, expression gating |
| `reunion` | return-after-absence responses, relationship-stage gating, context variants |
| `anticipation_preloader` | gradual ramp-up toward a scheduled event |
| `disappointment_handler` | missed-appointment response with consecutive escalation |
| `longing_expression_channel` | throttled proactive expression (threshold / cooldown / session cap) |
| `longing_narrative_bridge` | converts waiting time into narrative text |

## Notes

- Emotion names ship in both Chinese and English (`name` / `en_name`). Built-in suggested phrases are Chinese; the numeric outputs (intensity, PAD offsets) are language-neutral, so bring your own phrase tables for other languages.
- All state types derive `Serialize`/`Deserialize`; `snapshot()` / `restore()` cover persistence.
- Benchmarks: `cargo bench`. The full engine tick is sub-microsecond territory — cheap enough for a per-frame game loop.

## Ecosystem

New in 0.2: `EmotionState::pad() -> [f32; 3]` — the PAD array plugs this crate into its siblings (all extracted from the same project):

```rust
let prosody = ProsodyMapper::map(engine.current().pad(), &lp); // → tts-prosody
let ctx = EmotionContext { ai_pad: engine.current().pad(), /* … */ }; // → cogmem
```

- [tts-prosody](https://crates.io/crates/tts-prosody) turns the PAD array into Piper / GPT-SoVITS synthesis parameters
- [cogmem](https://crates.io/crates/cogmem) stores the array in `EmotionContext::ai_pad` for emotional memory snapshots

## License

MIT
