//! `Steam` folds the bundle's size gain on its own named voice.

use super::catalog::Event;
use super::presets::Preset;
use super::source::Who;
use super::voice::Voice;

/// `c3:7483-7484`: `steam` is `l("steam", min(1.3, 0.5 + 0.5 * n))`. The voice,
/// its limiter key, preset, rate and delay stay fixed: this is a gain fold, not
/// a `plays_with` re-route. Read `Layer::gain`, never the mixer's jitter.
#[test]
fn steam_folds_the_bundle_size_gain() {
    let gain = |n: f32| Event::Steam.route(Who::NONE, n, 0.0, 0.0).voices()[0].gain;
    for (n, want) in [
        (0.0, 0.5),
        (0.5, 0.75),
        (18.0 / 26.0, 0.5 + 0.5 * (18.0 / 26.0)),
        (0.8, 0.9),
        (1.0, 1.0),
    ] {
        assert!((gain(n) - want).abs() < 1e-6, "Steam n={n}: {}", gain(n));
    }
    assert!((gain(1.6) - 1.3).abs() < 1e-6, "Steam cap at n=1.6");
    assert!((gain(2.0) - 1.3).abs() < 1e-6, "Steam cap at n=2");

    let steam = Event::Steam.route(Who::NONE, 18.0 / 26.0, 0.0, 0.0);
    assert!(steam.audible);
    assert_eq!(steam.voices().len(), 1);
    assert_eq!(steam.voices()[0].preset, Preset::Splash);
    let named = steam.voices()[0];
    assert_eq!(named.voice, Some(Voice::Steam), "key moved off Voice");
    assert_eq!(named.rate, 1.0, "the arm has no R(n) rate");
    assert_eq!(named.delay, 0.0, "the arm has no delay");

    // Unrelated arms keep their own gain at the same magnitude. `BulletHit`,
    // `Bounce` and `HatOff` have their own folds, so they are not gain-1
    // controls here; c3:7495-7496 pins HatOff in tests/hatoff_gain_delay.rs.
    for e in [
        Event::Shot,
        Event::Bow,
        Event::ArrowHit,
        Event::MineArm,
        Event::Split,
    ] {
        let r = e.route(Who::NONE, 0.5, 0.0, 0.0);
        let g = r.voices()[0].gain;
        assert_eq!(g, 1.0, "{e:?} must not fold to Steam's law");
    }
}
