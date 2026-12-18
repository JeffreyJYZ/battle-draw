//! The `Throw` arm's named rows (`c3:7214`, `:7216`, `:7529-7533`), driven
//! through the real route and mixer. A Grenadier names `grenade-pin` then
//! `throw`; every other brush, including Giant and `Who::NONE`, names `throw`
//! alone (`c3:7532`). No new variant is named here: `Event::Throw`, `Who::new`,
//! `Voice::gate`, `GATES` and the mixer readers all exist at `5871aad`, so
//! restoring the old two-layer-for-every-brush arm compiles this module.

use super::Mixer;
use super::catalog::Event;
use super::names::{GATES, Key};
use super::presets::Preset;
use super::source::{Brush, Who};
use super::voice::Voice;

/// One arm layer reduced to fields a pre-slice test can name: voice, limiter
/// key, preset, gain, rate and delay in the bundle's order.
fn arms(event: Event, size: f32, who: Who) -> Vec<(Option<Voice>, Key, Preset, f32, f32, f32)> {
    event
        .route(who, size, 0.5, 1.0)
        .voices()
        .iter()
        .map(|l| (l.voice, l.key, l.preset, l.gain, l.rate, l.delay))
        .collect()
}

/// A named layer's row, read through the pre-slice gate table.
fn row(voice: Option<Voice>) -> (f32, u8, u8, f32) {
    let gate = voice
        .expect("an unnamed Throw layer")
        .gate()
        .expect("an ungated Throw layer");
    let r = GATES[gate as usize].row;
    (r.volume, r.priority, r.max_window, r.jitter)
}

/// Extracted `R(n)` (`c3:7416-7418`), recomputed so the test need not name the
/// port's helper.
fn rate(size: f32) -> f32 {
    (1.0 / size.max(0.2).sqrt()).clamp(0.6, 1.25)
}

/// `c3:7529-7533`: the Grenadier's arm names `grenade-pin` before `throw`,
/// both on the Arrow family with their own rows and a named limiter key.
#[test]
fn throw_names_two_gated_arrow_layers() {
    let who = Who::new(Brush::Grenadier);
    let a = arms(Event::Throw, 1.0, who);
    assert_eq!(a.len(), 2, "Grenadier Throw did not keep two layers");
    for (i, l) in a.iter().enumerate() {
        assert!(
            l.0.is_some() && matches!(l.1, Key::Voice(_)),
            "Grenadier Throw layer {i} lost its name or key"
        );
        assert_eq!(l.2, Preset::Arrow, "Grenadier Throw layer {i} family moved");
        assert!(l.5.abs() < 1e-6, "Grenadier Throw layer {i} delay moved");
    }
    assert_eq!(row(a[0].0), (0.2, 3, 1, 0.06), "grenade-pin row");
    assert_eq!(row(a[1].0), (0.22, 3, 1, 0.08), "throw row");
    assert!((a[0].3 - 1.0).abs() < 1e-6, "grenade-pin gain");
    assert!((a[1].3 - 1.0).abs() < 1e-6, "throw gain at size 1");
    assert!((a[0].4 - 1.0).abs() < 1e-6, "grenade-pin rate");
    assert!((a[1].4 - 1.0).abs() < 1e-6, "throw rate at size 1");
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(Event::Throw, who, 1.0, 0.5, 1.0, 0.5);
    assert_eq!(m.live_priorities(), vec![3, 3], "named row priorities");
    assert_eq!(m.started_voices().len(), 2, "both named rows must start");
    assert!(
        (row(a[0].0).0 * a[0].3 - 0.2).abs() < 1e-6,
        "grenade-pin level"
    );
    assert!(
        (row(a[1].0).0 * a[1].3 - 0.22).abs() < 1e-6,
        "throw level at size 1"
    );
}

/// `:7531` folds `min(1.4,n)` into the `throw` gain and `R(n)` into its rate;
/// both named rows keep their own volume below and above the gain clamp.
#[test]
fn throw_folds_size_gain_and_rate() {
    let who = Who::new(Brush::Grenadier);
    for size in [0.5_f32, 1.5] {
        let a = arms(Event::Throw, size, who);
        let fold = size.min(1.4);
        assert!((a[1].3 - fold).abs() < 1e-6, "throw gain n={size}");
        assert!((a[1].4 - rate(size)).abs() < 1e-6, "throw rate n={size}");
        let mut m = Mixer::new();
        m.set_state(0);
        m.set_recording(true);
        m.play_event_from(Event::Throw, who, size, 0.5, 1.0, 0.5);
        assert_eq!(m.started_voices().len(), 2, "Throw n={size} lost a layer");
        let level = row(a[1].0).0 * a[1].3;
        assert!(
            (level - 0.22 * fold).abs() < 1e-6,
            "throw n={size} level {level}"
        );
    }
}

/// `c3:7532`: the arm is chosen by the source brush. Only a Grenadier names
/// both rows; a Giant and a no-source caller take the single `throw` arm.
#[test]
fn throw_rows_follow_the_source_brush() {
    for (who, expected) in [
        (Who::new(Brush::Grenadier), 2),
        (Who::new(Brush::Giant), 1),
        (Who::NONE, 1),
    ] {
        let a = arms(Event::Throw, 1.0, who);
        assert_eq!(a.len(), expected, "Throw layer count moved for {who:?}");
        assert!(
            a.iter()
                .all(|l| l.0.is_some() && matches!(l.1, Key::Voice(_))),
            "Throw lost a name for {who:?}"
        );
        let first = if who.brush == Brush::Grenadier {
            (0.2, 3, 1, 0.06)
        } else {
            (0.22, 3, 1, 0.08)
        };
        assert_eq!(row(a[0].0), first, "Throw first row for {who:?}");
    }
    let giant = arms(Event::Throw, 2.0, Who::new(Brush::Giant));
    assert!((giant[0].3 - 1.4).abs() < 1e-6, "Giant throw gain clamp");
    assert!((giant[0].4 - rate(2.0)).abs() < 1e-6, "Giant throw rate");
}

/// The other single-layer arms stay exactly where the bundle puts them.
#[test]
fn bow_and_shot_arms_stay_put() {
    for event in [Event::Bow, Event::BowDraw] {
        let a = arms(event, 1.0, Who::NONE);
        assert_eq!(a.len(), 1, "{event:?} layer count moved");
        assert!(a[0].0.is_none(), "{event:?} gained a name");
        assert_eq!(a[0].2, Preset::Arrow, "{event:?} family moved");
    }
    let a = arms(Event::Shot, 1.0, Who::NONE);
    assert_eq!(a.len(), 1, "Shot layer count moved");
    assert!(a[0].0.is_none(), "Shot gained a name");
    assert_eq!(a[0].2, Preset::Shot, "Shot family moved");
}

/// The sim-emittable entry starts layers by brush through the public path, and
/// the no-source `play` entry keeps the bundle's single `[t]` arm (`c3:7532`).
#[test]
fn the_throw_sfx_starts_layers_by_brush() {
    for (who, size, expected) in [
        (Who::new(Brush::Grenadier), 1.0, 2),
        (Who::new(Brush::Giant), 2.0, 1),
    ] {
        let mut m = Mixer::new();
        m.set_state(0);
        m.set_recording(true);
        m.play_event_from(Event::Throw, who, size, 0.5, 1.0, 0.5);
        assert_eq!(
            m.started_voices().len(),
            expected,
            "Throw start count for {who:?}"
        );
    }
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play(super::Sfx::Throw);
    assert_eq!(
        m.started_voices().len(),
        1,
        "no-source Sfx::Throw did not keep one layer"
    );
}
