//! Per-layer parameters and the name-level gates: gain, rate and delay from the
//! arm table (`c3e6031.pretty.js:7452-7698`), and `perSecond` / `burst` / `always`
//! keyed by reference sound name (`:7205-7356`).

use super::catalog::Event;
use super::mixer::Mixer;
use super::names::GATES;
use super::source::{Brush, Who};
use super::voice::Voice;
use super::*;

/// Starts go in rank order, not arm order (`:8164-8177`, `:8214`): an Ape's
/// strike names ape-smash (`c3:7268`) before gorilla (`:7285`), and the
/// ape-smash row's priority outranks the gorilla row's now that both read their
/// own bundle rows instead of the Heavy and Roar representatives.
#[test]
fn starts_are_rank_sorted_not_arm_ordered() {
    let mut m = Mixer::new();
    m.play_event_from(Event::Strike, Who::new(Brush::Ape), 0.2, 50.0, 100.0, 0.0);
    let priority = |v: Voice| {
        GATES[v.gate().expect("a named gate row") as usize]
            .row
            .priority
    };
    assert_eq!(
        m.live_priorities(),
        vec![priority(Voice::ApeSmash), priority(Voice::Gorilla)],
        "the arm's first layer took the first slot"
    );
}

/// A landing is one of the three reference sounds (`_t`, `:11362-11374`): dry
/// ground is `land`, water is `splash`, and an aquatic body out of water is
/// `flop`. All three route and start.
#[test]
fn a_landing_plays_its_sound() {
    for sfx in [Sfx::Land, Sfx::Flop, Sfx::Splash] {
        let mut m = Mixer::new();
        m.play(sfx);
        assert_eq!(m.played(), 1, "{sfx:?} started nothing");
    }
}

/// Two layers of one event carry the arm table's own gain and rate (`:7639`,
/// `:7644`): a Boar's death is `death` at 0.7 / 1.0 and `boar` at 0.8 / 1.05.
#[test]
fn layers_of_one_event_differ_in_gain_and_rate() {
    let route = Event::Death.route(Who::new(Brush::Boar), 1.0, 0.0, 0.0);
    let layers = route.voices();
    assert_eq!(layers.len(), 2, "Boar death should name two layers");
    assert_ne!(layers[0].gain, layers[1].gain, "layer gains are equal");
    assert_ne!(layers[0].rate, layers[1].rate, "layer rates are equal");
}

/// A delayed layer holds its pool slot but reads nothing until its own delay has
/// passed (`:7521`, `:8550`): the Roman charge crowd starts 0.18 s late.
#[test]
fn a_delayed_layer_starts_late_by_its_own_delay() {
    let mut m = Mixer::new();
    m.play_event_from(
        Event::Charge,
        Who::new(Brush::Roman),
        12.0,
        50.0,
        100.0,
        0.0,
    );
    let before = m.live_views();
    assert_eq!(before.len(), 2, "charge should name two layers");
    assert_eq!(before[0].wait, 0.0);
    let delay = before[1].wait;
    assert!(delay > 0.0, "the crowd layer carries no delay");

    // Render all but the last 100 frames of the delay: still silent, slot held.
    let mut buf = vec![0.0f32; (delay as usize - 100) * 2];
    m.mix_into(&mut buf);
    let mid = m.live_views();
    assert_eq!(mid.len(), 2, "the delayed voice freed its slot early");
    assert_eq!(mid[1].pos, 0.0, "the delayed layer read before its delay");
    assert!(mid[1].wait > 0.0);
    assert!(mid[0].pos > 0.0, "the base layer never started");

    // Two hundred more frames: the delay runs out and the layer starts.
    let mut buf = vec![0.0f32; 200 * 2];
    m.mix_into(&mut buf);
    let after = m.live_views();
    assert_eq!(after[1].wait, 0.0);
    assert!(after[1].pos > 0.0, "the delayed layer never started");
}

