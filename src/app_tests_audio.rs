//! Audio integration: the mute toggle reaches the engine, the frame loop drains the sim's
//! queue, a headless app never opens a device, and victory fires once.

use super::*;
use crate::run::{poll, run_to_result};
use rune::Tx;

fn both_sides() -> AppState {
    let mut s = AppState::headless();
    s.editor
        .drawing
        .strokes
        .push(stroke(0, 200.0, 420.0, 320.0));
    s.editor
        .drawing
        .strokes
        .push(stroke(0, 860.0, 1080.0, 320.0));
    s
}

#[test]
fn headless_app_has_no_output_device() {
    let s = AppState::headless();
    assert!(!s.audio.output(), "a headless app opened an output device");
    assert!(!s.audio.enabled());
}

#[test]
fn the_mute_key_reaches_the_engine() {
    let mut s = both_sides();
    s.start_battle();
    assert!(!s.audio.muted());
    s.toggle_mute();
    assert!(
        s.muted && s.audio.muted(),
        "mute flag did not reach the mixer"
    );
    s.toggle_mute();
    assert!(!s.muted);
    assert!(!s.audio.muted(), "unmute flag did not reach the mixer");
}

#[test]
fn a_frame_drains_the_sims_queue_into_the_mixer() {
    let mut s = both_sides();
    s.start_battle();
    // A guaranteed hit: two enemy units in melee range, applied directly.
    if let Some(b) = s.battle.as_mut() {
        let n = b.world.units.len();
        assert!(n >= 2, "not enough units to hit");
        b.world.sounds.emit(crate::audio::Sfx::MeleeHit, 1.0);
        b.world.sounds.emit(crate::audio::Sfx::MeleeHit, 1.0);
    }
    let mut tx = Tx::default();
    poll(&mut s, 1.0 / 60.0, &mut tx);
    assert!(
        s.audio.played() >= 1,
        "no voice started from the drained queue"
    );
    if let Some(b) = s.battle.as_ref() {
        assert_eq!(b.world.sounds.pending(), 0, "queue not drained");
    }
}

#[test]
fn victim_sound_is_emitted_on_a_lethal_hit_only_once() {
    let mut s = both_sides();
    s.start_battle();
    let b = s.battle.as_mut().unwrap();
    assert!(b.world.units.len() >= 2);
    b.world.units[1].hp = 0.5;
    crate::sim::damage::apply(&mut b.world, 1, 100.0, 0);
    assert!(!b.world.units[1].alive, "target survived a lethal hit");
    assert_eq!(
        b.world.sounds.pending(),
        1,
        "expected exactly one Death event"
    );
}

#[test]
fn victory_fires_exactly_once_when_the_outcome_is_first_set() {
    let mut s = both_sides();
    s.start_battle();
    assert!(
        run_to_result(&mut s, 60 * 60 * 5, true),
        "battle never finished"
    );
    let first = s.audio.played();
    // Re-entering the result path must not replay victory: finish_if_done returns early.
    s.finish_if_done();
    assert_eq!(s.audio.played(), first, "victory fired a second time");
    assert!(s.audio.played() >= 1, "no sound started at all");
}
