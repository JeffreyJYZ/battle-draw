//! The Snake's neck at rest and at the strike pose. The bundle's shader (`c3e6031.pretty.js`,
//! the snake head block at `:22213`) only agapes the jaw while `pose.y` is up; it draws the head
//! at the fixed `SNAKE_HEAD_AT = (-1.5, 0.0)` with no pose-dependent lift, bend or scale on the
//! neck or body. So the strike pose changes the jaw only, and the head's painted extent is the
//! same at rest and at the strike. This test pins that baseline.

use crate::types::BrushId;
use crate::visuals::{Pose, silhouette_pose};

fn bbox(loops: &[crate::visuals::desc::Loop]) -> (f32, f32, f32, f32) {
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for l in loops {
        for &(x, y) in l.pts {
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
    }
    (x0, x1, y0, y1)
}

#[test]
fn snake_strike_does_not_raise_the_neck() {
    const SNAKE: u32 = 14;
    let rest = silhouette_pose(BrushId(SNAKE), Pose::Rest);
    let strike = silhouette_pose(BrushId(SNAKE), Pose::Agape);
    let (_, _, ry0, ry1) = bbox(rest);
    let (_, _, sy0, sy1) = bbox(strike);
    println!("snake rest y: [{ry0}, {ry1}] strike y: [{sy0}, {sy1}]");
    // Baseline (bundle has no neck lift): the only vertical change is the jaw opening upward,
    // so the strike's lower edge rises slightly while its upper edge is unchanged within 0.008.
    assert!(
        (ry0 - sy0).abs() < 0.06,
        "rest/strike lower edge drifted: {ry0} vs {sy0}"
    );
    assert!(
        (ry1 - sy1).abs() < 0.01,
        "rest/strike upper edge drifted: {ry1} vs {sy1}"
    );
    // Pin the exact painted extents so a later (wrong) change fails loudly.
    assert_eq!(ry0, -0.5571);
    assert_eq!(ry1, 0.5592);
    assert_eq!(sy0, -0.5085);
    assert_eq!(sy1, 0.5666);
}
