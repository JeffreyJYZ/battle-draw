//! `Strike`'s animal calls gate on the event draw `n`, not the event size `e`
//! (`c3e6031.pretty.js:7560-7619`, `:8159-8160`). Snake gains still read size
//! (`:7607`); the Giant call and the Slime voice are empty bank names and are
//! dropped from `Route::voices()` for every known brush (`voice.rs:97-111`).

use super::catalog::Event;
use super::source::{Brush, Who};
use super::voice::Voice;

fn named(brush: Brush, size: f32, random: f32) -> Vec<Voice> {
    Event::Strike
        .route(Who::new(brush), size, random, 0.0)
        .voices()
        .iter()
        .filter_map(|l| l.voice)
        .collect()
}

/// Five audible calls switch at the bundle's draw thresholds; size 1.0 and 2.0
/// are both above every threshold, so a magnitude gate would add no call.
#[test]
fn animal_calls_switch_on_the_draw_at_both_sizes() {
    for (brush, call, gate) in [
        (Brush::Zombie, Voice::Zombie, 0.2),
        (Brush::Ape, Voice::Gorilla, 0.3),
        (Brush::Boar, Voice::Boar, 0.45),
        (Brush::Rat, Voice::Rat, 0.5),
        (Brush::Alligator, Voice::Gator, 0.25),
    ] {
        for size in [1.0, 2.0] {
            let low = named(brush, size, gate - 0.01);
            let high = named(brush, size, gate + 0.01);
            assert!(
                low.contains(&call),
                "{brush:?} low draw, size {size}: {low:?}"
            );
            assert!(
                !high.contains(&call),
                "{brush:?} high draw, size {size}: {high:?}"
            );
        }
    }
}

/// The Giant call is an empty bank voice, so `layered` (`route.rs:120-137`)
/// drops it for every known brush; its branch is fixed in production but cannot
/// be observed through `Route::voices()`. Its audible layers stay draw-invariant.
#[test]
fn the_empty_giant_call_leaves_its_audible_layers_unchanged() {
    for size in [1.0, 2.0] {
        let low = Event::Strike.route(Who::new(Brush::Giant), size, 0.0, 0.0);
        let high = Event::Strike.route(Who::new(Brush::Giant), size, 0.9, 0.0);
        assert_eq!(
            low.voices(),
            high.voices(),
            "Giant layers changed with the draw"
        );
        assert_eq!(low.preset(), high.preset(), "Giant branch changed");
    }
}

/// Snake still folds size into gain and rate, and both its layers and the draw
/// are independent. Slime's bank is empty, so it has no observable layer here.
#[test]
fn snake_gain_and_rate_still_read_size() {
    let layer = |size: f32, random: f32| {
        Event::Strike
            .route(Who::new(Brush::Snake), size, random, 0.0)
            .voices()[0]
    };
    let small = layer(1.0, 0.9);
    let big = layer(2.0, 0.9);
    assert!(
        (small.gain - 1.0).abs() < 1e-6,
        "Snake gain: {}",
        small.gain
    );
    assert!(
        (big.gain - 1.2).abs() < 1e-6,
        "Snake big gain: {}",
        big.gain
    );
    assert_eq!(small.gain, layer(1.0, 0.0).gain, "draw moved Snake gain");
    assert_eq!(small.rate, layer(1.0, 0.0).rate, "draw moved Snake rate");
    assert_eq!(small.preset, big.preset, "Snake branch changed");
    let route = Event::Strike.route(Who::new(Brush::Snake), 1.0, 0.9, 0.0);
    assert_eq!(route.voices().len(), 2, "Snake lost its second layer");
    assert_eq!(route.voices()[1].gain, small.gain, "SnakeSnap gain drifted");
    assert_eq!(route.voices()[1].rate, small.rate, "SnakeSnap rate drifted");
}

/// Arms without a call gate keep their layers, preset and audibility across draws.
#[test]
fn non_gated_arms_ignore_the_draw() {
    for brush in [
        Brush::Roman,
        Brush::Knight,
        Brush::Ninja,
        Brush::Cheetah,
        Brush::Piranha,
    ] {
        let low = Event::Strike.route(Who::new(brush), 1.0, 0.0, 0.0);
        let high = Event::Strike.route(Who::new(brush), 1.0, 0.9, 0.0);
        assert_eq!(low.voices(), high.voices(), "{brush:?} layers changed");
        assert_eq!(low.preset(), high.preset(), "{brush:?} branch changed");
        assert_eq!(low.audible, high.audible, "{brush:?} audibility changed");
    }
}
