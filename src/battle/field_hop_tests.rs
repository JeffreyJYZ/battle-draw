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

/// The drawn box of a one-unit field as `(width, height)`: its ink, not the translucent contact
/// shadow under it, which stays on the ground and does not squash.
fn box_of(s: &Snapshot) -> (f32, f32) {
    let sh = shape(s, &[0], 1280.0, 720.0);
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for op in &sh.ops {
        if let Op::FillCompound {
            contours, color, ..
        } = op
        {
            if color.a < 1.0 {
                continue;
            }
            for p in contours.iter().flatten() {
                x0 = x0.min(p[0]);
                x1 = x1.max(p[0]);
                y0 = y0.min(p[1]);
                y1 = y1.max(p[1]);
            }
        }
    }
    (x1 - x0, y1 - y0)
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

#[test]
fn the_hop_squash_reaches_the_drawn_slime() {
    // The effects pass carries `gt` per unit (`effects::squash`); the field hands it to the
    // renderer, which draws x times it and y over it. A 1.22 landing is wider and flatter.
    let s = slime(0.0);
    crate::battle::effects::reset();
    let rest = box_of(&s);
    crate::battle::effects::frame(|e| e.squash[0] = 1.22);
    let landed = box_of(&s);
    crate::battle::effects::reset();
    assert!(landed.0 > rest.0, "the landing did not widen it");
    assert!(landed.1 < rest.1, "the landing did not flatten it");
}

fn roman(dip: f32) -> Snapshot {
    Snapshot {
        units: vec![SnapUnit {
            pos: Vec2 { x: 400.0, y: 400.0 },
            alive: true,
            brush: BrushId(crate::sim::defs::index_of("Roman") as u32),
            radius: 8.0,
            color: (0.5, 0.5, 0.5),
            ..SnapUnit::default()
        }],
        motion: vec![SnapMotion {
            march_dip: dip,
            ..SnapMotion::default()
        }],
        ..Snapshot::default()
    }
}

#[test]
fn the_stamp_bob_shrinks_the_drawn_roman() {
    // The bundle subtracts the bob from `gt`, the uniform quad scale, so both axes shrink by
    // `1 - 0.07` about the body centre and the feet lift by the same complement.
    let rest = box_of(&roman(0.0));
    let stamped = box_of(&roman(0.07));
    let want = 1.0 - 0.07;
    assert!(
        (stamped.0 / rest.0 - want).abs() < 1e-3,
        "width {} is not {} of {}",
        stamped.0,
        want,
        rest.0
    );
    assert!(
        (stamped.1 / rest.1 - want).abs() < 1e-3,
        "height {} is not {} of {}",
        stamped.1,
        want,
        rest.1
    );
}
