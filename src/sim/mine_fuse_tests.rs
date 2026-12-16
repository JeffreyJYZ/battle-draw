//! Fail-on-old contact and fuse tests for the 2026-12-16 Mine arming change
//! (`c3:20037`, `:20056-20087`). Every assertion uses the public entry points
//! that exist before the change, so the module compiles against the old tree
//! and fails there. Bundle literals, not new constants, keep it honest.

use super::mine_test_util::{CENTRE, body, mine, mine_at, sound_count};
use crate::sim::blasts::apply_mines;
use crate::sim::world::World;
use crate::types::Vec2;

#[test]
fn contact_arms_the_mine_instead_of_detonating_it() {
    let mut w = World::new(400.0, 400.0, 1);
    mine(&mut w, CENTRE);
    let i = body(&mut w, "Soldier", CENTRE);
    apply_mines(&mut w);
    assert!(
        mine_at(&w, CENTRE),
        "contact consumed the mine on that tick"
    );
    assert_eq!(
        w.units[i].hp, 1e6,
        "contact detonated the mine on that tick"
    );
    assert_eq!(sound_count(&w, "MineArm"), 1, "arming was not sounded once");
    assert_eq!(sound_count(&w, "Explosion"), 0, "a blast fired on contact");
}

#[test]
fn the_0_4_fuse_detonates_after_24_fuse_ticks_and_sounds_the_arm_once() {
    let mut w = World::new(400.0, 400.0, 1);
    mine(&mut w, CENTRE);
    let i = body(&mut w, "Soldier", CENTRE);
    apply_mines(&mut w); // tick 1 arms after the fuse pass
    for _ in 0..24 {
        apply_mines(&mut w);
    }
    assert!(!mine_at(&w, CENTRE), "the 0.4 s fuse never expired");
    assert!(w.units[i].hp < 1e6, "the expired mine did not blast");
    assert_eq!(
        sound_count(&w, "MineArm"),
        1,
        "the arm sounded more than once"
    );
    assert_eq!(
        sound_count(&w, "Explosion"),
        1,
        "the fuse did not blast once"
    );
}

#[test]
fn light_and_rising_bodies_cannot_press_a_plate() {
    let mut light = World::new(400.0, 400.0, 1);
    mine(&mut light, CENTRE);
    let rat = body(&mut light, "Rat", CENTRE); // mass 0.3 < 0.7
    for _ in 0..30 {
        apply_mines(&mut light);
    }
    assert!(mine_at(&light, CENTRE), "a Rat armed the mine");
    assert_eq!(light.units[rat].hp, 1e6, "a Rat detonated the mine");
    assert_eq!(sound_count(&light, "MineArm"), 0, "a Rat sounded MineArm");

    let mut rising = World::new(400.0, 400.0, 1);
    mine(&mut rising, CENTRE);
    let i = body(&mut rising, "Soldier", CENTRE);
    rising.units[i].vz = 1.0; // airborne while still at z = 0
    for _ in 0..30 {
        apply_mines(&mut rising);
    }
    assert!(mine_at(&rising, CENTRE), "a rising body armed the mine");
    assert_eq!(
        sound_count(&rising, "MineArm"),
        0,
        "a rising body sounded MineArm"
    );
}

#[test]
fn contact_reach_uses_the_body_radius_plus_the_4_px_pad() {
    let mut near = World::new(400.0, 400.0, 1);
    mine(&mut near, CENTRE);
    body(
        &mut near,
        "Soldier",
        Vec2 {
            x: CENTRE.x + 22.0,
            y: CENTRE.y,
        },
    );
    apply_mines(&mut near);
    assert!(mine_at(&near, CENTRE), "the near body detonated the mine");
    assert_eq!(
        sound_count(&near, "MineArm"),
        1,
        "8.63 + 13.45 px of reach did not arm the mine"
    );

    let mut far = World::new(400.0, 400.0, 1);
    mine(&mut far, CENTRE);
    body(
        &mut far,
        "Soldier",
        Vec2 {
            x: CENTRE.x + 23.0,
            y: CENTRE.y,
        },
    );
    apply_mines(&mut far);
    assert!(mine_at(&far, CENTRE), "the far body detonated the mine");
    assert_eq!(
        sound_count(&far, "MineArm"),
        0,
        "23 px of reach armed the mine"
    );
}
