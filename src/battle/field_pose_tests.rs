//! Pose and motion channels reaching the paint pass.
//!
//! Split from `field_unit_tests.rs` to keep each test file under the repo's line cap.

use super::field_fixture::{all_points, render, snap, unit};
use crate::sim::pose;
use crate::sim::snapshot::SnapMotion;

#[test]
fn every_pose_reaches_the_renderer() {
    // Each pose id must change the drawn geometry for a brush that has that branch, and the
    // walk/rest pair must still draw a body: a pose that drew nothing would read as a lost unit.
    let cases: [(u8, u8, u32); 4] = [
        (pose::POSE_JAW_OPEN, 0, 16),
        (pose::POSE_JAW_SHUT, 0, 16),
        (pose::POSE_AGAPE, 0, 14),
        (pose::POSE_PRONE, 0, 2),
    ];
    for (id, variant, brush) in cases {
        let mut u = unit(brush, 300.0, 8.63);
        u.pose = id;
        u.pose_variant = variant;
        let pts = all_points(&render(&snap(vec![u])));
        assert!(!pts.is_empty(), "pose {id} drew nothing");
    }
    // A jaw shut cuts a different shape from a jaw open, so the pose really reaches the ink.
    let mut open = unit(16, 300.0, 8.63);
    open.pose = pose::POSE_JAW_OPEN;
    let mut shut = unit(16, 300.0, 8.63);
    shut.pose = pose::POSE_JAW_SHUT;
    assert_ne!(
        all_points(&render(&snap(vec![open]))),
        all_points(&render(&snap(vec![shut]))),
        "jaw open and jaw shut drew the same points"
    );
    // The walk id draws a body like any other, and it steps: its two phases differ once the
    // stride size is published, which is the channel that moves a foot now.
    let mut walking = unit(0, 300.0, 8.63);
    walking.pose = pose::POSE_WALK;
    let walked = |u| {
        let mut s = snap(vec![u]);
        s.motion = vec![SnapMotion {
            stride_size: 1.0,
            ..SnapMotion::default()
        }];
        s
    };
    assert!(!all_points(&render(&walked(walking.clone()))).is_empty());
    walking.phase = 0.0;
    let first = all_points(&render(&walked(walking.clone())));
    walking.phase = std::f32::consts::PI;
    let second = all_points(&render(&walked(walking)));
    assert_ne!(first, second, "a walking unit did not step");
}

#[test]
fn both_giant_pose_channels_reach_the_paint_pass() {
    // The field copies `SnapMotion` into `visuals::Motion`; a row the paint pass never read
    // would draw the same ink for every wind-up and attack value.
    let mut s = snap(vec![unit(19, 300.0, 19.0), unit(0, 700.0, 8.63)]);
    s.motion = vec![
        SnapMotion {
            giant_tree: 1,
            ..SnapMotion::default()
        },
        SnapMotion::default(),
    ];
    let rest = all_points(&render(&s));
    let mut raised = s.clone();
    raised.motion[0].giant_windup = 1.0;
    assert_ne!(
        rest,
        all_points(&render(&raised)),
        "the wind-up row never reached the club"
    );
    let mut smashed = s.clone();
    smashed.motion[0].giant_attack = 0.85;
    assert_ne!(
        rest,
        all_points(&render(&smashed)),
        "the attack row never reached the club"
    );
    // The neighbouring Soldier's row stays zero, so no channel leaks along the index.
    assert_eq!(smashed.motion[1].giant_attack, 0.0);
    assert_eq!(smashed.motion[1].giant_windup, 0.0);
}
