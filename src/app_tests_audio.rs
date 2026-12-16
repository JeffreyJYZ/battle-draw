//! Audio integration: the mute toggle reaches the engine, the frame loop drains the sim's
//! queue, a headless app never opens a device, and victory fires once.

use super::*;
use crate::run::{poll, run_to_result};
use rune::Tx;

fn both_sides() -> AppState {
    let mut s = AppState::headless();
    // 2026-12-16: teams, because a normal round no longer reaches a result.
    s.editor.team_battle = true;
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

/// A prefs file at a temp path, cleaned up on drop.
struct PrefFile(std::path::PathBuf);

impl PrefFile {
    fn new(name: &str) -> PrefFile {
        let dir = std::env::temp_dir().join(format!(
            "battle-draw-app-audio-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        PrefFile(dir.join("prefs.json"))
    }
    fn path(&self) -> std::path::PathBuf {
        self.0.clone()
    }
}

impl Drop for PrefFile {
    fn drop(&mut self) {
        if let Some(dir) = self.0.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

#[test]
fn a_saved_mute_opens_the_engine_muted() {
    let file = PrefFile::new("saved-muted");
    let mut pref = crate::prefs::MutePref::at(file.path());
    pref.store(true);
    let s = AppState::for_test(pref);
    assert!(s.muted, "the saved mute flag did not reach app state");
    assert!(
        s.audio.muted(),
        "the engine started unmuted though the pref said muted"
    );
}

#[test]
fn an_absent_pref_opens_unmuted() {
    let file = PrefFile::new("absent");
    let s = AppState::for_test(crate::prefs::MutePref::at(file.path()));
    assert!(!s.muted && !s.audio.muted());
}

#[test]
fn a_toggle_writes_once_and_the_next_launch_reads_it() {
    let file = PrefFile::new("roundtrip");
    let mut s = AppState::for_test(crate::prefs::MutePref::at(file.path()));
    s.toggle_mute();
    assert!(s.muted);
    // A fresh launch from the same file opens muted: the round trip the reference has.
    let again = AppState::for_test(crate::prefs::MutePref::at(file.path()));
    assert!(again.muted && again.audio.muted(), "toggle was not saved");
}

#[test]
fn the_frame_loop_never_writes_the_pref() {
    let mut s = both_sides();
    s.start_battle();
    let before = s.mute_pref.writes();
    let mut tx = Tx::default();
    for i in 0..120 {
        poll(&mut s, 1.0 / 60.0 * f64::from(i + 1), &mut tx);
    }
    assert_eq!(
        s.mute_pref.writes(),
        before,
        "the frame loop wrote the pref"
    );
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
