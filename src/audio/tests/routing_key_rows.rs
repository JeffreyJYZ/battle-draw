//! The four remaining direct arms name their own bundle sounds. No symbol
//! added by this slice is named here, so this module compiles against the
//! unnamed preset arms and fails on the name, key and level instead.

use super::Mixer;
use super::catalog::Event;
use super::names::Key;
use super::presets::Preset;
use super::source::{Brush, Who};

/// Seed one event through the mixer's own stream: named flag, live priority,
/// jittered gain and layer count. No new enum variant is referenced.
fn level(event: Event, who: Who, size: f32, random: f32) -> (bool, u8, f32, usize) {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(event, who, size, 0.5, 1.0, random);
    let named = m.started_voices()[0].voice.is_some();
    let priority = m.live_priorities()[0];
    let gain = m.last_voice().map(|v| v.0).unwrap_or(0.0);
    (named, priority, gain, m.started_voices().len())
}

/// The mixer's jitter spans 0.85..1.15 around `row.volume * layer.gain`.
fn band(volume: f32, fold: f32, gain: f32) -> bool {
    (volume * fold * 0.85..=volume * fold * 1.15).contains(&gain)
}

/// The arm's family, limiter class, gain fold, rate and delay.
fn arm(event: Event, who: Who, size: f32) -> (Preset, bool, f32, f32, f32) {
    let l = event.route(who, size, 0.0, 0.0).voices()[0];
    (
        l.preset,
        matches!(l.key, Key::Voice(_)),
        l.gain,
        l.rate,
        l.delay,
    )
}

/// `c3:7283` gives `flop` `v(0.18,1,1,0.15)`; `c3:7688` names it at gain 0.8.
#[test]
fn flop_reads_its_own_row() {
    let (named, priority, gain, layers) = level(Event::Flop, Who::NONE, 0.35, 0.5);
    assert!(named, "Flop kept the unnamed Thud arm");
    assert_eq!(layers, 1, "Flop layer count moved");
    assert_eq!(priority, 1, "flop priority");
    assert!(band(0.18, 0.8, gain), "flop gain {gain}");
    let (preset, key_voice, fold, rate, delay) = arm(Event::Flop, Who::NONE, 0.35);
    assert_eq!(preset, Preset::Thud, "Flop family moved");
    assert!(key_voice, "flop limiter key is not its own name");
    assert!((fold - 0.8).abs() < 1e-6, "flop gain fold moved");
    assert!((rate - 1.0).abs() < 1e-6, "flop rate moved");
    assert!(delay.abs() < 1e-6, "flop delay moved");
}

/// `c3:7213` gives `arrow-hit` `v(0.16,2,2,0.12)`; `c3:7528` names the
/// non-`T(e)` arm that every live emitter takes. The size fold stays.
#[test]
fn arrow_hit_reads_its_own_row_across_sizes() {
    for n in [0.0_f32, 0.5, 1.0, 1.5] {
        let fold = (n + 0.3).min(1.0);
        let (named, priority, gain, layers) = level(Event::ArrowHit, Who::NONE, n, 0.5);
        assert!(named, "ArrowHit n={n} kept the unnamed Arrow arm");
        assert_eq!(layers, 1, "ArrowHit n={n} layer count moved");
        assert_eq!(priority, 2, "arrow-hit n={n} priority");
        assert!(band(0.16, fold, gain), "arrow-hit n={n} gain {gain}");
        let (preset, key_voice, lfold, rate, delay) = arm(Event::ArrowHit, Who::NONE, n);
        assert_eq!(preset, Preset::Arrow, "ArrowHit n={n} family moved");
        assert!(key_voice, "arrow-hit n={n} limiter key is not its own name");
        assert!((lfold - fold).abs() < 1e-6, "ArrowHit n={n} fold moved");
        assert!((rate - 1.0).abs() < 1e-6, "ArrowHit n={n} rate moved");
        assert!(delay.abs() < 1e-6, "ArrowHit n={n} delay moved");
    }
}

