//! The daze wobble's exact formula and the `Frame` turn it rides on.
//!
//! Bundle: `Qt = clamp((stun - 0.15) / 0.35, 0, 1)` (`c3e6031.pretty.js:26169`), then
//! `if (Qt > 0) Jt += 0.18 * Math.sin(9 * V + i) * Qt` (`:26170`), written `Y[he + 2]`
//! (`:26249`) and rotated into the quad about the unit's anchor by the vertex shader (`:22207`).

use crate::sim::snapshot::{SnapMotion, daze};
use crate::types::Vec2;
use crate::visuals::frame::Frame;
use crate::visuals::*;

#[test]
fn the_wobble_is_the_bundles_formula() {
    let wobble = |time: f32, index: f32, daze: f32| {
        Motion {
            time,
            index,
            daze,
            ..Motion::REST
        }
        .daze_turn()
    };
    // sin(0) is 0, so the first instant is the untouched pose.
    assert_eq!(wobble(0.0, 0.0, 1.0), 0.0);
    // 9 * (PI / 18) = PI / 2: a quarter swing, full amplitude at full daze.
    let quarter = std::f32::consts::PI / 18.0;
    assert!((wobble(quarter, 0.0, 1.0) - 0.18).abs() < 1e-6);
    assert!((wobble(quarter, 0.0, 0.5) - 0.09).abs() < 1e-6);
    // The index is a phase offset: i shifts the swing by i radians.
    assert!((wobble(0.0, std::f32::consts::FRAC_PI_2, 1.0) - 0.18).abs() < 1e-6);
    // Not dazed: no turn at any time or index.
    assert_eq!(wobble(12.3, 7.0, 0.0), 0.0);
}

#[test]
fn daze_ramps_over_the_stun_thresholds() {
    assert_eq!(daze(0.15), 0.0, "the daze started at the floor");
    assert_eq!(daze(0.0), 0.0);
    assert_eq!(daze(0.5), 1.0, "the daze did not reach full at 0.5");
    assert_eq!(daze(9.0), 1.0, "the daze is not clamped above");
    assert!((daze(0.325) - 0.5).abs() < 1e-6, "halfway is not half");
}

#[test]
fn the_motion_row_maps_the_exact_index_and_time() {
    let row = |index: f32| SnapMotion {
        daze: 0.4,
        time: 0.3,
        index,
        ..SnapMotion::default()
    };
    let m = Motion::from_snap(&row(2.0), 0.0, 1.0, 0.0, (0.5, 0.5, 0.5));
    assert_eq!(m.index, 2.0);
    // The bundle's own expression, written out: 0.18 * sin(9 * V + i) * Qt.
    let want = 0.18 * (9.0 * 0.3_f32 + 2.0).sin() * 0.4;
    assert!((m.daze_turn() - want).abs() < 1e-6);
    let other = Motion::from_snap(&row(3.0), 0.0, 1.0, 0.0, (0.5, 0.5, 0.5));
    assert_ne!(
        m.daze_turn(),
        other.daze_turn(),
        "the index did not shift the phase"
    );
    // A calm unit maps to no turn whatever its index.
    let calm = SnapMotion {
        index: 5.0,
        ..SnapMotion::default()
    };
    assert_eq!(
        Motion::from_snap(&calm, 0.0, 1.0, 0.0, (0.5, 0.5, 0.5)).daze_turn(),
        0.0
    );
}

#[test]
fn zero_turn_is_the_untouched_frame() {
    let feet = Vec2 { x: 120.0, y: 240.0 };
    let plain = Frame::new(feet, 1.2, 30.0);
    let zero = Frame::new(feet, 1.2, 30.0).turn(0.0);
    for p in [(0.0, 0.0), (1.3, -2.1), (-0.7, 0.4)] {
        assert_eq!(plain.at(p.0, p.1), zero.at(p.0, p.1));
    }
}

#[test]
fn the_turn_is_about_the_feet_after_the_mirror() {
    let feet = Vec2 { x: 300.0, y: 500.0 };
    // Facing left: the mirror is applied first, then the turn, as the shader turns the quad
    // after `size.x *= facing`.
    let left = std::f32::consts::PI;
    let a = 0.6_f32;
    let flat = Frame::new(feet, left, 24.0);
    let turned = Frame::new(feet, left, 24.0).turn(a);
    for p in [(0.9, -1.7), (-0.4, -0.2)] {
        let [x, y] = flat.at(p.0, p.1);
        let (dx, dy) = (x - feet.x, y - feet.y);
        let (s, c) = a.sin_cos();
        let want = [feet.x + c * dx - s * dy, feet.y + s * dx + c * dy];
        let got = turned.at(p.0, p.1);
        assert!(
            (got[0] - want[0]).abs() < 1e-4 && (got[1] - want[1]).abs() < 1e-4,
            "{p:?} turned to {got:?}, not {want:?}"
        );
    }
    // The anchor itself never moves: the feet are the pivot.
    assert_eq!(turned.at(0.0, 0.0), [feet.x, feet.y]);
}
