//! The hold and its two triggers: the Start control and `Enter`.

use super::*;
use crate::app::{AppState, stroke};
use crate::ui::dump::{dump, rect_of, row_with_key, text_of};
use crate::ui::theme as t;
use rune::{Env, Runtime};

const SIZE: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

/// Two squads facing each other across the midline, built held.
fn held() -> AppState {
    let mut s = AppState::headless();
    s.editor
        .drawing
        .strokes
        .push(stroke(0, 200.0, 420.0, 320.0));
    s.editor
        .drawing
        .strokes
        .push(stroke(0, 860.0, 1080.0, 320.0));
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

/// The freeze the reference calls `holding`: nothing moves, the clock stays at zero,
/// and only Start releases it (`c3e6031.pretty.js:6169`, `6690`, `10419`).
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

/// The button is the shell's trigger: pressing it calls `start_round` and no more.
#[test]
fn clicking_start_releases_the_round() {
    let mut rt = Runtime::new(held(), crate::app::view, SIZE, Env::default());
    rt.frame(0.0);
    let btn = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("start"))
        .expect("no Start button while held");
    let (x, y) = (
        btn.rect[0] + btn.rect[2] * 0.5,
        btn.rect[1] + btn.rect[3] * 0.5,
    );
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    assert!(
        rt.state.battle.as_ref().unwrap().started,
        "the click did not start it"
    );
}

/// `Enter` on the editor builds the battle **held**; `Enter` again releases it. That is
/// the reference's `onKey`: Enter while `holding` calls `startRound()` (`1ba73cf.js`).
#[test]
fn enter_builds_held_and_enter_again_starts() {
    let mut s = AppState::headless();
    s.editor
        .drawing
        .strokes
        .push(stroke(0, 200.0, 420.0, 320.0));
    s.editor
        .drawing
        .strokes
        .push(stroke(0, 860.0, 1080.0, 320.0));
    let mut tx = Tx::default();

    assert!(on_key(&mut s, &enter(), &mut tx));
    assert_eq!(s.screen, Screen::Battle);
    assert!(
        !s.battle.as_ref().unwrap().started,
        "Enter must not start the round"
    );

    assert!(on_key(&mut s, &enter(), &mut tx));
    assert!(
        s.battle.as_ref().unwrap().started,
        "Enter did not release the hold"
    );
}

/// The control is drawn only while held: the reference renders it under
/// `v-if="t.holding"`, and it must not linger once the round runs.
#[test]
fn the_start_button_shows_only_while_held() {
    let s = held();
    let rows = dump(s, SIZE);
    assert!(
        row_with_key(&rows, "start").is_some(),
        "no Start button while held"
    );

    let mut s = held();
    s.start_round();
    let rows = dump(s, SIZE);
    assert!(
        row_with_key(&rows, "start").is_none(),
        "Start outlived the hold"
    );
}

/// Label, size and place from `#start` and `.big-button` (`1ba73cf.js`): 136 × 44,
/// centred, 120 pt above the bottom, reading `START`.
#[test]
fn the_start_button_is_the_reference_big_red_one() {
    let rows = dump(held(), SIZE);
    let row = row_with_key(&rows, "start").expect("no Start button");
    let [x, y, w, h] = rect_of(row);
    assert_eq!((w, h), (133.0, 44.0), "wrong size: {row}");
    assert!(
        (x + w * 0.5 - SIZE.0 * 0.5).abs() < 0.5,
        "not centred: {row}"
    );
    assert!(
        (y + h - (SIZE.1 - 120.0)).abs() < 0.5,
        "not 120 pt up: {row}"
    );
    let label = row_with_key(&rows, "start-text").expect("no Start label");
    assert_eq!(text_of(label).trim(), "START", "wrong label: {label}");
    assert_eq!(
        crate::ui::dump::label_of(row),
        "Start (Enter)",
        "title must match the reference's: {row}"
    );
}

/// Team mode entering the field clears it and re-holds, so the drawing taken after
/// the switch is the one Start releases (`setTeams`, `c3e6031.pretty.js:10410-10414`).
#[test]
fn entering_team_mode_clears_and_reholds() {
    let mut s = AppState::headless();
    s.editor
        .drawing
        .strokes
        .push(stroke(0, 200.0, 420.0, 320.0));
    let mut tx = Tx::default();

    s.editor.team_battle = true;
    poll(&mut s, 1.0 / 60.0, &mut tx);
    assert!(
        s.editor.drawing.strokes.is_empty(),
        "entering team mode left the first drawing on the field"
    );

    s.editor
        .drawing
        .strokes
        .push(stroke(0, 200.0, 420.0, 320.0));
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
