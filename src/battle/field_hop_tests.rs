//! The Slime's leap reaches the field: the motion row's `hop_lift` lifts the drawn body.
//!
//! `src/sim/slime.rs` publishes the arc on `SnapMotion::hop_lift`; this holds the last link, that
//! `field::shape` reads it, so a future row that drops the channel fails here and not on screen.

use super::*;
use crate::sim::snapshot::{SnapMotion, SnapUnit, Snapshot};
use crate::types::{BrushId, Vec2};
use rune::shape::Op;

const SLIME: u32 = 17;

fn slime(lift: f32) -> Snapshot {
    Snapshot {
        units: vec![SnapUnit {
            pos: Vec2 { x: 400.0, y: 400.0 },
            alive: true,
            brush: BrushId(SLIME),
            radius: 8.0,
            color: (0.5, 0.5, 0.5),
            ..SnapUnit::default()
        }],
        motion: vec![SnapMotion {
            hop_lift: lift,
            ..SnapMotion::default()
        }],
        ..Snapshot::default()
    }
}

/// The highest drawn ink of a one-unit field, in screen points.
fn top(s: &Snapshot) -> f32 {
    let sh = shape(s, &[0], 1280.0, 720.0);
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
fn a_leaping_slime_is_drawn_above_a_resting_one() {
    let rest = top(&slime(0.0));
    let peak = top(&slime(0.9 * 8.0));
    assert!(
        peak < rest - 7.0,
        "peak {peak} is not above rest {rest} by the lift"
    );
}
