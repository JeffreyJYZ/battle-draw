//! Boar's Ignite gain and the Boar/Rat name rows (`c3:7548`, `:7230`, `:7278`).
//!
//! Every assertion reads a routed event or a mixer result. No symbol added by
//! this slice is named, so the module compiles against the pre-slice source and
//! fails on the old values instead of failing to build.

use super::Mixer;
use super::catalog::Event;
use super::presets::Preset;
use super::source::{Brush, Who};
use super::voice::Voice;

/// Seed one event and read the first started voice's name, priority, gain and
/// layer count. No gate or row symbol added by this slice is named here.
fn level(event: Event, who: Who, size: f32, random: f32) -> (Option<Voice>, u8, f32, usize) {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(event, who, size, 0.5, 1.0, random);
    let named = m.started_voices()[0].voice;
    let priority = m.live_priorities()[0];
    let gain = m.last_voice().map(|v| v.0).unwrap_or(0.0);
    (named, priority, gain, m.started_voices().len())
}

/// The mixer's jitter spans 0.85..1.15 around `row.volume * layer.gain`.
fn in_band(volume: f32, fold: f32, gain: f32) -> bool {
    (volume * fold * 0.85..=volume * fold * 1.15).contains(&gain)
}

/// `c3:7542-7548`: a non-undead Boar's Ignite names `boar-hit` at gain 1.1 on
/// top of the empty `ignite` arm. Only this layer's gain moves.
#[test]
fn boar_ignite_names_boar_hit_at_gain_1_1() {
    for size in [0.5_f32, 1.0, 2.0] {
        let who = Who::new(Brush::Boar);
        let route = Event::Ignite.route(who, size, 0.9, 0.0);
        let layers = route.voices();
        assert_eq!(layers.len(), 1, "ignite layer count moved at {size}");
        assert_eq!(layers[0].voice, Some(Voice::BoarHit));
        assert_eq!(layers[0].preset, Preset::Roar, "boar-hit family moved");
        assert!(
            (layers[0].gain - 1.1).abs() < 1e-6,
            "boar-hit ignite gain {} at {size}",
            layers[0].gain
        );
    }
}

/// `c3:7230` gives `boar-hit` `v(0.2, 2, 3, 0.08)`, no budget. The Hurt arm
/// (`c3:7511`) now starts at priority 3 and volume 0.2 with the 1.2 size fold.
#[test]
fn boar_hurt_uses_its_own_name_row() {
    let (named, priority, gain, layers) = level(Event::Hurt, Who::new(Brush::Boar), 1.0, 0.5);
    assert_eq!(named, Some(Voice::BoarHit), "Hurt lost the boar-hit name");
    assert_eq!(layers, 1, "Hurt changed its layer count");
    assert_eq!(priority, 3, "boar-hit priority");
    assert!(in_band(0.2, 1.2, gain), "boar-hit hurt gain {gain}");
}

/// `c3:7278` gives `rat-bite` `v(0.14, 2, 2, 0.12)`, no budget. The Rat strike
/// (`c3:7594`) now starts at priority 2 and volume 0.14 with no size fold.
#[test]
fn rat_strike_uses_its_own_name_row() {
    let who = Who::new(Brush::Rat);
    let route = Event::Strike.route(who, 1.0, 0.9, 0.0);
    assert_eq!(route.voices().len(), 1, "the optional Rat call fired");
    assert_eq!(route.voices()[0].voice, Some(Voice::RatBite));
    let (named, priority, gain, layers) = level(Event::Strike, who, 1.0, 0.9);
    assert_eq!(named, Some(Voice::RatBite), "Strike lost the rat-bite name");
    assert_eq!(layers, 1, "Strike changed its layer count");
    assert_eq!(priority, 2, "rat-bite priority");
    assert!(in_band(0.14, 1.0, gain), "rat-bite gain {gain}");
}

/// Unaffected arms: the person's Ignite scream gate, the Giant's own Hurt row,
/// the Alligator's gator-bite row and the Rat's optional-call draw stay put.
#[test]
fn neighbouring_ignite_hurt_and_strike_arms_keep_their_rows() {
    let person = Who::new(Brush::Soldier);
    let route = Event::Ignite.route(person, 1.0, 0.0, 0.0);
    assert_eq!(route.voices().len(), 1, "the person's scream gate moved");
    assert_eq!(route.voices()[0].voice, Some(Voice::Scream));
    assert_eq!(
        Event::Ignite.route(person, 1.0, 0.9, 0.0).voices().len(),
        0,
        "a missed scream draw became audible"
    );
    let (named, priority, gain, layers) = level(Event::Ignite, person, 1.0, 0.0);
    assert_eq!(named, Some(Voice::Scream));
    assert_eq!(layers, 1, "Ignite changed its layer count");
    assert_eq!(priority, 6, "scream priority");
    assert!(in_band(0.12, 1.0, gain), "scream gain {gain}");

    let (named, priority, gain, _) = level(Event::Hurt, Who::new(Brush::Giant), 1.0, 0.5);
    assert_eq!(named, Some(Voice::GiantHit));
    assert_eq!(priority, 5, "giant-hit priority");
    assert!(in_band(0.25, 1.2, gain), "giant-hit gain {gain}");

    let (named, priority, gain, _) = level(Event::Strike, Who::new(Brush::Alligator), 1.0, 0.9);
    assert_eq!(named, Some(Voice::GatorBite));
    assert_eq!(priority, 6, "gator-bite priority");
    assert!(in_band(0.3, 1.0, gain), "gator-bite gain {gain}");

    let route = Event::Strike.route(Who::new(Brush::Rat), 1.0, 0.0, 0.0);
    assert_eq!(route.voices().len(), 2, "the Rat call gate moved");
}
