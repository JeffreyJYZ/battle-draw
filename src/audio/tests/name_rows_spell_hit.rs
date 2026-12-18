//! Raise, Teleport and the non-prop body hit read their own bundle name rows.

use super::Mixer;
use super::catalog::Event;
use super::presets::Preset;
use super::source::Who;

/// Seed one event through the mixer and read its started name, priority,
/// gain and layer count. No symbol added by this slice is named here, so the
/// tests compile against the unnamed rows and fail on the values instead.
fn level(event: Event, size: f32) -> (bool, u8, f32, usize) {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(event, Who::NONE, size, 0.5, 1.0, 0.0);
    let named = m.started_voices()[0].voice.is_some();
    let priority = m.live_priorities()[0];
    let gain = m.last_voice().map(|v| v.0).unwrap_or(0.0);
    (named, priority, gain, m.started_voices().len())
}

/// The mixer's jitter spans 0.85..1.15 around `row.volume * layer.gain`.
fn in_band(volume: f32, fold: f32, gain: f32) -> bool {
    (volume * fold * 0.85..=volume * fold * 1.15).contains(&gain)
}

/// `c3:7217` gives `raise` `v(0.25, 1, 7, 0.04)`; `:7557` names its own arm.
#[test]
fn raise_uses_the_bundles_own_name_row() {
    let (named, priority, gain, layers) = level(Event::Raise, 1.0);
    assert!(named, "Raise kept the unnamed Spell arm");
    assert_eq!(layers, 1, "Raise changed its layer count");
    assert_eq!(priority, 7, "raise priority");
    assert!(in_band(0.25, 1.0, gain), "raise gain {gain}");
}

/// `c3:7218` gives `teleport` `v(0.3, 2, 6, 0.08)`; `:7559` names its own arm.
#[test]
fn teleport_uses_the_bundles_own_name_row() {
    let (named, priority, gain, layers) = level(Event::Teleport, 1.0);
    assert!(named, "Teleport kept the unnamed Spell arm");
    assert_eq!(layers, 1, "Teleport changed its layer count");
    assert_eq!(priority, 6, "teleport priority");
    assert!(in_band(0.3, 1.0, gain), "teleport gain {gain}");
}

/// `c3:7208` gives `bullet-hit` `v(0.3, 2, 4)` with `v()`'s default jitter
/// (`:7198-7200`); `:7458` names the non-prop body. The size fold stays.
#[test]
fn bullet_hit_uses_the_bundles_own_name_row() {
    for size in [0.5_f32, 2.0] {
        let fold = (0.6 + 0.4 * size).min(1.3);
        let (named, priority, gain, layers) = level(Event::BulletHit, size);
        assert!(named, "body hit kept the unnamed Hit arm");
        assert_eq!(layers, 1, "body hit changed its layer count");
        assert_eq!(priority, 4, "bullet-hit priority");
        assert!(in_band(0.3, fold, gain), "bullet-hit gain {gain} at {size}");
    }
}

/// Controls: preset grouping, the Ricochet arm and the Spell fold stay put.
#[test]
fn spell_and_hit_controls_keep_their_presets_and_folds() {
    for (event, preset) in [
        (Event::Spell, Preset::Spell),
        (Event::Raise, Preset::Spell),
        (Event::Teleport, Preset::Spell),
        (Event::BulletHit, Preset::Hit),
        (Event::Ricochet, Preset::Hit),
    ] {
        let route = event.route(Who::NONE, 0.5, 0.0, 0.0);
        assert_eq!(route.voices().len(), 1, "{event:?} layer count moved");
        assert_eq!(route.voices()[0].preset, preset, "{event:?} changed preset");
    }
    // `c3:7461`: the only reachable hit-solid arm is the `e < 0` Ricochet;
    // `T(e)` is false for every live `Who::NONE` emitter.
    let ric = Event::Ricochet.route(Who::NONE, 0.5, 0.0, 0.0).voices()[0];
    assert!(ric.voice.is_some(), "Ricochet kept the unnamed Hit arm");
    assert_eq!(ric.preset, Preset::Hit, "hit-solid changed family");
    assert!((ric.gain - 0.7).abs() < 1e-6, "Ricochet gain moved");
    let spell = Event::Spell.route(Who::NONE, 1.0, 0.0, 0.0).voices()[0];
    assert!((spell.gain - 1.0).abs() < 1e-6, "Spell gain moved");
}
