//! The wheel matrix: the brush resizing law, its range ends, and the screens that ignore it.

use super::*;

/// Scroll resizes the brush multiplicatively, one wheel notch at a time.
#[test]
fn scroll_resizes_the_brush_one_step_each_way() {
    let mut rt = editor();
    let start = rt.state.editor.brush_size;
    let before = snap(&rt);
    wheel(&mut rt, 1.0);
    changed_only(&before, &snap(&rt), &["brush"]);
    let shrunk = rt.state.editor.brush_size;
    assert!(
        (shrunk - start * (0.0015_f32 * -1.0).exp()).abs() < 1e-3,
        "scroll up shrinks"
    );
    let shrunk_snap = snap(&rt);
    wheel(&mut rt, -1.0);
    changed_only(&shrunk_snap, &snap(&rt), &["brush"]);
    assert!(
        (rt.state.editor.brush_size - start).abs() < 1e-3,
        "scroll down grows"
    );
}

/// Scroll stops at both ends of the range and stays put past them.
#[test]
fn scroll_clamps_at_both_ends_of_the_range() {
    let mut rt = editor();
    for _ in 0..5 {
        wheel(&mut rt, 1000.0);
    }
    assert_eq!(
        rt.state.editor.brush_size,
        crate::ui::theme::MIN_BRUSH_SIZE,
        "scroll up must reach the floor"
    );
    let at_floor = snap(&rt);
    wheel(&mut rt, 1000.0);
    unchanged(&at_floor, &snap(&rt));

    for _ in 0..5 {
        wheel(&mut rt, -1000.0);
    }
    assert_eq!(
        rt.state.editor.brush_size,
        crate::ui::theme::MAX_BRUSH_SIZE,
        "scroll down must reach the ceiling"
    );
    let at_ceiling = snap(&rt);
    wheel(&mut rt, -1000.0);
    unchanged(&at_ceiling, &snap(&rt));
}
