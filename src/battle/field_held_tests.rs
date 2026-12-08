//! The held body's position reaches the field: a hurled victim's row carries the position and
//! height the Giant's hurl set, and the field draws it there.
//!
//! `src/sim/giant_hurl.rs` publishes the victim at the Giant's hand on a rising arc
//! (`SnapUnit::pos`, `SnapUnit::z`), the arc's progress being the hurl's share of the Giant's
//! `v_more.z` lift. This holds the last link: `field::shape` applies the published height, so a
//! future row that drops it fails here and not on screen.

use super::*;
use crate::sim::snapshot::{SnapMotion, SnapUnit, Snapshot};
use crate::types::{BrushId, Vec2};
use rune::shape::Op;

const GIANT: u32 = 19;
const SOLDIER: u32 = 0;

/// A Giant mid-hurl (`giant_lift` 2.5, the grip) and the body it holds, at height `z`.
fn hurled(z: f32) -> Snapshot {
    let unit = |brush: u32, radius: f32, y: f32, z: f32| SnapUnit {
        pos: Vec2 { x: 400.0, y },
        z,
        alive: true,
        brush: BrushId(brush),
        radius,
        color: (0.5, 0.5, 0.5),
        ..SnapUnit::default()
    };
    Snapshot {
        units: vec![unit(GIANT, 2.0, 400.0, 0.0), unit(SOLDIER, 8.0, 401.0, z)],
        motion: vec![
            SnapMotion {
                giant_lift: 2.5,
                ..SnapMotion::default()
            },
            SnapMotion::default(),
        ],
        ..Snapshot::default()
    }
}

/// The highest drawn ink of the field, in screen points: the held body is the tallest thing.
fn top(s: &Snapshot) -> f32 {
    let sh = shape(s, &[0, 1], 1280.0, 720.0);
    let mut y = f32::MAX;
    for op in &sh.ops {
        if let Op::FillCompound { contours, .. } = op {
            for p in contours.iter().flatten() {
                y = y.min(p[1]);
            }
        }
    }
    y
}

#[test]
fn a_hurled_bodys_held_position_uses_the_published_lift() {
    let down = top(&hurled(0.0));
    let up = top(&hurled(12.0));
    assert!(
        (down - up - 12.0).abs() < 0.5,
        "a body 12 px up drew {:.2} px higher",
        down - up
    );
}
