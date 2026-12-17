//! Layered arms and the per-event random gates.

use super::catalog::Event;
use super::events::Events;
use super::mixer::Mixer;
use super::presets::Preset;
use super::source::{Brush, Who};
use super::*;

fn presets(e: Event, who: Who, size: f32, random: f32) -> Vec<Preset> {
    e.route(who, size, random, 0.0)
        .voices()
        .iter()
        .map(|l| l.preset)
        .collect()
}

/// A strike starts every named voice that has samples, in order.
#[test]
fn a_strike_layers_its_voices() {
    // An Ape always names ape-smash; the gorilla call rides `n < 0.3` (`:7582-7586`).
    assert_eq!(
        presets(Event::Strike, Who::new(Brush::Ape), 1.0, 0.0),
        vec![Preset::Heavy]
    );
    assert_eq!(
        presets(Event::Strike, Who::new(Brush::Ape), 0.2, 0.0),
        vec![Preset::Heavy, Preset::Roar]
    );
    // A Roman charge at n >= 11 is the charge plus the crowd layer (`:7519-7522`).
    assert_eq!(
        presets(Event::Charge, Who::new(Brush::Roman), 12.0, 0.0),
        vec![Preset::Charge, Preset::Charge]
    );
}

/// The layers of one event start together, and each still obeys the pool cap
/// and its priority eviction.
#[test]
fn a_strike_emits_its_layers_in_one_event_and_the_cap_holds() {
    let ape = Who::new(Brush::Ape);
    let mut m = Mixer::new();
    m.play_event_from(Event::Strike, ape, 0.2, 50.0, 100.0, 0.0);
    assert_eq!(m.played(), 2, "one event must start both layers");
    assert!(m.live_voices() <= VOICES);

    // Every slot at priority 4: Heavy (4) evicts an equal one, Roar (10) too,
    // and a Hit (3) layer would be refused.
    let mut m = Mixer::new();
    m.fill_for_test();
    let before = m.played();
    m.play_event_from(Event::Strike, ape, 0.2, 50.0, 100.0, 0.0);
    assert_eq!(m.played(), before + 2, "layers skipped the eviction policy");
    assert_eq!(m.live_voices(), VOICES, "the pool cap moved");
}

