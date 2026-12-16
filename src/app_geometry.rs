//! Field geometry the round is built from: the midline split and a test stroke.

use crate::app::MIDLINE_X;
use crate::types::{Drawing, Stroke, Vec2};

/// Splits strokes by their **start x** against the midline: left is Red, right
/// is Blue. The bundle calls `teamAt(n)` with the stroke's first pointer
/// position at paint time (`c3e6031.pretty.js:9579-9582`, `:6884-6886`), not
/// with a centroid. The exact boundary x belongs to the right team.
pub fn split_at_midline(d: &Drawing) -> (Drawing, Drawing) {
    let mut left = Drawing {
        strokes: Vec::new(),
    };
    let mut right = Drawing {
        strokes: Vec::new(),
    };
    for st in &d.strokes {
        let start_x = st.points.first().map_or(MIDLINE_X, |p| p.x);
        let side = if start_x < MIDLINE_X {
            &mut left
        } else {
            &mut right
        };
        side.strokes.push(st.clone());
    }
    (left, right)
}

/// A horizontal stroke on `y`, for tests and the demo.
pub fn stroke(brush: u32, x0: f32, x1: f32, y: f32) -> Stroke {
    Stroke {
        points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
        width: 12.0,
        brush,
    }
}
