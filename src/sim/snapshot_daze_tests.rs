//! The daze channel published from stun: `Qt = clamp((stun - 0.15) / 0.35, 0, 1)`
//! (`c3e6031.pretty.js:26169`), written `v_pose.z` (`:26291`) and read by the face.

use super::super::world::World;
use super::*;

fn daze_of(stun: f32) -> f32 {
    let mut w = World::new(100.0, 100.0, 1);
    let mut u = super::super::world::mk_unit(
        0,
        0,
        super::super::defs::index_of("Soldier"),
        crate::types::Vec2 { x: 10.0, y: 10.0 },
    );
    u.stun = stun;
    w.units.push(u);
    let mut s = Snapshot::default();
    s.rebuild(&w);
    s.motion[0].daze
}

#[test]
fn stun_publishes_the_bundles_daze_ramp() {
    assert_eq!(daze_of(0.0), 0.0);
    assert_eq!(daze_of(0.1), 0.0);
    assert_eq!(daze_of(0.15), 0.0, "daze starts above the 0.15 s floor");
    assert!((daze_of(0.325) - 0.5).abs() < 1e-6, "{}", daze_of(0.325));
    assert_eq!(daze_of(0.5), 1.0, "daze clamps at 0.5 s");
    assert_eq!(daze_of(9.0), 1.0, "daze is not clamped");
    assert_eq!(daze_of(-0.01), 0.0, "a spent stun went negative");
}

#[test]
fn the_daze_formula_reads_the_bundle_table() {
    // The bundle's `(B[i] - 0.15) / 0.35` clamped, at the values it names.
    let table = [
        (0.15f32, 0.0f32),
        (0.325, 0.5),
        (0.5, 1.0),
        (0.85, 1.0),
        (0.0, 0.0),
    ];
    for (stun, want) in table {
        assert!(
            (super::motion_rows::daze(stun) - want).abs() < 1e-6,
            "at stun {stun}"
        );
    }
}
