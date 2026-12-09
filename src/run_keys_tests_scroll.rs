//! The wheel matrix: the brush resizing step, its range ends, and the screens that ignore it.

use super::*;

/// Scroll resizes the brush one step each way, and nothing else.
#[test]
fn scroll_resizes_the_brush_one_step_each_way() {
    let mut rt = editor();
    let step = crate::ui::theme::BRUSH_SCROLL_STEP;
    let start = rt.state.editor.brush_size;
    let before = snap(&rt);
    wheel(&mut rt, 1.0);
    changed_only(&before, &snap(&rt), &["brush"]);
    assert_eq!(
        rt.state.editor.brush_size,
        start - step,
        "scroll up shrinks"
    );
    let shrunk = snap(&rt);
    wheel(&mut rt, -1.0);
    changed_only(&shrunk, &snap(&rt), &["brush"]);
    assert_eq!(rt.state.editor.brush_size, start, "scroll down grows");
}

/// Scroll stops at both ends of the range and stays put past them.
#[test]
fn scroll_clamps_at_both_ends_of_the_range() {
    let mut rt = editor();
    for _ in 0..40 {
        wheel(&mut rt, 1.0);
    }
    assert_eq!(
        rt.state.editor.brush_size,
        crate::ui::theme::MIN_BRUSH_SIZE,
        "scroll up must reach the floor"
    );
    let at_floor = snap(&rt);
    wheel(&mut rt, 1.0);
    unchanged(&at_floor, &snap(&rt));

    for _ in 0..80 {
        wheel(&mut rt, -1.0);
    }
    assert_eq!(
        rt.state.editor.brush_size,
        crate::ui::theme::MAX_BRUSH_SIZE,
        "scroll down must reach the ceiling"
    );
    let at_ceiling = snap(&rt);
    wheel(&mut rt, -1.0);
    unchanged(&at_ceiling, &snap(&rt));
}
