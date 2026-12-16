//! The pose mapping: what each unit's own state resolves to, and the sizes the pose ids promise.
//!
//! These pin the mapping, not the shapes: `src/visuals/tests/pose.rs` owns what a pose draws.

use super::*;
use crate::sim::defs::UNIT_DEFS;
use crate::sim::unit::mk_unit;
use crate::types::Vec2;

const AT: Vec2 = Vec2 { x: 100.0, y: 100.0 };

fn moving(brush: usize) -> Unit {
    let mut u = mk_unit(0, 0, brush, AT);
    u.vel = Vec2 { x: 40.0, y: 0.0 };
    u
}

#[test]
fn brush_ids_name_the_catalogue_order() {
    assert_eq!(UNIT_DEFS[BRUSH_ROMAN].name, "Roman");
    assert_eq!(UNIT_DEFS[BRUSH_SNAKE].name, "Snake");
    assert_eq!(UNIT_DEFS[BRUSH_ZOMBIE].name, "Zombie");
}

#[test]
fn a_still_unit_rests_and_a_moving_one_walks() {
    let still = mk_unit(0, 0, 0, AT);
    assert_eq!(pose_for(&still).0, POSE_REST);
    assert_eq!(pose_for(&moving(0)).0, POSE_WALK);
}

#[test]
fn a_zombie_draws_its_jaw_open_and_shut_in_a_bite() {
    let mut z = mk_unit(0, 0, BRUSH_ZOMBIE, AT);
    // At rest its jaw hangs open, which is the shader's default (`jaw` 1.0).
    assert_eq!(pose_for(&z).0, POSE_JAW_OPEN);
    // Mid-bite: the attack pose has just been armed, so `t` is 0.
    z.stance.attack = 1.0;
    assert_eq!(pose_for(&z).0, POSE_JAW_SHUT);
    // Past `ZOMBIE_HOLD` of the pose (`t > 0.4`, so `pose.y` under 0.6) the jaws hang open again.
    z.stance.attack = 0.5;
    assert_eq!(pose_for(&z).0, POSE_JAW_OPEN);
}

#[test]
fn a_snake_gapes_only_while_it_strikes() {
    let mut s = mk_unit(0, 0, BRUSH_SNAKE, AT);
    assert_eq!(pose_for(&s).0, POSE_REST);
    // Extracted `:22213`: agape while `pose.y` is up, shut once it falls under 0.02.
    s.stance.attack = 1.0;
    assert_eq!(pose_for(&s).0, POSE_AGAPE);
    s.stance.attack = 0.0;
    assert_eq!(pose_for(&s).0, POSE_REST, "the strike is over");
}

#[test]
fn a_roman_always_draws_its_own_look() {
    assert_eq!(pose_for(&mk_unit(0, 0, BRUSH_ROMAN, AT)).0, POSE_ROMAN);
    assert_eq!(pose_for(&moving(BRUSH_ROMAN)).0, POSE_ROMAN);
}

#[test]
fn prone_and_hang_need_real_state_not_a_caller() {
    // A sniper that has not been driven by the sim is standing, whatever the renderer can draw.
    let sniper = mk_unit(0, 0, BRUSH_SNIPER, AT);
    assert_eq!(pose_for(&sniper).0, POSE_REST);
    // So is an ape with no tree, and one holding a tree it has not started up.
    let ape = mk_unit(0, 0, BRUSH_APE, AT);
    assert_eq!(pose_for(&ape).0, POSE_REST);
    let mut perched = ape;
    perched.stance.perch = 1;
    assert_eq!(pose_for(&perched).0, POSE_REST, "perch alone is not a hang");
    perched.stance.climb = 0.01;
    assert_eq!(pose_for(&perched).0, POSE_HANG);
    // The Ape's hang is pose 5 and the Sniper's prone is pose 4 (`sim/pose.rs:91-92`). Pin the
    // ids, not just the symbolic names, so a swap cannot pass the behaviour assertions above.
    assert_eq!(POSE_HANG, 5, "the Ape's hang is not pose 5");
    assert_eq!(POSE_PRONE, 4, "the Sniper's prone is not pose 4");
    assert_eq!(
        pose_for(&perched).0,
        POSE_HANG,
        "the perched ape lost its hang"
    );
    // The sniper switches at the halfway ramp, where the shader's `smoothstep` is unambiguously
    // past its own curve's midpoint (`:2781`).
    let mut down = sniper;
    down.stance.prone = PRONE_AT - 0.01;
    assert_eq!(pose_for(&down).0, POSE_REST);
    down.stance.prone = PRONE_AT;
    assert_eq!(pose_for(&down).0, POSE_PRONE);
    assert_eq!(
        pose_for(&down).0,
        4,
        "the perched sniper did not draw pose 4"
    );
}

#[test]
fn a_brush_with_no_such_state_never_reports_either_pose() {
    for brush in [0usize, BRUSH_ROMAN, BRUSH_SNAKE, BRUSH_ZOMBIE] {
        let mut u = mk_unit(0, 0, brush, AT);
        u.stance.prone = 1.0;
        u.stance.perch = 1;
        u.stance.climb = 1.0;
        let pose = pose_for(&u).0;
        assert_ne!(pose, POSE_PRONE, "brush {brush} must not go prone");
        assert_ne!(pose, POSE_HANG, "brush {brush} must not hang");
    }
}

#[test]
fn every_pose_id_is_distinct_and_in_range() {
    let ids = [
        POSE_REST,
        POSE_WALK,
        POSE_JAW_OPEN,
        POSE_JAW_SHUT,
        POSE_PRONE,
        POSE_HANG,
        POSE_AGAPE,
        POSE_ROMAN,
    ];
    for (i, a) in ids.iter().enumerate() {
        for b in ids.iter().skip(i + 1) {
            assert_ne!(a, b, "two poses share an id");
        }
    }
    assert!(*ids.iter().max().unwrap() < u8::MAX);
}
