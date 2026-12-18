//! `ArrowHit` folds the bundle's size gain on its direct Arrow arm.

use super::catalog::Event;
use super::names::Key;
use super::presets::Preset;
use super::source::{Brush, Who};

/// `c3:7525-7528`: `arrow-hit` is `l("arrow-hit", min(1, n + 0.3))` when `T(e)`
/// is false; every sim emitter passes `Who::NONE`, so that is the live branch.
/// The route now names `arrow-hit` (`c3:7528`) and keeps `Preset::Arrow`; no `hit-solid`
/// arm is reachable here.
#[test]
fn arrow_hit_folds_the_bundle_size_gain() {
    let layer = |n: f32| Event::ArrowHit.route(Who::NONE, n, 0.0, 0.0).voices()[0];
    for (n, want) in [(0.0, 0.3), (0.5, 0.8), (1.0, 1.0), (1.5, 1.0)] {
        let l = layer(n);
        assert!(
            (l.gain - want).abs() < 1e-6,
            "ArrowHit n={n}: gain {}",
            l.gain
        );
        assert_eq!(l.preset, Preset::Arrow, "family moved");
        assert!(l.voice.is_some(), "ArrowHit kept the unnamed Arrow arm");
        assert!(matches!(l.key, Key::Voice(_)), "limiter identity moved");
        assert_eq!(l.rate, 1.0, "the bundle arm passes rate 1");
        assert_eq!(l.delay, 0.0, "the bundle arm has no delay");
    }
    let r = Event::ArrowHit.route(Who::NONE, 0.5, 0.0, 0.0);
    assert!(r.audible);
    assert_eq!(r.voices().len(), 1);
}

/// A known brush reads the same direct arm: the fold belongs to size, not to
/// the brush-conditional set.
#[test]
fn arrow_hit_gain_is_not_brush_conditional() {
    for who in [Who::NONE, Who::new(Brush::Soldier), Who::new(Brush::Boar)] {
        let l = Event::ArrowHit.route(who, 0.5, 0.0, 0.0).voices()[0];
        assert!((l.gain - 0.8).abs() < 1e-6, "gain moved for {who:?}");
        assert_eq!(l.preset, Preset::Arrow);
    }
}

/// Neighbouring direct Arrow arms stay at gain 1, including at size 0.5.
/// `Throw` is excluded: `c3:7531-7532` folds its gain and gives `Who::NONE`
/// one `[t]` layer, checked below.
#[test]
fn neighbouring_arrow_arms_keep_gain_one() {
    for e in [Event::Bow, Event::BowDraw, Event::Shot] {
        let l = e.route(Who::NONE, 0.5, 0.0, 0.0).voices()[0];
        assert_eq!(l.gain, 1.0, "{e:?} folded a gain");
    }
}

/// `c3:7532`: a no-source caller takes the single `throw` arm, whose `c3:7531`
/// gain fold is `min(1.4,n)`. No `grenade-pin` layer and no delay ride along.
#[test]
fn throw_keeps_the_folded_single_layer_for_no_source() {
    let r = Event::Throw.route(Who::NONE, 0.5, 0.0, 0.0);
    assert_eq!(r.voices().len(), 1, "no-source Throw kept a second layer");
    let l = r.voices()[0];
    assert!((l.gain - 0.5).abs() < 1e-6, "Throw gain fold");
    assert_eq!(l.delay, 0.0, "Throw moved its start");
}
