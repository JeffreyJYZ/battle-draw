//! `HatOff` folds the bundle's size gain and start delay.

use super::Mixer;
use super::SAMPLE_RATE;
use super::catalog::Event;
use super::names::Key;
use super::presets::Preset;
use super::source::Who;

/// `c3:7495-7496`: `l("hat-off", min(1.2, 0.6 + 0.4 * n), 1, 0.08)`. The route
/// keeps `Key::Event(HatOff)` and `Preset::Arrow`; only gain and the start
/// offset move. Read `Layer::gain`/`Layer::delay`, never the mixer's jitter.
#[test]
fn hat_off_folds_the_bundle_gain_and_delay() {
    let route = |n: f32| Event::HatOff.route(Who::NONE, n, 0.0, 0.0);
    for (n, want) in [(0.0, 0.6), (0.5, 0.8), (1.0, 1.0), (1.5, 1.2), (2.0, 1.2)] {
        let layer = route(n).voices()[0];
        assert!(
            (layer.gain - want).abs() < 1e-6,
            "HatOff n={n}: gain {}",
            layer.gain
        );
        assert!(
            (layer.delay - 0.08).abs() < 1e-6,
            "HatOff n={n}: delay {}",
            layer.delay
        );
        assert_eq!(layer.rate, 1.0, "the bundle arm passes rate 1");
        assert_eq!(layer.preset, Preset::Arrow, "the family stays Arrow");
        assert_eq!(
            layer.key,
            Key::Event(Event::HatOff),
            "limiter identity moved"
        );
    }
    let hit = route(1.0);
    assert!(hit.audible);
    assert_eq!(hit.voices().len(), 1);
}

/// The 0.08 s layer delay becomes a real start offset in the mixer
/// (`mixer/play.rs:133-146`): `wait = layer.delay * SAMPLE_RATE` frames while
/// the slot is already held, so the field is not dead state.
#[test]
fn hat_off_delay_holds_its_pool_slot_before_sounding() {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(Event::HatOff, Who::NONE, 1.0, 0.0, 1.0, 0.0);
    let views = m.live_views();
    assert_eq!(views.len(), 1, "one audible HatOff layer");
    assert_eq!(
        views[0].wait,
        0.08 * SAMPLE_RATE as f32,
        "HatOff start offset"
    );
}

/// Neighbouring direct arms are unaffected: gain 1, no delay, own presets.
/// The landed `Bounce` fold is a control, not a gain-1 assertion.
#[test]
fn neighbouring_direct_arms_keep_gain_one_and_no_delay() {
    for e in [
        Event::Bow,
        Event::BowDraw,
        Event::ArrowHit,
        Event::Throw,
        Event::Shot,
    ] {
        let layer = e.route(Who::NONE, 0.5, 0.0, 0.0).voices()[0];
        assert_eq!(layer.gain, 1.0, "{e:?} folded a gain");
        assert_eq!(layer.delay, 0.0, "{e:?} moved its start");
    }
    let bounce = Event::Bounce.route(Who::NONE, 0.5, 0.0, 0.0).voices()[0];
    assert_eq!(bounce.gain, 0.625, "the landed Bounce fold moved");
    assert_eq!(bounce.delay, 0.0, "Bounce has no start offset");
}
