//! The brush-size stepper's behaviour: presses step through the wheel's own law, and the
//! ends of the range clamp with the dead button dimmed.

use super::*;
use crate::editor::{EditorState, on_wheel, wheel_size};
use crate::ui::pills::{BRUSH_STEP_DY, step_size};
use crate::ui::theme as t;

#[test]
fn a_press_steps_through_the_same_on_wheel_the_canvas_uses() {
    let mut rt = runtime(14.0);
    for (key, dy) in [
        ("brush-size-plus", -BRUSH_STEP_DY),
        ("brush-size-minus", BRUSH_STEP_DY),
    ] {
        let mut expect = EditorState::new();
        expect.brush_size = rt.state.editor.brush_size;
        let mut tx = rune::Tx::default();
        assert!(on_wheel(&mut expect, dy, &mut tx));
        click_key(&mut rt, key);
        let got = rt.state.editor.brush_size;
        assert!(
            (got - expect.brush_size).abs() < 1e-3,
            "{key}: got {got}, wheel says {}",
            expect.brush_size
        );
        assert!(!rt.state.editor.team_battle, "{key} flipped the toggle too");
        assert!(
            rt.state.editor.drawing.strokes.is_empty(),
            "{key} drew a stroke"
        );
    }
    click_key(&mut rt, "brush-size-plus");
    click_key(&mut rt, "brush-size-plus");
    let mut wheel = EditorState::new();
    wheel.brush_size = 14.0;
    let mut tx = rune::Tx::default();
    for _ in 0..2 {
        on_wheel(&mut wheel, -BRUSH_STEP_DY, &mut tx);
    }
    assert!(
        (rt.state.editor.brush_size - wheel.brush_size).abs() < 1e-3,
        "2 presses vs 2 notches"
    );
}

#[test]
fn the_stepper_clamps_at_both_ends_and_dims_the_dead_button() {
    let p = t::palette();
    let mut size = 14.0;
    for _ in 0..40 {
        size = step_size(size, true);
    }
    assert_eq!(size, t::MAX_BRUSH_SIZE);
    assert_eq!(step_size(size, true), size, "plus at max must not move");
    for _ in 0..60 {
        size = step_size(size, false);
    }
    assert_eq!(size, t::MIN_BRUSH_SIZE);
    assert_eq!(step_size(size, false), size, "minus at min must not move");
    assert!((step_size(14.0, true) - wheel_size(14.0, -BRUSH_STEP_DY)).abs() < 1e-6);
    let mut rt = runtime(t::MAX_BRUSH_SIZE);
    assert_ne!(
        info(&rt, "brush-size-plus").fill,
        p.chip_selected,
        "plus reads live at max"
    );
    assert_eq!(
        info(&rt, "brush-size-plus-mark").text_color,
        Some(p.ink_muted)
    );
    assert_eq!(info(&rt, "brush-size-minus").fill, p.chip_selected);
    click_key(&mut rt, "brush-size-plus");
    assert_eq!(
        rt.state.editor.brush_size,
        t::MAX_BRUSH_SIZE,
        "dead plus moved the size"
    );
    click_key(&mut rt, "brush-size-minus");
    assert!(
        rt.state.editor.brush_size < t::MAX_BRUSH_SIZE,
        "minus is live at max"
    );
    let mut rt = runtime(t::MIN_BRUSH_SIZE);
    assert_ne!(info(&rt, "brush-size-minus").fill, p.chip_selected);
    assert_eq!(
        info(&rt, "brush-size-minus-mark").text_color,
        Some(p.ink_muted)
    );
    click_key(&mut rt, "brush-size-minus");
    assert_eq!(
        rt.state.editor.brush_size,
        t::MIN_BRUSH_SIZE,
        "dead minus moved the size"
    );
}
