//! The eleven remaining reachable own-name rows (`c3:7274-7276`, `:7266`,
//! `:7268`, `:7285-7287`, `:7289-7290`, `:7293`). No symbol added by this slice
//! is named: `Voice::gate` and `GATES` exist at `5a02ff8`, so restoring only
//! `names.rs` compiles this module and fails the row and level assertions.

use super::Mixer;
use super::catalog::Event;
use super::names::GATES;
use super::presets::Preset;
use super::source::{Brush, Who};
use super::voice::Voice;

/// One name's row through symbols that predate the slice. An ungated voice has
/// no row, so this is the fail-on-old signal for every added name.
fn row(voice: Voice) -> (f32, u8, u8, f32) {
    let gate = voice
        .gate()
        .unwrap_or_else(|| panic!("{voice:?} is not gated"));
    let r = GATES[gate as usize].row;
    (r.volume, r.priority, r.max_window, r.jitter)
}

/// The mixer's jitter spans 0.85..1.15 around `row.volume * layer.gain`.
fn in_band(volume: f32, fold: f32, gain: f32) -> bool {
    (volume * fold * 0.85..=volume * fold * 1.15).contains(&gain)
}

/// Seed one event and read started names, live priorities and the most recently
/// started gain, in the frame's rank order.
fn level(event: Event, who: Who, size: f32, random: f32) -> (Vec<Option<Voice>>, Vec<u8>, f32) {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(event, who, size, 0.5, 1.0, random);
    let names = m.started_voices().iter().map(|v| v.voice).collect();
    (
        names,
        m.live_priorities(),
        m.last_voice().map(|v| v.0).unwrap_or(0.0),
    )
}

/// Each added name reads its exact `v(volume, max, priority, jitter)` row with
/// no budget or exemption, so a preset representative cannot stand in for it.
#[test]
fn every_added_row_reads_its_bundle_values() {
    let cases = [
        (Voice::CheetahBite, 0.25, 5, 2, 0.08), // c3:7274
        (Voice::SnakeBite, 0.154, 4, 2, 0.1),   // :7275
        (Voice::SnakeSnap, 0.27, 4, 2, 0.12),   // :7276
        (Voice::Club, 0.3, 4, 1, 0.08),         // :7266, jitter by default
        (Voice::ApeSmash, 0.35, 6, 1, 0.08),    // :7268
        (Voice::Gorilla, 0.35, 5, 1, 0.06),     // :7285
        (Voice::Gator, 0.3, 4, 1, 0.05),        // :7286
        (Voice::Boar, 0.28, 4, 1, 0.1),         // :7287
        (Voice::Horse, 0.25, 3, 1, 0.06),       // :7289
        (Voice::Zombie, 0.2, 2, 1, 0.1),        // :7290
        (Voice::Rat, 0.15, 1, 1, 0.12),         // :7293
    ];
    for (voice, volume, priority, max_window, jitter) in cases {
        assert_eq!(
            row(voice),
            (volume, priority, max_window, jitter),
            "{voice:?} row"
        );
        let gate = voice.gate().expect("a gate row");
        assert_eq!(GATES[gate as usize].per_second, None, "{voice:?} budget");
        assert!(!GATES[gate as usize].burst, "{voice:?} burst");
        assert!(!GATES[gate as usize].always, "{voice:?} always");
    }
}

/// Cheetah and Snake strikes and the Giant's two strike layers use their own
/// rows; the bundle's size fold, rate, delay and layer count stay on the arms.
#[test]
fn bite_hit_and_snake_rows_fire_from_their_strike_arms() {
    let (names, priorities, gain) = level(Event::Strike, Who::new(Brush::Cheetah), 1.0, 0.5);
    assert_eq!(names, vec![Some(Voice::CheetahBite)]);
    assert_eq!(priorities, vec![5]);
    assert!(in_band(0.25, 1.0, gain), "cheetah-bite gain {gain}");

    let route = Event::Strike.route(Who::new(Brush::Snake), 1.0, 0.5, 0.0);
    let layers = route.voices();
    assert_eq!(layers.len(), 2, "Snake's two-layer arm moved");
    assert_eq!(layers[0].voice, Some(Voice::SnakeBite));
    assert_eq!(layers[1].voice, Some(Voice::SnakeSnap));
    assert_eq!(layers[0].preset, Preset::Bite);
    assert!((layers[0].gain - 1.0).abs() < 1e-6, "Snake size gain");
    assert!((layers[0].rate - 1.0).abs() < 1e-6, "Snake R(e) rate");
    assert!((layers[1].delay - 0.09).abs() < 1e-6, "snap delay");
    let (_, priorities, gain) = level(Event::Strike, Who::new(Brush::Snake), 1.0, 0.5);
    assert_eq!(priorities, vec![4, 4]);
    assert!(in_band(0.27, 1.0, gain), "snake-snap gain {gain}");

    let route = Event::Strike.route(Who::new(Brush::Giant), 1.0, 0.5, 0.0);
    let layers = route.voices();
    assert_eq!(layers.len(), 2, "the empty Giant call stayed out");
    assert!((layers[0].gain - 1.2).abs() < 1e-6, "ape-smash gain fold");
    assert!((layers[0].rate - 0.75).abs() < 1e-6, "ape-smash rate fold");
    assert_eq!(layers[0].preset, Preset::Heavy);
    assert_eq!(layers[1].preset, Preset::Hit, "club family moved");
    let (names, priorities, gain) = level(Event::Strike, Who::new(Brush::Giant), 1.0, 0.5);
    assert_eq!(names, vec![Some(Voice::ApeSmash), Some(Voice::Club)]);
    assert_eq!(priorities, vec![6, 4]);
    assert!(in_band(0.3, 1.0, gain), "club gain {gain}");
}

