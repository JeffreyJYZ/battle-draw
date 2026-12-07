//! The hill's entrances: the holes round its front, one per `more.y`.
//!
//! Split from `tests/hill.rs` so the mound's shape and its entrance count stay two readable files.
//! `antHillBean` draws them at `:1716-1726`; each test reads the built `Shape` back.

use super::{HOLE_DARK, HillLook, draw_hill};
use crate::types::Vec2;

/// A hill with a chosen entrance count, drawn at a fixed spot.
fn hill_at(size: f32, entrances: u8) -> rune::Shape {
    let mut sh = rune::Shape::new();
    draw_hill(
        &mut sh,
        Vec2 { x: 400.0, y: 400.0 },
        7.0,
        HillLook {
            size,
            entrances,
            burning: false,
        },
    );
    sh
}

/// Every dark hole in a built shape: the one on top and one per entrance.
fn dark_holes(sh: &rune::Shape) -> usize {
    let dark = |c: &rune::Color| {
        (c.r - HOLE_DARK.0).abs() < 1e-4
            && (c.g - HOLE_DARK.1).abs() < 1e-4
            && (c.b - HOLE_DARK.2).abs() < 1e-4
    };
    sh.ops
        .iter()
        .filter_map(|op| match op {
            rune::shape::Op::FillCompound { color, .. } => Some(color),
            _ => None,
        })
        .filter(|c| dark(c))
        .count()
}

#[test]
fn each_entrance_draws_a_hole() {
    // One lip and one dark hole per entrance, and the shader's loop stops at four.
    for n in 0..=6u8 {
        let dark = dark_holes(&hill_at(0.6, n));
        let want = 1 + (n as usize).min(4);
        assert_eq!(
            dark, want,
            "{n} entrances drew {dark} dark fills, want {want}"
        );
    }
}
