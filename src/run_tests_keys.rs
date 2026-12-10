//! The keys the reference binds beyond its hint bar: `Period`, `Backquote`, and the field sweep
//! that erase drives on a held round.

use super::*;
use crate::app::{AppState, stroke};
use crate::ui::dump::{dump, rect_of, row_with_key, text_of};
use crate::ui::theme as t;
use rune::{Key, KeyEvent, Mods};

const SIZE: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

/// Two squads across the midline, built held: only a team round is held (`:10414`).
fn held() -> AppState {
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
    s.start_battle();
    s
}

fn ev(key: Key) -> KeyEvent {
    KeyEvent {
        key,
        mods: Mods::default(),
    }
}

fn period() -> KeyEvent {
    ev(Key::Text(".".into()))
}

fn backquote() -> KeyEvent {
    ev(Key::Text("`".into()))
}

fn time(s: &AppState) -> f32 {
    s.battle.as_ref().unwrap().world.time
}

fn alive(s: &AppState) -> usize {
    s.battle
        .as_ref()
        .unwrap()
        .world
        .units
        .iter()
        .filter(|u| u.alive)
        .count()
}

/// `Period` steps one fixed tick, and only while paused (`1ba73cf.js`
/// `"Period"===t.code&&e.paused&&e.stepOnce()`, `c3e6031.pretty.js:10398`, `:8749`).
#[test]
fn period_steps_one_tick_only_while_paused() {
    let mut s = held();
    s.start_round();
    let mut tx = Tx::default();
    assert!(!on_key(&mut s, &period(), &mut tx), "nothing is paused yet");
    assert_eq!(time(&s), 0.0, "an unpaused round must not step");

    s.paused = true;
    assert!(on_key(&mut s, &period(), &mut tx), "the paused key is ours");
    assert!(
        (time(&s) - 1.0 / 60.0).abs() < 1e-6,
        "one tick, got {}",
        time(&s)
    );
    assert!(on_key(&mut s, &period(), &mut tx));
    assert!(
        (time(&s) - 2.0 / 60.0).abs() < 1e-6,
        "a second press is a second tick, never a catch-up: {}",
        time(&s)
    );
}

/// The hold still wins: a round that has not started has nothing to step.
#[test]
fn period_cannot_step_a_held_round() {
    let mut s = held();
    s.paused = true;
    let mut tx = Tx::default();
    on_key(&mut s, &period(), &mut tx);
    assert_eq!(time(&s), 0.0, "a held round has no time to advance");
}

/// `Backquote` toggles the debug block (`1ba73cf.js` `toggleStats`): hidden, then drawn at the
/// reference's 14/56 with the three lines this port can measure.
#[test]
fn backquote_toggles_the_stats_block() {
    let s = held();
    assert!(
        row_with_key(&dump(s, SIZE), "stats").is_none(),
        "the block must start hidden"
    );

    let mut s = held();
    let mut tx = Tx::default();
    assert!(on_key(&mut s, &backquote(), &mut tx));
    let rows = dump(s, SIZE);
    let block = row_with_key(&rows, "stats").expect("no stats block");
    assert_eq!(rect_of(block)[0], 14.0, "{block}");
    assert_eq!(rect_of(block)[1], 56.0, "{block}");
    let lines: Vec<&str> = rows
        .iter()
        .filter(|r| r.trim_start().starts_with("stats-line"))
        .map(|r| text_of(r))
        .collect();
    assert_eq!(lines.len(), 5, "five measured lines: {lines:?}");
    assert!(lines[0].contains(" fps  tick "), "{}", lines[0]);
    assert!(lines[1].starts_with("units "), "{}", lines[1]);
    assert!(lines[2].starts_with("bullets "), "{}", lines[2]);
}

/// A second `Backquote` clears it again, as `toggleStats` clears `statsText`.
#[test]
fn a_second_backquote_clears_the_block() {
    let mut s = held();
    let mut tx = Tx::default();
    on_key(&mut s, &backquote(), &mut tx);
    on_key(&mut s, &backquote(), &mut tx);
    assert!(
        row_with_key(&dump(s, SIZE), "stats").is_none(),
        "the second press must clear the block"
    );
}

/// The field sweep: erase frees the held units in the circle, and the drawing that produced them
/// is cut by the same circles, so Start fights exactly the survivors.
#[test]
fn erasing_a_held_field_frees_the_units_in_the_circle() {
    let mut s = held();
    let target = s.battle.as_ref().unwrap().world.units[0].pos;
    let before_alive = alive(&s);
    let before_ink: f32 = s
        .editor
        .drawing
        .strokes
        .iter()
        .map(crate::types::stroke_length)
        .sum();
    erase_field(&mut s, target.x, target.y);

    assert!(
        alive(&s) < before_alive,
        "the swept units must leave the field"
    );
    assert_eq!(time(&s), 0.0, "the round is still held");
    let after_ink: f32 = s
        .editor
        .drawing
        .strokes
        .iter()
        .map(crate::types::stroke_length)
        .sum();
    assert!(
        after_ink < before_ink,
        "the drawing must lose the ink the circle covered: {before_ink} then {after_ink}"
    );
    let reach = s.editor.brush_size;
    let stamps = crate::sim::spawn::spawn_units(&s.editor.drawing, 0);
    assert!(!stamps.is_empty(), "the rest of the line must still spawn");
    assert!(
        stamps
            .iter()
            .all(|u| (u.pos.x - target.x).hypot(u.pos.y - target.y) > reach),
        "no unit may spawn inside the erased circle"
    );
}

/// A fighting round keeps its units: only the held field is the drawing's.
#[test]
fn erasing_a_running_field_leaves_its_units_alone() {
    let mut s = held();
    s.start_round();
    let target = s.battle.as_ref().unwrap().world.units[0].pos;
    let before_alive = alive(&s);
    erase_field(&mut s, target.x, target.y);
    assert_eq!(alive(&s), before_alive, "a started round is not swept");
}

/// `E` arms the eraser on the editor, where its ring draws, and is refused on the battle screen:
/// the held field accepts only the secondary-button sweep (`battle_debug::decorate`), so an
/// erase mode there would arm nothing the player can see.
#[test]
fn e_toggles_the_eraser_on_the_editor_not_on_the_field() {
    let mut s = AppState::headless();
    let mut tx = Tx::default();
    assert!(!s.editor.erase_mode);
    assert!(on_key(&mut s, &ev(Key::Text("e".into())), &mut tx));
    assert!(s.editor.erase_mode, "E must arm the editor's eraser");
    assert!(on_key(&mut s, &ev(Key::Text("e".into())), &mut tx));
    assert!(!s.editor.erase_mode);

    let mut s = held();
    assert!(!on_key(&mut s, &ev(Key::Text("e".into())), &mut tx));
    assert!(!s.editor.erase_mode, "the field has no eraser mode to arm");
}
