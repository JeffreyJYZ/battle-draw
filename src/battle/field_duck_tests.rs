use super::field_fixture::{all_points, render, snap, unit};
use crate::sim::snapshot::SnapMotion;

#[test]
fn melee_unit_ducks_in_window_through_field() {
    let mut s0 = snap(vec![unit(11, 300.0, 8.63)]); // Ape (melee)
    s0.motion = vec![SnapMotion {
        flinch_at: 0.0,
        time: 0.0,
        ..SnapMotion::default()
    }];
    let mut s1 = snap(vec![unit(11, 300.0, 8.63)]);
    s1.motion = vec![SnapMotion {
        flinch_at: 0.5,
        time: 0.8,
        ..SnapMotion::default()
    }];
    assert_ne!(
        all_points(&render(&s0)),
        all_points(&render(&s1)),
        "melee in-window duck changed nothing"
    );
}

#[test]
fn non_melee_unit_does_not_duck_through_field() {
    let mut s0 = snap(vec![unit(5, 300.0, 8.63)]); // Archer (ranged)
    s0.motion = vec![SnapMotion {
        flinch_at: 0.0,
        time: 0.0,
        ..SnapMotion::default()
    }];
    let mut s1 = snap(vec![unit(5, 300.0, 8.63)]);
    s1.motion = vec![SnapMotion {
        flinch_at: 0.5,
        time: 0.8,
        ..SnapMotion::default()
    }];
    assert_eq!(
        all_points(&render(&s0)),
        all_points(&render(&s1)),
        "ranged unit changed"
    );
}

#[test]
fn expired_duck_draws_identically() {
    let mut s0 = snap(vec![unit(11, 300.0, 8.63)]);
    s0.motion = vec![SnapMotion {
        flinch_at: 0.0,
        time: 0.0,
        ..SnapMotion::default()
    }];
    let mut s1 = snap(vec![unit(11, 300.0, 8.63)]);
    s1.motion = vec![SnapMotion {
        flinch_at: 0.5,
        time: 1.11,
        ..SnapMotion::default()
    }];
    assert_eq!(
        all_points(&render(&s0)),
        all_points(&render(&s1)),
        "expired duck changed"
    );
}
