//! Shared helpers for the hill's tests: a hill drawn at a fixed spot, its fills, and a box.
//!
//! Split from `tests/hill.rs` so the mound tests and the parts tests stay under the file cap and
//! read one draw the same way.

#![allow(dead_code)]

use super::*;
use crate::types::Vec2;

/// A hill's built shape, drawn at a fixed spot.
pub fn hill(size: f32, burning: bool) -> rune::Shape {
    hill_at(size, 0, burning)
}

/// A hill with a chosen entrance count, drawn at a fixed spot.
pub fn hill_at(size: f32, entrances: u8, burning: bool) -> rune::Shape {
    let mut sh = rune::Shape::new();
    draw_hill(
        &mut sh,
        Vec2 { x: 400.0, y: 400.0 },
        7.0,
        HillLook {
            size,
            entrances,
            wander: 0.0,
            burning,
        },
    );
    sh
}

/// Every fill in a built shape, in paint order, as `(colour, points)`.
pub fn fills(sh: &rune::Shape) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    let mut out = Vec::new();
    for op in &sh.ops {
        if let rune::shape::Op::FillCompound {
            contours, color, ..
        } = op
        {
            out.push((*color, contours.iter().flatten().copied().collect()));
        }
    }
    out
}

/// A bounding box as `(x0, y0, x1, y1)`.
pub fn bbox(pts: &[[f32; 2]]) -> (f32, f32, f32, f32) {
    let (mut x0, mut x1) = (f32::MAX, f32::MIN);
    let (mut y0, mut y1) = (f32::MAX, f32::MIN);
    for p in pts {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    (x0, y0, x1, y1)
}
