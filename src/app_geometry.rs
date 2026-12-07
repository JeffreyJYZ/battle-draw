//! Field geometry the round is built from: the midline split and a test stroke.

use crate::app::MIDLINE_X;
use crate::types::{Drawing, Stroke, Vec2};

/// Splits strokes by their centroid against the midline: left is Red, right is Blue.
pub fn split_at_midline(d: &Drawing) -> (Drawing, Drawing) {
    let mut left = Drawing {
        strokes: Vec::new(),
    };
    let mut right = Drawing {
        strokes: Vec::new(),
    };
    for st in &d.strokes {
        let cx = st.points.iter().map(|p| p.x).sum::<f32>() / st.points.len().max(1) as f32;
        let side = if cx < MIDLINE_X {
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