/// Gorilla, Gator, Boar, Horse, Zombie and Rat now read their own Roar-family
/// rows on the arms the bundle names, keeping each arm's gain, rate and delay.
#[test]
fn roar_rows_fire_from_their_named_arms() {
    let route = Event::Strike.route(Who::new(Brush::Ape), 1.0, 0.0, 0.0);
    assert_eq!(route.voices()[1].voice, Some(Voice::Gorilla));
    assert!((route.voices()[1].gain - 0.8).abs() < 1e-6);
    assert!((route.voices()[1].delay - 0.05).abs() < 1e-6);
    let (_, priorities, gain) = level(Event::Strike, Who::new(Brush::Ape), 1.0, 0.0);
    assert_eq!(priorities, vec![6, 5]);
    assert!(in_band(0.35, 0.8, gain), "gorilla gain {gain}");

    let route = Event::Strike.route(Who::new(Brush::Alligator), 1.0, 0.0, 0.0);
    assert_eq!(route.voices()[1].voice, Some(Voice::Gator));
    let (_, priorities, gain) = level(Event::Strike, Who::new(Brush::Alligator), 1.0, 0.0);
    assert_eq!(priorities, vec![6, 4]);
    assert!(in_band(0.3, 0.7, gain), "gator gain {gain}");

    let route = Event::Strike.route(Who::new(Brush::Boar), 1.0, 0.0, 0.0);
    assert_eq!(route.voices().len(), 1, "the empty Punch layer stayed out");
    assert_eq!(route.voices()[0].voice, Some(Voice::Boar));
    let (_, priorities, gain) = level(Event::Strike, Who::new(Brush::Boar), 1.0, 0.0);
    assert_eq!(priorities, vec![4]);
    assert!(in_band(0.28, 1.0, gain), "boar gain {gain}");
    let (_, priorities, gain) = level(Event::Trample, Who::new(Brush::Boar), 1.0, 0.0);
    assert_eq!(priorities, vec![4, 4]);
    assert!(in_band(0.28, 0.9, gain), "trample boar gain {gain}");

    let (names, priorities, gain) = level(Event::Trample, Who::new(Brush::Cavalry), 1.0, 0.0);
    assert_eq!(names, vec![Some(Voice::Trample), Some(Voice::Horse)]);
    assert_eq!(priorities, vec![4, 3]);
    assert!(in_band(0.25, 0.8, gain), "horse gain {gain}");

    let (names, priorities, gain) = level(Event::Strike, Who::new(Brush::Zombie), 1.0, 0.0);
    assert_eq!(names, vec![Some(Voice::ZombieBite), Some(Voice::Zombie)]);
    assert_eq!(priorities, vec![3, 2]);
    assert!(in_band(0.2, 0.8, gain), "zombie gain {gain}");

    let (names, priorities, gain) = level(Event::Strike, Who::new(Brush::Rat), 1.0, 0.0);
    assert_eq!(names, vec![Some(Voice::RatBite), Some(Voice::Rat)]);
    assert_eq!(priorities, vec![2, 1]);
    assert!(in_band(0.15, 1.0, gain), "rat gain {gain}");
}

/// Neighbouring named rows, the Rat call gate and the already-landed folds stay
/// byte-identical: only the eleven new rows change what a voice starts at.
#[test]
fn neighbouring_rows_and_arm_gates_stay_put() {
    let (names, priorities, gain) = level(Event::Strike, Who::new(Brush::Alligator), 1.0, 0.9);
    assert_eq!(names, vec![Some(Voice::GatorBite)]);
    assert_eq!(priorities, vec![6]);
    assert!(in_band(0.3, 1.0, gain), "gator-bite gain {gain}");

    let (_, priorities, gain) = level(Event::Strike, Who::new(Brush::Rat), 1.0, 0.9);
    assert_eq!(priorities, vec![2]);
    assert!(in_band(0.14, 1.0, gain), "rat-bite gain {gain}");
    assert_eq!(
        Event::Strike
            .route(Who::new(Brush::Rat), 1.0, 0.9, 0.0)
            .voices()
            .len(),
        1,
        "the Rat call gate moved"
    );

    let (_, priorities, gain) = level(Event::Hurt, Who::new(Brush::Cheetah), 1.0, 0.5);
    assert_eq!(priorities, vec![3]);
    assert!(in_band(0.2, 1.2, gain), "cheetah-hit gain {gain}");
}
