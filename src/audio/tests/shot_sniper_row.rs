//! A Sniper's launch names the bundle's `shot-sniper` row (`c3:7207`, `:7454`).

use super::Mixer;
use super::catalog::Event;
use super::presets::Preset;
use super::source::{Brush, Who};

/// Seed one Shot and read its started name, priority, gain and layer count. No
/// symbol added by this slice is named here, so the test compiles against the
/// old rifle-only code and fails on the Sniper row instead of failing to build.
fn shot(who: Who) -> (bool, u8, f32, usize) {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(Event::Shot, who, 1.0, 0.5, 1.0, 0.0);
    let named = m.started_voices()[0].voice.is_some();
    let priority = m.live_priorities()[0];
    let gain = m.last_voice().map(|v| v.0).unwrap_or(0.0);
    (named, priority, gain, m.started_voices().len())
}

/// `c3:7454` names `shot-sniper` when `b === Sniper`, whose row is
/// `v(0.35, 1, 6, 0.05)` at `:7207`: priority 6, volume 0.35, one named window.
#[test]
fn sniper_shot_uses_the_bundles_own_row() {
    let (named, priority, gain, layers) = shot(Who::new(Brush::Sniper));
    assert!(named, "Sniper shot kept the unnamed rifle arm");
    assert_eq!(layers, 1, "Sniper shot changed its layer count");
    assert_eq!(priority, 6, "shot-sniper priority");
    assert!(
        (0.35 * 0.85..=0.35 * 1.15).contains(&gain),
        "shot-sniper gain {gain}"
    );
}

/// Every other brush, and a source with no brush, keeps `shot-rifle` at
/// `c3:7206`: `v(0.2645, 2, 4)`, priority 4 and the shared rifle window.
#[test]
fn other_shots_keep_the_rifle_arm() {
    for who in [
        Who::NONE,
        Who::new(Brush::Soldier),
        Who::new(Brush::Grenadier),
    ] {
        let (named, priority, gain, layers) = shot(who);
        assert!(!named, "{who:?} named a sniper voice");
        assert_eq!(layers, 1, "{who:?} changed its layer count");
        assert_eq!(priority, 4, "shot-rifle priority");
        assert!(
            (0.2645 * 0.85..=0.2645 * 1.15).contains(&gain),
            "shot-rifle gain {gain}"
        );
    }
}

/// Both arms still resolve to one Shot-preset layer at the arm's defaults; the
/// Sniper branch only changes the name, row and limiter key (`:7453-7454`).
#[test]
fn both_arms_keep_one_shot_preset_layer() {
    for who in [Who::new(Brush::Sniper), Who::NONE] {
        let route = Event::Shot.route(who, 1.0, 0.0, 0.0);
        assert!(route.audible);
        assert_eq!(route.voices().len(), 1);
        let layer = route.voices()[0];
        assert_eq!(layer.preset, Preset::Shot);
        assert_eq!(layer.gain, 1.0);
        assert_eq!(layer.rate, 1.0);
        assert_eq!(layer.delay, 0.0);
    }
}
