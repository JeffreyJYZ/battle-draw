//! The hill's entrances: the holes round its front, one per `more.y`, turned by `more.z`.
//!
//! Split from `tests/hill.rs` so the mound's shape and its entrance placement stay two readable
//! files. `antHillBean` draws them at `:1716-1726`; each test reads the built `Shape` back.

use super::{HOLE_DARK, HillLook, draw_hill};
use crate::types::Vec2;

/// A hill with a chosen size, entrance count and wander, drawn at a fixed spot.
fn hill_at(size: f32, entrances: u8, wander: f32) -> rune::Shape {
    let mut sh = rune::Shape::new();
    draw_hill(
        &mut sh,
        Vec2 { x: 400.0, y: 400.0 },
        7.0,
        HillLook {
            size,
            entrances,
            wander,
            burning: false,
        },
    );
    sh
}

/// The centres of every dark hole in a built shape, in paint order: the one on top, then one per
/// entrance.
fn dark_centres(sh: &rune::Shape) -> Vec<[f32; 2]> {
    let dark = |c: &rune::Color| {
        (c.r - HOLE_DARK.0).abs() < 1e-4
            && (c.g - HOLE_DARK.1).abs() < 1e-4
            && (c.b - HOLE_DARK.2).abs() < 1e-4
    };
    sh.ops
        .iter()
        .filter_map(|op| match op {
            rune::shape::Op::FillCompound {
                contours, color, ..
            } if dark(color) => {
                let pts: Vec<[f32; 2]> = contours.iter().flatten().copied().collect();
                let n = pts.len().max(1) as f32;
                let (x, y) = pts.iter().fold((0.0, 0.0), |a, p| (a.0 + p[0], a.1 + p[1]));
                Some([x / n, y / n])
            }
            _ => None,
        })
        .collect()
}

#[test]
fn each_entrance_draws_a_hole() {
    // One lip and one dark hole per entrance, and the shader's loop stops at four.
    for n in 0..=6u8 {
        let dark = dark_centres(&hill_at(0.6, n, 0.0)).len();
        let want = 1 + (n as usize).min(4);
        assert_eq!(
            dark, want,
            "{n} entrances drew {dark} dark fills, want {want}"
        );
    }
}

#[test]
fn the_wander_turns_the_entrances() {
    // `more.z` is added to every entrance's angle (`antHillBean`), so a hill whose unit wandered
    // draws its holes somewhere else; the hole on top of the mound does not move.
    let still = dark_centres(&hill_at(0.6, 3, 0.0));
    let turned = dark_centres(&hill_at(0.6, 3, 0.6));
    assert_eq!(still.len(), 4, "not the top eye and three entrances");
    assert_eq!(
        still.len(),
        turned.len(),
        "the wander changed the hole count"
    );
    let d = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    assert!(d(still[0], turned[0]) < 1e-3, "the top hole moved");
    for k in 1..still.len() {
        assert!(
            d(still[k], turned[k]) > 0.1,
            "entrance {k} did not move with the wander: {:?} against {:?}",
            still[k],
            turned[k]
        );
    }
}