/// `:7667-7669`: the peel splash at size 0.35 (`sim/terrain_peel.rs:28`) carries
/// the bundle's `min(1, 0.4 + 0.6n)` gain and `R(n)` rate at construction, not
/// the default 1/1 a direct arm used to leave. Every other single-voice arm
/// with a size term is folded the same way (`:7485-7488`, `:7535`, `:7681-7690`).
#[test]
fn direct_arms_carry_their_gain_and_rate_at_construction() {
    let peel = Event::Splash.route(Who::NONE, 0.35, 0.0, 0.0);
    let layer = &peel.voices()[0];
    assert_eq!(layer.voice, Some(Voice::Splash));
    assert!((layer.gain - 0.61).abs() < 1e-6, "peel gain {}", layer.gain);
    assert!((layer.rate - 1.25).abs() < 1e-6, "peel rate {}", layer.rate);

    let cases = [
        (Event::Split, 0.35, 1.0, 1.25),
        (Event::Land, 0.35, 0.475, 1.25),
        (Event::Flop, 0.35, 0.8, 1.0),
        (Event::Explosion, 0.35, 0.675, 1.25),
        (Event::Tongue, 0.35, 1.0, 1.25),
        (Event::IceBreak, 0.35, 0.87, 1.25),
        (Event::IceCrack, 0.35, 0.8, 1.1),
        (Event::IceCrack, 2.0, 1.2, 0.9),
    ];
    for (event, size, gain, rate) in cases {
        let route = event.route(Who::NONE, size, 0.0, 0.0);
        let l = &route.voices()[0];
        assert!((l.gain - gain).abs() < 1e-6, "{event:?} gain {}", l.gain);
        assert!((l.rate - rate).abs() < 1e-6, "{event:?} rate {}", l.rate);
    }
}

/// `burst` skips the full 8-per-frame cap (`:8221`) on `lightning-water` only
/// (`:7242`): its Spell neighbours, `raise` and `teleport` included, do not.
#[test]
fn only_the_burst_name_skips_a_full_frame_cap() {
    let mut m = Mixer::new();
    for _ in 0..FRAME_STARTS {
        m.play(Sfx::Spawn); // Place: max 99, no flags
    }
    assert_eq!(m.played(), FRAME_STARTS as u64);
    let before = m.played();
    m.play_event(Event::Lightning, 1.0, 50.0, 100.0); // Electric: not burst
    assert_eq!(
        m.played(),
        before,
        "a non-burst Electric leaked the preset's burst"
    );
    m.play_event(Event::Raise, 1.0, 50.0, 100.0); // Spell: not burst either
    assert_eq!(m.played(), before, "raise leaked the preset's burst");
    m.play_event(Event::WaterShock, 1.0, 50.0, 100.0); // lightning-water: burst
    assert!(
        m.played() > before,
        "the burst name was refused by the frame cap"
    );
}

/// `always` belongs to the two Roman charge names (`:7250-7251`), not to the
/// Charge preset: a gator-hiss is refused by a full frame cap.
#[test]
fn only_the_roman_charge_names_are_always() {
    let mut m = Mixer::new();
    for _ in 0..FRAME_STARTS {
        m.play(Sfx::Spawn);
    }
    let before = m.played();
    m.play_event_from(
        Event::Charge,
        Who::new(Brush::Alligator),
        1.0,
        50.0,
        100.0,
        0.0,
    );
    assert_eq!(m.played(), before, "gator-hiss leaked the preset's always");
}

/// `always` skips the frame cap too (`:8221-8224`), as the Roman charge does.
#[test]
fn an_always_sound_skips_a_full_frame_cap() {
    let mut m = Mixer::new();
    for _ in 0..FRAME_STARTS {
        m.play(Sfx::Spawn);
    }
    let before = m.played();
    m.play_event_from(
        Event::Charge,
        Who::new(Brush::Roman),
        12.0,
        50.0,
        100.0,
        0.0,
    );
    assert_eq!(
        m.played(),
        before + 2,
        "always layers refused by the frame cap"
    );
}
