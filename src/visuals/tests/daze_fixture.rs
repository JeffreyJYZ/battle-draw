//! Shared reads for the daze tests: a brush drawn at a fixed spot, its flat fills and contours.
//!
//! Bundle source `c3e6031.pretty.js:22213`, with `daze` written from `stun` at `:26169`.

pub use super::layers_fixture::{bbox, draw_moved, fills, same};
use crate::types::Vec2;
use crate::visuals::*;

pub const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };
/// One body radius at the fixture's 26-point quad (`quad / 6`).
pub const R: f32 = 26.0 / 6.0;
pub const IVORY: (f32, f32, f32) = (0.984, 0.98, 0.965);
pub const SWEAT: (f32, f32, f32) = (0.5, 0.78, 1.0);
pub const ANGER: (f32, f32, f32) = (0.88, 0.19, 0.16);

pub fn moved(m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(0, AT, 26.0, Step::Left, m))
}

pub fn dazed(m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    moved(Motion { daze: 0.3, ..m })
}

pub fn of(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> Vec<Vec<[f32; 2]>> {
    f.iter()
        .filter(|(x, _)| same((x.r, x.g, x.b), c))
        .map(|(_, p)| p.clone())
        .collect()
}

pub fn has(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> bool {
    f.iter().any(|(x, _)| same((x.r, x.g, x.b), c))
}

pub fn centre(pts: &[[f32; 2]]) -> [f32; 2] {
    let (x0, y0, x1, y1) = bbox(pts);
    [0.5 * (x0 + x1), 0.5 * (y0 + y1)]
}

/// Every flat fill as `(colour, its contour loops)`.
pub fn contours(sh: &rune::Shape) -> Vec<(rune::Color, Vec<Vec<[f32; 2]>>)> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            rune::shape::Op::FillCompound {
                contours, color, ..
            } => Some((*color, contours.to_vec())),
            _ => None,
        })
        .collect()
}
