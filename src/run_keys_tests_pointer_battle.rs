//! The battle and result pointer matrix: the held field's eraser, and the screens that own no
//! pointer gesture at all.

use super::*;
use crate::dev::e2e_support::drag;
use crate::types::stroke_length;
use rune::PointerButton;

/// A secondary press, a move and a release, as a person erases with.
fn right_drag(rt: &mut Runtime<AppState>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.frame(DT);
    rt.button_down(from.0, from.1, PointerButton::Secondary);
    rt.frame(DT);
    rt.pointer_move(to.0, to.1);
    rt.frame(DT);
    rt.button_up(to.0, to.1, PointerButton::Secondary);
    rt.frame(DT);
}

/// The ink on the field, so an erase can be told from a draw.
fn ink(rt: &Runtime<AppState>) -> f32 {
    rt.state
        .editor
        .drawing
        .strokes
        .iter()
        .map(stroke_length)
        .sum()
}

/// Living units on both sides.
fn alive(rt: &Runtime<AppState>) -> u32 {
    let b = rt.state.battle.as_ref().unwrap();
    b.world.alive_of(0) + b.world.alive_of(1)
}

/// A right drag on the held field frees the units under the circle and cuts the ink with them.
#[test]
fn a_right_drag_erases_the_held_field_and_draws_nothing() {
    let mut rt = held_battle();
    let target = rt.state.battle.as_ref().unwrap().world.units[0].pos;
    let alive_before = alive(&rt);
    let ink_before = ink(&rt);
    let before = snap(&rt);
    right_drag(&mut rt, (target.x, target.y), (target.x + 4.0, target.y));
    changed_only(&before, &snap(&rt), &["strokes", "alive"]);
    assert!(
        alive(&rt) < alive_before,
        "the swept unit must leave the field"
    );
    assert!(
        ink(&rt) < ink_before,
        "the drawing must lose the ink it covered"
    );
    assert!(
        !rt.state.battle.as_ref().unwrap().started,
        "erasing the field must not start the round"
    );
    assert_eq!(rt.state.screen, Screen::Battle);
}

/// A left drag on the held field draws nothing: the battle canvas is the eraser, not a page.
#[test]
fn a_left_drag_on_the_held_field_draws_nothing() {
    let mut rt = held_battle();
    let before = snap(&rt);
    drag(&mut rt, (600.0, 500.0), (700.0, 500.0));
    unchanged(&before, &snap(&rt));
}

/// A running round owns no pointer gesture: neither drag draws or erases, and the wheel does not
/// touch the brush.
#[test]
fn pointer_does_nothing_on_a_running_battle() {
    let mut rt = paused_battle();
    let before = snap(&rt);
    drag(&mut rt, (600.0, 500.0), (700.0, 500.0));
    unchanged(&before, &snap(&rt));
    right_drag(&mut rt, (600.0, 500.0), (700.0, 500.0));
    unchanged(&before, &snap(&rt));
    wheel(&mut rt, -1.0);
    unchanged(&before, &snap(&rt));
}

/// The result card owns no pointer gesture at all.
#[test]
fn pointer_does_nothing_on_the_result() {
    let mut rt = result();
    let before = snap(&rt);
    drag(&mut rt, (400.0, 300.0), (500.0, 300.0));
    unchanged(&before, &snap(&rt));
    right_drag(&mut rt, (400.0, 300.0), (500.0, 300.0));
    unchanged(&before, &snap(&rt));
    wheel(&mut rt, 1.0);
    unchanged(&before, &snap(&rt));
}
