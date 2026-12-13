//! The stepper readout tells the truth: its number and dot are the painted
//! diameter the canvas ring traces, wall factor included.

use super::*;
use crate::app::AppState;
use crate::ui::dump::{dump, row_with_key, text_of};
use crate::ui::pills::dot_diameter;

/// The ring's painted span, read off the shape's stroke points, as the view
/// builds it (`editor::view`): cardinal points land on the extremes, so the
/// span is the diameter the ring traces within sampling error.
fn painted_ring_span(editor: &crate::editor::EditorState) -> f32 {
    let shape = crate::editor::cursor_shape(
        editor.cursor,
        crate::editor::ring_diameter(editor),
        editor.shows_erase_ring(),
        editor.brush_rgb(),
    );
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for op in &shape.ops {
        if let rune::shape::Op::Stroke { points, .. } = op {
            for p in points {
                lo = lo.min(p[0]);
                hi = hi.max(p[0]);
            }
        }
    }
    hi - lo
}

#[test]
fn the_label_and_dot_agree_with_the_painted_ring() {
    // Stored sizes are radii; the sim stamps a disc of that radius (area
    // PI*d*d), so the painted diameter is twice it. The label must say that
    // diameter, for the wall's 0.75 factor as for a soldier, and in erase
    // mode the full size the erase ring shows.
    for (radius, wall, erase, want) in [
        (4.0, false, false, 8.0),
        (14.0, false, false, 28.0),
        (40.0, false, false, 80.0),
        (160.0, false, false, 320.0),
        (160.0, true, false, 240.0),
        (160.0, true, true, 320.0),
    ] {
        let mut s = AppState::headless();
        s.editor.brush_size = radius;
        if wall {
            s.editor.selected_brush = 22;
        }
        s.editor.erase_mode = erase;
        // The ring is visible in play; show it so the shape carries points.
        s.editor.cursor = crate::editor::BrushCursor::at(true, 400.0, 300.0);
        let span = painted_ring_span(&s);
        assert!(
            (span - want).abs() <= 1.0,
            "radius {radius} wall={wall} erase={erase}: ring spans {span}, want {want}"
        );
        let rows = dump(s, REF);
        let label: f32 = text_of(row_with_key(&rows, "brush-size-label").expect("no readout"))
            .parse()
            .expect("label is a number");
        assert!(
            (label - span).abs() <= 1.0,
            "radius {radius} wall={wall} erase={erase}: label {label} vs ring {span}"
        );
        let dot = rect_in(&rows, "brush-dot");
        assert!(
            near(dot[2], dot_diameter(want)),
            "radius {radius} wall={wall} erase={erase}: dot {} not {}",
            dot[2],
            dot_diameter(want)
        );
    }
}

#[test]
fn the_dot_is_monotonic_and_never_full_at_mid_range() {
    let mut prev = 0.0f32;
    for diameter in [8.0, 28.0, 80.0, 160.0, 240.0, 320.0] {
        let d = dot_diameter(diameter);
        assert!(d > prev, "diameter {diameter}: dot {d} not above {prev}");
        assert!(d <= 20.0, "diameter {diameter}: dot {d} escapes the slot");
        prev = d;
    }
    assert!(dot_diameter(160.0) < 20.0, "mid-range fills the slot");
}
