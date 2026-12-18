//! A wall or ground rebound names the bundle's `grenade-bounce` row (`c3:7224`, `:7498`).

use super::Mixer;
use super::catalog::Event;
use super::presets::Preset;
use super::source::{Brush, Who};

/// Seed one Bounce, then read its started name, priority, gain and layer count.
/// No symbol added by this slice is named here, so this compiles against the
/// old Arrow-only arm and fails on the row instead of failing to build.
fn bounce(who: Who, size: f32) -> (bool, u8, f32, usize) {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(Event::Bounce, who, size, 0.5, 1.0, 0.0);
    let named = m.started_voices()[0].voice.is_some();
    let priority = m.live_priorities()[0];
    let gain = m.last_voice().map(|v| v.0).unwrap_or(0.0);
    (named, priority, gain, m.started_voices().len())
}

/// `c3:7224` gives `grenade-bounce` `v(0.1215, 2, 2, 0.1)`: priority 2,
/// volume 0.1215, one named window, on top of the size fold at `:7498`.
#[test]
fn bounce_uses_the_bundles_own_name_row() {
    for size in [0.76_f32, 2.0] {
        let fold = 0.25 + 0.75 * size.min(1.0);
        let (named, priority, gain, layers) = bounce(Who::NONE, size);
        assert!(named, "Bounce kept the unnamed Arrow arm");
        assert_eq!(layers, 1, "Bounce changed its layer count");
        assert_eq!(priority, 2, "grenade-bounce priority");
        assert!(
            (0.1215 * fold * 0.85..=0.1215 * fold * 1.15).contains(&gain),
            "grenade-bounce gain {gain} at size {size}"
        );
    }
}

/// A known brush reads the same arm: the row is per name, not brush-conditional.
#[test]
fn bounce_row_is_not_brush_conditional() {
    for who in [
        Who::NONE,
        Who::new(Brush::Soldier),
        Who::new(Brush::Grenadier),
    ] {
        let (named, priority, _, layers) = bounce(who, 0.76);
        assert!(named, "{who:?} dropped the named row");
        assert_eq!(priority, 2, "{who:?} changed priority");
        assert_eq!(layers, 1, "{who:?} changed layer count");
    }
}

/// Bow arms keep their unnamed identity, fold and preset; ArrowHit and
/// HatOff now name their own rows (`c3:7528`, `:7496`) with gains intact.
#[test]
fn neighbouring_arrow_arms_keep_their_gain_and_preset() {
    for (event, gain) in [(Event::Bow, 1.0), (Event::BowDraw, 1.0)] {
        let layer = event.route(Who::NONE, 0.5, 0.0, 0.0).voices()[0];
        assert!(layer.voice.is_none(), "{event:?} named a voice");
        assert_eq!(layer.preset, Preset::Arrow, "{event:?} changed preset");
        assert!((layer.gain - gain).abs() < 1e-6, "{event:?} gain moved");
    }
    let arrow = Event::ArrowHit.route(Who::NONE, 0.5, 0.0, 0.0).voices()[0];
    assert!(arrow.voice.is_some(), "ArrowHit kept the unnamed Arrow arm");
    assert_eq!(arrow.preset, Preset::Arrow, "ArrowHit changed preset");
    assert!((arrow.gain - 0.8).abs() < 1e-6, "ArrowHit gain moved");
    let hat = Event::HatOff.route(Who::NONE, 0.5, 0.0, 0.0).voices()[0];
    assert!(hat.voice.is_some(), "HatOff kept the unnamed Arrow arm");
    assert!((hat.gain - 0.8).abs() < 1e-6, "HatOff gain moved");
    assert!((hat.delay - 0.08).abs() < 1e-6, "HatOff delay moved");
}