/// The ring's routing stream is seeded: one seed reproduces every draw, two
/// seeds differ, and the draw is what the gates read.
#[test]
fn the_random_gates_follow_the_seed_and_reproduce() {
    let draws = |seed: u64| {
        let mut e = Events::seeded(seed);
        (0..64)
            .map(|_| {
                let seq = e.written();
                e.emit(Sfx::Ignite, 1.0);
                e.random(seq).expect("a stored draw")
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(draws(9), draws(9), "a fixed seed must reproduce");
    assert_ne!(draws(9), draws(10), "two seeds drew the same stream");

    let soldier = Who::new(Brush::Soldier);
    let chosen = |r: &[f32]| {
        r.iter()
            .map(|&o| Event::Ignite.route(soldier, 1.0, o, 0.0).audible)
            .collect::<Vec<_>>()
    };
    assert_ne!(
        chosen(&draws(9)),
        chosen(&draws(10)),
        "the gate chose the same voices under different seeds"
    );
}

/// Ignite's scream layer only on `o < 1/3` (`:7369`, `:7545`); the base
/// `ignite` is empty upstream, so the other side of the gate is silent.
#[test]
fn the_ignite_scream_waits_for_the_one_third_gate() {
    let soldier = Who::new(Brush::Soldier);
    let low = Event::Ignite.route(soldier, 1.0, 0.0, 0.0);
    let high = Event::Ignite.route(soldier, 1.0, 0.9, 0.0);
    assert!(low.audible);
    assert_eq!(low.voices()[0].preset, Preset::Scream);
    assert!(!high.audible, "ignite played without its scream layer");
}

/// Hurt's size gate: under `n = 0.4` the hit survives only if the draw beats
/// `0.2 + 0.8 * (1 - r)` (`:7512`).
#[test]
fn a_small_hurt_needs_the_random_draw() {
    let soldier = Who::new(Brush::Soldier);
    assert!(Event::Hurt.route(soldier, 0.2, 0.1, 1.0).audible);
    assert!(!Event::Hurt.route(soldier, 0.2, 0.9, 1.0).audible);
    assert!(Event::Hurt.route(soldier, 0.2, 0.5, 0.5).audible);
    assert!(!Event::Hurt.route(soldier, 0.2, 0.7, 0.5).audible);
    // A big hit ignores the gate.
    assert!(Event::Hurt.route(soldier, 1.0, 0.9, 1.0).audible);
}

/// Trample and Death add their animal call only on their own gates
/// (`:7627`, `:7644`).
#[test]
fn trample_and_death_calls_obey_their_gates() {
    let boar = Who::new(Brush::Boar);
    assert_eq!(Event::Trample.route(boar, 1.0, 0.2, 0.0).voices().len(), 2);
    assert_eq!(Event::Trample.route(boar, 1.0, 0.6, 0.0).voices().len(), 1);
    assert_eq!(Event::Death.route(boar, 1.0, 0.1, 0.0).voices().len(), 2);
    assert_eq!(Event::Death.route(boar, 1.0, 0.9, 0.0).voices().len(), 1);
}

/// Bounce folds the bundle's `0.25 + 0.75 * min(1, n)` gain into its Arrow layer
/// (`c3e6031.pretty.js:7497-7498`); the other direct Arrow arms stay at gain 1.
#[test]
fn bounce_folds_the_bundle_size_gain() {
    let bounce = |n: f32| Event::Bounce.route(Who::NONE, n, 0.0, 0.0);
    assert_eq!(bounce(0.0).voices()[0].gain, 0.25);
    assert_eq!(bounce(0.5).voices()[0].gain, 0.625);
    assert!(
        (bounce(0.76).voices()[0].gain - 0.82).abs() < 1e-6,
        "n=0.76 gain {}",
        bounce(0.76).voices()[0].gain
    );
    assert_eq!(bounce(2.0).voices()[0].gain, 1.0, "gain clamps at n >= 1");
    let mid = bounce(0.5);
    assert!(mid.audible);
    assert_eq!(mid.voices().len(), 1);
    assert_eq!(mid.voices()[0].preset, Preset::Arrow);
    // HatOff now folds its own bundle gain and delay (c3:7495-7496), so it is
    // not a gain-1 control here; tests/hatoff_gain_delay.rs pins its law.
    for e in [Event::ArrowHit, Event::Bow] {
        let r = e.route(Who::NONE, 0.5, 0.0, 0.0);
        assert_eq!(r.voices()[0].gain, 1.0, "{e:?} must not fold");
        assert_eq!(r.voices()[0].preset, Preset::Arrow, "{e:?} changed preset");
    }
}

/// The two direct Hit arms fold the bundle's size into their gain: `BulletHit`
/// `min(1.3, 0.6 + 0.4 * n)` and `Ricochet` `min(1, n + 0.2)` for `Who::NONE`
/// (`c3:7455-7462`). Read `Layer::gain`, never the mixer's jittered last voice.
#[test]
fn hit_presets_fold_the_bundle_size_gain() {
    let gain = |e: Event, n: f32| e.route(Who::NONE, n, 0.0, 0.0).voices()[0].gain;
    for (n, want) in [(0.0, 0.6), (0.5, 0.8), (1.0, 1.0), (1.5, 1.2)] {
        assert!(
            (gain(Event::BulletHit, n) - want).abs() < 1e-6,
            "BulletHit n={n}: {}",
            gain(Event::BulletHit, n)
        );
    }
    assert!(
        (gain(Event::BulletHit, 2.0) - 1.3).abs() < 1e-6,
        "BulletHit cap"
    );
    for (n, want) in [(0.5, 0.7), (0.6, 0.8), (1.0, 1.0)] {
        assert!(
            (gain(Event::Ricochet, n) - want).abs() < 1e-6,
            "Ricochet n={n}: {}",
            gain(Event::Ricochet, n)
        );
    }
    assert!(
        (gain(Event::Ricochet, 1.5) - 1.0).abs() < 1e-6,
        "Ricochet cap"
    );
    // Controls: the other direct arms keep gain 1 and their own presets.
    // HatOff folds its own bundle gain and delay now (c3:7495-7496).
    for (e, preset) in [
        (Event::Shot, Preset::Shot),
        (Event::Bow, Preset::Arrow),
        (Event::ArrowHit, Preset::Arrow),
    ] {
        let r = e.route(Who::NONE, 0.5, 0.0, 0.0);
        assert_eq!(r.voices()[0].gain, 1.0, "{e:?} must not fold");
        assert_eq!(r.voices()[0].preset, preset, "{e:?} changed preset");
    }
    let hit = Event::BulletHit.route(Who::NONE, 0.5, 0.0, 0.0);
    assert_eq!(hit.voices().len(), 1);
    assert!(hit.audible);
    assert_eq!(hit.voices()[0].preset, Preset::Hit);
}
