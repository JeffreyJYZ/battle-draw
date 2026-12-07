//! WaterShock (`c3e6031.pretty.js:7467-7482`): the multi-layer arm, its seeded
//! count, and the caps every one of its layers still passes.

use super::catalog::Event;
use super::events::Events;
use super::mixer::Mixer;
use super::presets::{PRESETS, Preset};
use super::source::Who;
use super::*;

/// One ring draw, after queuing an event to advance the ring's stream.
fn draw(e: &mut Events) -> f32 {
    let seq = e.written();
    e.emit(Sfx::MeleeHit, 1.0);
    e.random(seq).expect("a stored draw")
}

/// The layer count WaterShock resolves to for `n` consecutive ring draws.
fn counts(seed: u64, n: usize) -> Vec<usize> {
    let mut e = Events::seeded(seed);
    (0..n)
        .map(|_| {
            Event::WaterShock
                .route(Who::NONE, 1.0, draw(&mut e), 0.0)
                .voices()
                .len()
        })
        .collect()
}

/// The count is 3..=8, reproduces under one seed and differs under another
/// (the brief's count rule; the bundle derives it from `n`, `:7468`).
#[test]
fn the_water_shock_count_is_three_to_eight_and_follows_the_seed() {
    let a = counts(9, 64);
    assert!(
        a.iter().all(|c| (3..=8).contains(c)),
        "count out of range: {a:?}"
    );
    assert_eq!(a, counts(9, 64), "a fixed seed must reproduce");
    assert_ne!(a, counts(10, 64), "two seeds drew the same counts");
    let mut seen = a;
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.first(), Some(&3), "the low end never came up");
    assert_eq!(seen.last(), Some(&8), "the high end never came up");
}

/// Every layer is `lightning-water` (the Spell group) with the reference's
/// gain `0.6 + 0.4r`, rate `0.85 + 0.35r` and, after the first, delay
/// `0.35r` (`:7473-7479`).
#[test]
fn the_water_shock_layers_stagger_with_the_reference_ranges() {
    let route = Event::WaterShock.route(Who::NONE, 1.0, 0.37, 0.0);
    let layers = route.voices();
    assert!((3..=8).contains(&layers.len()), "count {}", layers.len());
    assert_eq!(layers[0].delay, 0.0, "the first layer must not be delayed");
    for (i, l) in layers.iter().enumerate() {
        assert_eq!(l.preset, Preset::Spell);
        assert!((0.6..1.0).contains(&l.gain), "gain {}", l.gain);
        assert!((0.85..1.2).contains(&l.rate), "rate {}", l.rate);
        if i > 0 {
            assert!((0.0..0.35).contains(&l.delay), "delay {}", l.delay);
            assert_ne!(l.gain, layers[i - 1].gain, "layer {i} repeated a gain");
        }
    }
    // The same draw always rebuilds the same layers.
    let again = Event::WaterShock.route(Who::NONE, 1.0, 0.37, 0.0);
    assert_eq!(again.voices(), layers);
}

/// All layers of one event pass the same gates: Spell's `max * (2 - r)`
/// window allows two starts at rest, whatever the count, and the pool holds.
#[test]
fn every_started_water_shock_layer_passes_the_same_caps() {
    let mut m = Mixer::new();
    m.play_event(Event::WaterShock, 1.0, 50.0, 100.0);
    assert_eq!(m.played(), 2, "the per-sound window did not hold");
    assert!(m.live_voices() <= VOICES);
}

/// At a full frame cap WaterShock still starts only what the remaining caps
/// allow: `burst` skips the frame cap (`:8221`), the per-sound window does not.
#[test]
fn a_water_shock_at_the_frame_cap_starts_only_what_the_caps_allow() {
    let mut m = Mixer::new();
    for _ in 0..FRAME_STARTS {
        m.play(Sfx::Spawn); // Place: no frame exemption
    }
    assert_eq!(m.played(), FRAME_STARTS as u64);
    let before = m.played();
    m.play_event(Event::WaterShock, 1.0, 50.0, 100.0);
    assert_eq!(m.played(), before + 2, "the Spell window did not hold");
}

/// A full pool of louder voices refuses every WaterShock layer, even though the
/// window let them through (`:8515-8527`).
#[test]
fn a_full_pool_of_louder_voices_refuses_the_water_shock() {
    let mut m = Mixer::new();
    m.fill_for_test_at(PRESETS[Preset::Spell as usize].priority + 1);
    let before = m.played();
    m.play_event(Event::WaterShock, 1.0, 50.0, 100.0);
    assert_eq!(m.played(), before, "a Spell layer evicted a louder voice");
    assert_eq!(m.live_voices(), VOICES);
}
