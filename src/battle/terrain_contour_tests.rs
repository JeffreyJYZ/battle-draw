//! Ripple lighting: the shader's slope term and the crest/shade iso-lines it draws.

use super::*;
use crate::sim::terrain_mask::RippleView;
use rune::shape::Op;

fn view(f: impl Fn(f32, f32) -> f32) -> RippleView {
    let (cols, rows, cell) = (32usize, 32usize, 3.0f32);
    let mut height = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        for c in 0..cols {
            height.push(f((c as f32 + 0.5) * cell, (r as f32 + 0.5) * cell));
        }
    }
    RippleView {
        x0: 0.0,
        y0: 0.0,
        cols,
        rows,
        cell,
        height,
    }
}

fn strokes(sh: &rune::Shape) -> usize {
    sh.ops
        .iter()
        .filter(|op| matches!(op, Op::Stroke { .. }))
        .count()
}

#[test]
fn ripple_light_is_the_slopes_dot_with_the_light_direction() {
    // Rising along +x: hr > hl, hu == hd, so light = (hr - hl) * -0.6 / 1.5 < 0.
    assert!(ripple_light(&view(|x, _| x), 48.0, 48.0) < 0.0);
    // Rising along +y lights the other term the same way.
    assert!(ripple_light(&view(|_, y| y), 48.0, 48.0) < 0.0);
    // Falling along +x flips the sign: the crest faces the light.
    assert!(ripple_light(&view(|x, _| -x), 48.0, 48.0) > 0.0);
    // Flat is zero.
    assert_eq!(ripple_light(&view(|_, _| 1.0), 48.0, 48.0), 0.0);
}

#[test]
fn the_crest_lines_follow_the_height_field() {
    let outline = vec![[0.0, 0.0], [96.0, 0.0], [96.0, 96.0], [0.0, 96.0]];
    // A sharp bump: its slope crosses both iso-lines on opposite sides.
    let bump = view(|x, y| {
        let (dx, dy) = (x - 48.0, y - 48.0);
        6.0 * (-(dx * dx + dy * dy) / 50.0).exp()
    });
    let mut sh = rune::Shape::new();
    ripple_lines(&mut sh, &outline, &bump);
    assert!(strokes(&sh) >= 2, "a bump drew {} lines", strokes(&sh));
    // A flat field crosses nothing.
    let mut flat = rune::Shape::new();
    ripple_lines(&mut flat, &outline, &view(|_, _| 0.0));
    assert_eq!(strokes(&flat), 0, "a flat field drew ripple lines");
}
