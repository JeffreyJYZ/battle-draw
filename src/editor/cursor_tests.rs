//! The brush cursor ring: geometry, mode tint, and hiding.

use super::*;
use crate::ui::theme;

fn ring(c: BrushCursor, diameter: f32, erasing: bool) -> Shape {
    cursor_shape(c, diameter, erasing, NEUTRAL_RING)
}

#[test]
fn a_fresh_cursor_is_hidden() {
    assert!(!BrushCursor::default().visible);
}

#[test]
fn a_visible_cursor_draws_something() {
    let c = BrushCursor::at(true, 100.0, 100.0);
    assert!(!ring(c, 20.0, false).is_empty());
}

#[test]
fn a_hidden_cursor_draws_nothing() {
    let c = BrushCursor::hidden();
    assert!(ring(c, 20.0, false).is_empty());
}

#[test]
fn the_ring_is_one_brush_diameter_across() {
    let c = BrushCursor::at(true, 200.0, 150.0);
    let diameter = theme::MAX_BRUSH_SIZE;
    let shape = ring(c, diameter, false);
    let (min, max) = bounds(&shape);
    let span_x = max[0] - min[0];
    let span_y = max[1] - min[1];
    // A sampled circle never lands exactly on its extremes, so allow under half a point short.
    assert!(
        span_x <= diameter && span_x > diameter - 0.5,
        "ring spans {span_x}, want {diameter}"
    );
    assert!(
        span_y <= diameter && span_y > diameter - 0.5,
        "ring spans {span_y}, want {diameter}"
    );
}

#[test]
fn the_ring_scales_with_the_brush_size() {
    let c = BrushCursor::at(true, 100.0, 100.0);
    let small = bounds(&ring(c, theme::MIN_BRUSH_SIZE, false));
    let big = bounds(&ring(c, theme::MAX_BRUSH_SIZE, false));
    assert!(
        big.1[0] - big.0[0] > small.1[0] - small.0[0],
        "a bigger brush must draw a bigger ring"
    );
}

#[test]
fn the_ring_follows_the_pointer() {
    let a = bounds(&ring(BrushCursor::at(true, 10.0, 10.0), 8.0, false));
    let b = bounds(&ring(BrushCursor::at(true, 300.0, 200.0), 8.0, false));
    assert!(
        (b.0[0] - a.0[0] - 290.0).abs() < 0.5,
        "ring did not move with the pointer"
    );
    assert!((b.0[1] - a.0[1] - 190.0).abs() < 0.5);
}

#[test]
fn erase_mode_turns_the_ring_red_and_dashes_it() {
    let solid = ring(BrushCursor::at(true, 50.0, 50.0), 20.0, false);
    let dashed = ring(BrushCursor::at(true, 50.0, 50.0), 20.0, true);
    assert!(
        dashed.ops.len() > solid.ops.len(),
        "the erase ring must dash"
    );
    assert_ne!(ring_color(false), ring_color(true));
    // `#brush.erasing{border-color:#d04a3a}` (`1ba73cf.js`).
    assert_eq!(ring_color(true).hex(), theme::erase_ring().alpha(0.9).hex());
    assert_eq!(theme::erase_ring().hex(), "#d04a3aff");
}

#[test]
fn a_tiny_brush_still_draws_a_readable_ring() {
    let shape = ring(BrushCursor::at(true, 5.0, 5.0), 0.5, false);
    let (min, max) = bounds(&shape);
    assert!(max[0] - min[0] >= RING_WIDTH, "a sub-ring brush collapses");
}

#[test]
fn while_drawing_the_ring_carries_a_7_percent_fill() {
    let c = BrushCursor::at(true, 50.0, 50.0);
    let sh = ring(c, 20.0, false);
    let fills: Vec<&rune::shape::Op> = sh
        .ops
        .iter()
        .filter(|op| matches!(op, rune::shape::Op::Fill { .. }))
        .collect();
    assert!(!fills.is_empty(), "drawing ring has no fill");
    if let rune::shape::Op::Fill { color, .. } = fills[0] {
        assert!((color.a - 0.07).abs() < 1e-6, "fill alpha {}", color.a);
    }
    let strokes: Vec<&rune::shape::Op> = sh
        .ops
        .iter()
        .filter(|op| matches!(op, rune::shape::Op::Stroke { .. }))
        .collect();
    assert!(
        strokes
            .iter()
            .any(|op| if let rune::shape::Op::Stroke { width, .. } = op {
                (*width - RING_WIDTH).abs() < 1e-6
            } else {
                false
            }),
        "no 1.5 border"
    );
}

/// The disc is tinted with the selected brush's colour, not one fixed neutral grey: a blue
/// brush and a red brush leave different washes (`#brush` tints with the brush colour).
#[test]
fn the_fill_carries_the_brush_colour() {
    let c = BrushCursor::at(true, 50.0, 50.0);
    let blue = ring(c, 20.0, false);
    let red = cursor_shape(c, 20.0, false, (0.9, 0.1, 0.1));
    let fill = |sh: &rune::Shape| {
        sh.ops
            .iter()
            .find_map(|op| match op {
                rune::shape::Op::Fill { color, .. } => Some(*color),
                _ => None,
            })
            .expect("no fill")
    };
    let blue = fill(&blue);
    let red = fill(&red);
    assert!(
        blue.b > blue.r,
        "a blue brush must leave a blue-leaning wash: {blue:?}"
    );
    assert!(
        red.r > red.b,
        "a red brush must leave a red-leaning wash: {red:?}"
    );
    assert_ne!(blue, red, "two brushes left the same neutral disc");
}

#[test]
fn while_erasing_the_ring_carries_a_6_percent_red_fill_and_dashes() {
    let c = BrushCursor::at(true, 50.0, 50.0);
    let sh = ring(c, 20.0, true);
    let fills: Vec<&rune::shape::Op> = sh
        .ops
        .iter()
        .filter(|op| matches!(op, rune::shape::Op::Fill { .. }))
        .collect();
    assert!(!fills.is_empty(), "erase ring has no fill");
    if let rune::shape::Op::Fill { color, .. } = fills[0] {
        assert!((color.a - 0.06).abs() < 1e-6, "fill alpha {}", color.a);
        assert_eq!(color.hex(), theme::erase_ring().alpha(0.06).hex());
    }
    // dashed: more than one stroke
    let strokes: Vec<&rune::shape::Op> = sh
        .ops
        .iter()
        .filter(|op| matches!(op, rune::shape::Op::Stroke { .. }))
        .collect();
    assert!(strokes.len() > 1, "erase ring not dashed");
}

#[test]
fn a_hidden_cursor_draws_no_shape_at_all() {
    let sh = cursor_shape(BrushCursor::hidden(), 20.0, false, NEUTRAL_RING);
    assert!(sh.is_empty());
}

/// A shape's bounding box over every op's points.
fn bounds(sh: &rune::Shape) -> ([f32; 2], [f32; 2]) {
    let mut min = [f32::MAX; 2];
    let mut max = [f32::MIN; 2];
    for op in &sh.ops {
        if let rune::shape::Op::Stroke { points, .. } = op {
            for p in points {
                min[0] = min[0].min(p[0]);
                min[1] = min[1].min(p[1]);
                max[0] = max[0].max(p[0]);
                max[1] = max[1].max(p[1]);
            }
        }
    }
    (min, max)
}
