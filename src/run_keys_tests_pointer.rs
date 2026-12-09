//! The editor's pointer matrix: draw, erase, press and wheel through the canvas's own handlers.

use super::*;
use crate::dev::e2e_support::{click_at, drag};
use crate::types::stroke_length;
use rune::PointerButton;

/// One secondary press, one move, one release: a right drag, as a person erases with.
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

/// A left drag commits one stroke at the selected brush and size, and moves nothing else.
#[test]
fn a_left_drag_draws_one_stroke_and_nothing_else() {
    let mut rt = editor();
    text(&mut rt, "2");
    let size = rt.state.editor.brush_size;
    let brush = rt.state.editor.selected_brush as u32;
    let before = snap(&rt);
    drag(&mut rt, (200.0, 320.0), (420.0, 320.0));
    changed_only(&before, &snap(&rt), &["strokes"]);
    let strokes = &rt.state.editor.drawing.strokes;
    assert_eq!(strokes.len(), 1, "one drag, one stroke");
    assert_eq!(strokes[0].points.len(), 2, "both drag points must land");
    assert_eq!(strokes[0].width, size, "the stroke takes the brush size");
    assert_eq!(
        strokes[0].brush, brush,
        "the stroke takes the selected brush"
    );
    assert!(!rt.state.editor.erasing, "a left drag must not erase");
}

/// A press that never moves still draws one stamp, not nothing.
#[test]
fn a_press_with_no_move_draws_one_stamp() {
    let mut rt = editor();
    let before = snap(&rt);
    click_at(&mut rt, 300.0, 300.0);
    changed_only(&before, &snap(&rt), &["strokes"]);
    assert_eq!(rt.state.editor.drawing.strokes.len(), 1);
    assert_eq!(
        rt.state.editor.drawing.strokes[0].points.len(),
        1,
        "a press is one point, the stamp"
    );
}

/// A drag whose move is zero length commits one stamp rather than dropping the gesture.
#[test]
fn a_zero_length_drag_draws_one_stamp_not_none() {
    let mut rt = editor();
    rt.pointer_move(300.0, 300.0);
    rt.frame(DT);
    rt.pointer_down(300.0, 300.0);
    rt.frame(DT);
    rt.pointer_move(300.0, 300.0);
    rt.frame(DT);
    rt.pointer_up(300.0, 300.0);
    rt.frame(DT);
    let strokes = &rt.state.editor.drawing.strokes;
    assert_eq!(strokes.len(), 1, "a zero-length drag must still commit");
    assert!(
        (1..=2).contains(&strokes[0].points.len()),
        "one stamp's worth of points, got {}",
        strokes[0].points.len()
    );
    assert!(!rt.state.editor.erasing);
}

/// A right drag cuts the ink and draws nothing.
#[test]
fn a_right_drag_erases_the_ink_and_draws_nothing() {
    let mut rt = editor();
    drag(&mut rt, (200.0, 320.0), (420.0, 320.0));
    let ink_before = ink(&rt);
    let before = snap(&rt);
    right_drag(&mut rt, (300.0, 320.0), (320.0, 320.0));
    changed_only(&before, &snap(&rt), &["strokes"]);
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        2,
        "the sweep must split the line, not add a stroke"
    );
    assert!(ink(&rt) < ink_before, "the ink must shrink");
    assert!(
        !rt.state.editor.erase_mode,
        "a right drag is not erase mode"
    );
    assert!(
        !rt.state.editor.erasing,
        "the erase state must clear on release"
    );
}

/// `E` then a left drag erases: the same sweep, on the primary button.
#[test]
fn erase_mode_turns_a_left_drag_into_the_same_sweep() {
    let mut rt = editor();
    drag(&mut rt, (200.0, 320.0), (420.0, 320.0));
    text(&mut rt, "e");
    let ink_before = ink(&rt);
    let before = snap(&rt);
    drag(&mut rt, (300.0, 320.0), (320.0, 320.0));
    changed_only(&before, &snap(&rt), &["strokes"]);
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        2,
        "the line is cut, not redrawn"
    );
    assert!(ink(&rt) < ink_before, "the ink must shrink");
    assert!(
        rt.state.editor.erase_mode,
        "erase mode persists across strokes"
    );
}

/// Releasing outside the canvas ends the stroke cleanly, with nothing left in flight.
#[test]
fn releasing_outside_the_canvas_ends_the_stroke() {
    let mut rt = editor();
    rt.pointer_move(500.0, 300.0);
    rt.frame(DT);
    rt.pointer_down(500.0, 300.0);
    rt.frame(DT);
    rt.pointer_move(600.0, 340.0);
    rt.frame(DT);
    // Past the window's right and bottom edges: no element is under this release.
    rt.pointer_up(1400.0, 800.0);
    rt.frame(DT);
    assert!(
        rt.state.editor.current_stroke.is_none(),
        "a release outside must not leave a stroke in flight"
    );
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        1,
        "the drag must land as one stroke"
    );
    assert!(
        !rt.state.editor.erasing,
        "no erase state may survive the release"
    );
}
