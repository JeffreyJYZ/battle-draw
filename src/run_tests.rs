//! The hold and its triggers, and which mode is held at all: only team mode.

use super::*;
use crate::app::{AppState, stroke};
use crate::ui::dump::{dump, row_with_key};
use crate::ui::theme as t;
use rune::{Key, KeyEvent};

const SIZE: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

/// Two squads facing each other across the midline, built held. Only a team round is
/// held (`setTeams` → `setHolding(true)`, `c3e6031.pretty.js:10414`), so this is one.
fn held() -> AppState {
    // 2026-12-23: the brush is a wander caller (Dragon): a targetless Soldier now
    // follows the bundle's Idle+reload false branch and stays put for these frames.
    let dragon = crate::sim::defs::index_of("Dragon") as u32;
    let mut s = AppState::headless();
    s.editor.team_battle = true;
    s.editor
        .drawing
        .strokes
        .push(stroke(dragon, 200.0, 420.0, 320.0));
    s.editor
        .drawing
        .strokes
        .push(stroke(dragon, 860.0, 1080.0, 320.0));
    s.start_battle();
    s
}

/// The same two squads in normal mode, which is never held.
fn unheld() -> AppState {
    let dragon = crate::sim::defs::index_of("Dragon") as u32;
    let mut s = AppState::headless();
    s.editor
        .drawing
        .strokes
        .push(stroke(dragon, 200.0, 420.0, 320.0));
    s.editor
        .drawing
        .strokes
        .push(stroke(dragon, 860.0, 1080.0, 320.0));
    s.start_battle();
    s
}

fn enter() -> KeyEvent {
    KeyEvent {
        key: Key::Enter,
        mods: rune::Mods::default(),
    }
}

fn positions(s: &AppState) -> Vec<(f32, f32)> {
    s.battle
        .as_ref()
        .unwrap()
        .world
        .units
        .iter()
        .map(|u| (u.pos.x, u.pos.y))
        .collect()
}

/// The freeze the reference calls `holding`, and it is team mode's alone: nothing moves,
/// the clock stays at zero, and only Start releases it (`c3e6031.pretty.js:6169`, `6690`,
/// `10414`).
#[test]
fn units_stay_frozen_until_start_then_move() {
    let mut s = held();
    let mut tx = Tx::default();
    for i in 0..120 {
        poll(&mut s, 1.0 / 60.0 * f64::from(i), &mut tx);
    }
    let battle = s.battle.as_ref().unwrap();
    assert!(!battle.started);
    assert_eq!(battle.world.time, 0.0, "a held round has no time");
    let before = positions(&s);

    s.start_round();
    for i in 120..360 {
        poll(&mut s, 1.0 / 60.0 * f64::from(i), &mut tx);
    }
    assert!(
        s.battle.as_ref().unwrap().world.time > 0.0,
        "no time passed"
    );
    assert_ne!(before, positions(&s), "the units never moved after Start");
}

/// Normal mode has no holding phase: `sim.holding` starts `false` (`:6803`) and only
/// `setTeams` and `clear` ever set it (`:10414`, `:10435`), so the round fights from its
/// first frame with a delta and no Start pill is drawn.
#[test]
fn a_normal_battle_ticks_on_the_first_frame_with_no_pill() {
    let mut s = unheld();
    assert!(
        s.battle.as_ref().unwrap().started,
        "a normal battle must not be held"
    );
    let before = positions(&s);
    let mut tx = Tx::default();
    // Frame 0 only establishes `last_time` and carries no delta, so the first frame that
    // has one is the next.
    poll(&mut s, 0.0, &mut tx);
    poll(&mut s, 1.0 / 60.0, &mut tx);
    assert!(
        s.battle.as_ref().unwrap().world.time > 0.0,
        "the first frame with a delta banked no time"
    );
    assert_ne!(before, positions(&s), "the units never moved");
    assert!(
        row_with_key(&dump(s, SIZE), "start").is_none(),
        "normal mode drew a Start pill"
    );
}

/// `Enter` on the editor builds the battle the toggle selects: a team round comes up
/// **held** and `Enter` again releases it (`onKey`: `Enter` while `holding` calls
/// `startRound()`, `1ba73cf.js`), while a normal round is already running.
#[test]
fn enter_builds_held_in_team_mode_and_running_in_normal_mode() {
    let mut tx = Tx::default();

    let mut s = AppState::headless();
    s.editor.team_battle = true;
    s.editor
        .drawing
        .strokes
        .push(stroke(0, 200.0, 420.0, 320.0));
    s.editor
        .drawing
        .strokes
        .push(stroke(0, 860.0, 1080.0, 320.0));
    assert!(on_key(&mut s, &enter(), &mut tx));
    assert_eq!(s.screen, Screen::Battle);
    assert!(
        !s.battle.as_ref().unwrap().started,
        "a team battle must come up held"
    );
    assert!(on_key(&mut s, &enter(), &mut tx));
    assert!(
        s.battle.as_ref().unwrap().started,
        "Enter did not release the hold"
    );

    let mut n = AppState::headless();
    n.editor
        .drawing
        .strokes
        .push(stroke(0, 200.0, 420.0, 320.0));
    n.editor
        .drawing
        .strokes
        .push(stroke(0, 860.0, 1080.0, 320.0));
    assert!(on_key(&mut n, &enter(), &mut tx));
    assert!(
        n.battle.as_ref().unwrap().started,
        "a normal battle must start on the drawing, not on a second Enter"
    );
}

/// Team mode changes the next round's mode and keeps the drawing: the reference clears its
/// **sim** (`t && this.sim.clear()`, `c3e6031.pretty.js:10410-10414`), emptying spawned units,
/// not the player's strokes, and the team round is still held until Start.
#[test]
fn entering_team_mode_keeps_the_drawing_and_reholds() {
    let mut s = AppState::headless();
    let first = stroke(0, 200.0, 420.0, 320.0);
    s.editor.drawing.strokes.push(first.clone());
    let mut tx = Tx::default();

    s.editor.team_battle = true;
    poll(&mut s, 1.0 / 60.0, &mut tx);
    assert!(s.team_applied, "the team toggle was never applied");
    assert_eq!(
        s.editor.drawing.strokes.len(),
        1,
        "entering team mode wiped the player's drawing"
    );
    assert_eq!(
        s.editor.drawing.strokes[0].points, first.points,
        "team mode altered the stroke it kept"
    );

    s.editor
        .drawing
        .strokes
        .push(stroke(0, 860.0, 1080.0, 320.0));
    s.start_battle();
    assert!(
        !s.battle.as_ref().unwrap().started,
        "a team battle must be held until Start"
    );
}

#[path = "run_tests_start.rs"]
mod start;
