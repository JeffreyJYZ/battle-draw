//! `Ui`'s bundle rate jitter (`c3:8121-8136`): one draw folds into playback rate.

use super::catalog::Event;
use super::presets::Preset;
use super::source::Who;
use super::*;
use crate::audio::Events;

/// `ui()` plays `{ gain: 1, rate: 1 + 0.12 * (2 * Math.random() - 1), delay: 0 }`
/// (`c3:8129-8131`). The port folds that rate at construction from the event's
/// own draw (`:8160`), so the rate is reproducible under a fixed seed.
fn rate_at(random: f32) -> f32 {
    let route = Event::Ui.route(Who::NONE, 1.0, random, 0.0);
    assert!(route.audible, "Ui must stay audible");
    let voices = route.voices();
    assert_eq!(voices.len(), 1);
    assert_eq!(voices[0].preset, Preset::Ui);
    assert_eq!(voices[0].gain, 1.0);
    assert_eq!(voices[0].delay, 0.0);
    voices[0].rate
}

#[test]
fn ui_folds_the_bundle_rate_jitter() {
    for (random, want) in [
        (0.0, 0.88),
        (0.25, 0.94),
        (0.5, 1.0),
        (0.75, 1.06),
        (1.0, 1.12),
    ] {
        let rate = rate_at(random);
        assert!((rate - want).abs() < 1e-6, "random={random}: rate {rate}");
    }
}

#[test]
fn ui_rate_follows_a_fixed_seed() {
    let draw = |seed: u64| {
        let mut e = Events::seeded(seed);
        let seq = e.written();
        e.emit(Sfx::UiClick, 1.0);
        e.random(seq).expect("a stored draw")
    };
    let a = rate_at(draw(9));
    assert_eq!(a, rate_at(draw(9)), "one seed must reproduce its rate");
    assert_ne!(a, rate_at(draw(10)), "two seeds drew the same rate");
    for seed in 0..64 {
        let rate = rate_at(draw(seed));
        assert!((0.88..=1.12).contains(&rate), "seed {seed}: rate {rate}");
    }
}

#[test]
fn other_direct_arms_keep_their_fixed_rate() {
    for event in [
        Event::Win,
        Event::Place,
        Event::Slip,
        Event::Shot,
        Event::Bow,
    ] {
        let route = event.route(Who::NONE, 1.0, 0.37, 0.0);
        assert_eq!(route.voices()[0].rate, 1.0, "{event:?} rate moved");
    }
}
