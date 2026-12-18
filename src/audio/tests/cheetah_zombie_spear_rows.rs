//! Named gate rows for `cheetah-hit`, `zombie-bite` and `spear` (`c3:7231`, `:7249`,
//! `:7248`). Nothing added by this slice is named, so the module compiles against
//! the pre-slice source and fails on the old representative rows.

use super::Mixer;
use super::catalog::Event;
use super::presets::Preset;
use super::source::{Brush, Who};
use super::voice::Voice;

/// Seed one event and read the first started voice's name, priority, gain and
/// layer count, the same read the neighbouring name-row tests use.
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

/// `c3:7231` gives `cheetah-hit` `v(0.2, 2, 3, 0.08)`, no budget. Hurt's
/// Cheetah arm (`c3:7510`) now reads it instead of Roar's `0.5/10/1/0.05`,
/// keeping the `min(1.2, 0.7 + 2n)` fold, the preset and one layer.
#[test]
fn cheetah_hurt_uses_its_own_name_row() {
    let who = Who::new(Brush::Cheetah);
    let route = Event::Hurt.route(who, 1.0, 0.5, 1.0);
    assert_eq!(
        route.voices()[0].preset,
        Preset::Roar,
        "cheetah-hit family moved"
    );
    let (named, priority, gain, layers) = level(Event::Hurt, who, 1.0, 0.5);
    assert_eq!(
        named,
        Some(Voice::CheetahHit),
        "Hurt lost the cheetah-hit name"
    );
    assert_eq!(layers, 1, "Hurt changed its layer count");
    assert_eq!(priority, 3, "cheetah-hit priority");
    assert!(in_band(0.2, 1.2, gain), "cheetah-hit hurt gain {gain}");
}

/// `c3:7249` gives `zombie-bite` `v(0.17, 2, 3, 0.08)`, no budget. An undead
/// Zombie's Strike (`c3:7563-7564`) reads it instead of Bite's `0.3/6/2/0.08`;
/// the optional `zombie` call stays gated by the event draw.
#[test]
fn zombie_strike_uses_its_own_name_row() {
    let who = Who::new(Brush::Zombie);
    let route = Event::Strike.route(who, 1.0, 0.9, 0.0);
    assert_eq!(route.voices().len(), 1, "the optional zombie call fired");
    assert_eq!(route.voices()[0].voice, Some(Voice::ZombieBite));
    assert_eq!(
        route.voices()[0].preset,
        Preset::Bite,
        "zombie-bite family moved"
    );
    let (named, priority, gain, layers) = level(Event::Strike, who, 1.0, 0.9);
    assert_eq!(
        named,
        Some(Voice::ZombieBite),
        "Strike lost the zombie-bite name"
    );
    assert_eq!(layers, 1, "Strike changed its layer count");
    assert_eq!(priority, 3, "zombie-bite priority");
    assert!(in_band(0.17, 1.0, gain), "zombie-bite gain {gain}");
    let extra = Event::Strike.route(who, 1.0, 0.0, 0.0);
    assert_eq!(extra.voices().len(), 2, "the Zombie call gate moved");
}

/// `c3:7248` gives `spear` `v(0.187, 2, 3, 0.08)`, no budget. Roman, Cavalry
/// and Ninja strikes (`c3:7566-7572`) read it instead of Hit's `0.25/3/2/0.1`;
/// the Ninja 0.9 gain and 1.1 rate fold stays on its arm.
#[test]
fn spear_strike_uses_its_own_name_row() {
    for state in 0..5_u32 {
        let mut m = Mixer::new();
        m.set_state(state);
        m.set_recording(true);
        m.play_event_from(Event::Strike, Who::new(Brush::Roman), 1.0, 0.5, 1.0, 0.9);
        let gain = m.last_voice().map(|v| v.0).unwrap_or(0.0);
        assert!(
            in_band(0.187, 1.0, gain),
            "spear gain {gain} at state {state}"
        );
    }
    let route = Event::Strike.route(Who::new(Brush::Ninja), 1.0, 0.9, 0.0);
    assert_eq!(route.voices()[0].voice, Some(Voice::Spear));
    assert_eq!(route.voices()[0].preset, Preset::Hit, "spear family moved");
    assert!(
        (route.voices()[0].rate - 1.1).abs() < 1e-6,
        "Ninja rate moved"
    );
    assert!(
        (route.voices()[0].gain - 0.9).abs() < 1e-6,
        "Ninja gain moved"
    );
    let (named, priority, gain, _) = level(Event::Strike, Who::new(Brush::Ninja), 1.0, 0.9);
    assert_eq!(named, Some(Voice::Spear));
    assert_eq!(priority, 3, "spear priority");
    assert!(in_band(0.187, 0.9, gain), "Ninja spear gain {gain}");
}

/// Controls: the other Hurt and Strike rows, the `size < 0.4` drop gate and
/// the Ninja arm fold keep their pre-slice values.
#[test]
fn neighbouring_rows_and_folds_stay_put() {
    let (named, priority, gain, _) = level(Event::Hurt, Who::new(Brush::Boar), 1.0, 0.5);
    assert_eq!(named, Some(Voice::BoarHit));
    assert_eq!(priority, 3, "boar-hit priority");
    assert!(in_band(0.2, 1.2, gain), "boar-hit gain {gain}");

    let (named, priority, gain, _) = level(Event::Hurt, Who::new(Brush::Giant), 1.0, 0.5);
    assert_eq!(named, Some(Voice::GiantHit));
    assert_eq!(priority, 5, "giant-hit priority");
    assert!(in_band(0.25, 1.2, gain), "giant-hit gain {gain}");

    let (named, priority, gain, _) = level(Event::Hurt, Who::new(Brush::Soldier), 1.0, 0.5);
    assert_eq!(named, Some(Voice::Grunt));
    assert_eq!(priority, 3, "grunt priority");
    assert!(in_band(0.055, 1.2, gain), "grunt gain {gain}");

    assert!(
        Event::Hurt
            .route(Who::new(Brush::Cheetah), 0.3, 1.0, 0.0)
            .voices()
            .is_empty(),
        "the size < 0.4 Hurt drop gate moved"
    );

    let (named, priority, gain, _) = level(Event::Strike, Who::new(Brush::Alligator), 1.0, 0.9);
    assert_eq!(named, Some(Voice::GatorBite));
    assert_eq!(priority, 6, "gator-bite priority");
    assert!(in_band(0.3, 1.0, gain), "gator-bite gain {gain}");

    let (named, priority, gain, _) = level(Event::Strike, Who::new(Brush::Rat), 1.0, 0.9);
    assert_eq!(named, Some(Voice::RatBite));
    assert_eq!(priority, 2, "rat-bite priority");
    assert!(in_band(0.14, 1.0, gain), "rat-bite gain {gain}");
}