/// `c3:7233` gives `hat-off` `v(0.22,2,4,0.15)`; `c3:7496` keeps the fold
/// and the +0.08 s start while the name and limiter key move.
#[test]
fn hat_off_reads_its_own_row_and_keeps_the_delay() {
    for n in [0.0_f32, 0.5, 1.0, 1.5, 2.0] {
        let fold = (0.6 + 0.4 * n).min(1.2);
        let (named, priority, gain, layers) = level(Event::HatOff, Who::NONE, n, 0.5);
        assert!(named, "HatOff n={n} kept the unnamed Arrow arm");
        assert_eq!(layers, 1, "HatOff n={n} layer count moved");
        assert_eq!(priority, 4, "hat-off n={n} priority");
        assert!(band(0.22, fold, gain), "hat-off n={n} gain {gain}");
        let (preset, key_voice, lfold, rate, delay) = arm(Event::HatOff, Who::NONE, n);
        assert_eq!(preset, Preset::Arrow, "HatOff n={n} family moved");
        assert!(key_voice, "hat-off n={n} limiter key is not its own name");
        assert!((lfold - fold).abs() < 1e-6, "HatOff n={n} fold moved");
        assert!((rate - 1.0).abs() < 1e-6, "HatOff n={n} rate moved");
        assert!((delay - 0.08).abs() < 1e-6, "HatOff n={n} delay moved");
    }
}

/// `c3:7210` gives `hit-solid` `v(0.15,2,2,0.12)`; `c3:7461` is the only
/// reachable arm, the `e < 0` Ricochet. Its size fold and Hit family stay.
#[test]
fn ricochet_reads_hit_solid_on_the_live_arm() {
    for n in [0.5_f32, 0.6, 1.0, 1.5] {
        let fold = (n + 0.2).min(1.0);
        let (named, priority, gain, layers) = level(Event::Ricochet, Who::NONE, n, 0.5);
        assert!(named, "Ricochet n={n} kept the unnamed Hit arm");
        assert_eq!(layers, 1, "Ricochet n={n} layer count moved");
        assert_eq!(priority, 2, "hit-solid n={n} priority");
        assert!(band(0.15, fold, gain), "hit-solid n={n} gain {gain}");
        let (preset, key_voice, lfold, rate, delay) = arm(Event::Ricochet, Who::NONE, n);
        assert_eq!(preset, Preset::Hit, "hit-solid n={n} family moved");
        assert!(key_voice, "hit-solid n={n} limiter key is not its own name");
        assert!((lfold - fold).abs() < 1e-6, "Ricochet n={n} fold moved");
        assert!((rate - 1.0).abs() < 1e-6, "Ricochet n={n} rate moved");
        assert!(delay.abs() < 1e-6, "Ricochet n={n} delay moved");
    }
}

/// The rows are per name, not brush-conditional: a known brush keeps each
/// name and its single layer.
#[test]
fn routing_key_rows_are_not_brush_conditional() {
    for event in [Event::Flop, Event::ArrowHit, Event::HatOff, Event::Ricochet] {
        for who in [Who::NONE, Who::new(Brush::Soldier), Who::new(Brush::Boar)] {
            let (named, _, _, layers) = level(event, who, 0.5, 0.5);
            assert!(named, "{event:?} lost its name for {who:?}");
            assert_eq!(layers, 1, "{event:?} layer count moved for {who:?}");
        }
    }
}

/// Unaffected direct arms, the landed name rows and the Death/Land family
/// keep their own identity, gain and preset.
#[test]
fn unaffected_arms_and_rows_stay_put() {
    for event in [Event::Bow, Event::BowDraw, Event::Throw] {
        let l = event.route(Who::NONE, 0.5, 0.0, 0.0).voices()[0];
        assert!(l.voice.is_none(), "{event:?} gained a name");
        assert_eq!(l.preset, Preset::Arrow, "{event:?} family moved");
        assert!((l.gain - 1.0).abs() < 1e-6, "{event:?} gain moved");
    }
    let land = Event::Land.route(Who::NONE, 0.35, 0.0, 0.0).voices()[0];
    assert_eq!(land.preset, Preset::Thud, "Land family moved");
    assert!((land.gain - 0.475).abs() < 1e-6, "Land gain moved");
    let bullet = level(Event::BulletHit, Who::NONE, 0.5, 0.5);
    assert!(bullet.0, "BulletHit lost its name");
    assert_eq!(bullet.1, 4, "bullet-hit priority moved");
    let bounce = level(Event::Bounce, Who::NONE, 0.76, 0.5);
    assert!(bounce.0, "Bounce lost its name");
    assert_eq!(bounce.1, 2, "grenade-bounce priority moved");
}
