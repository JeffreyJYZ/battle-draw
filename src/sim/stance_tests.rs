//! Stance: the prone ramp, the tree perch and the attack pose, each driven by sim state.
//!
//! The ramp and pose assertions live in `stance_tests_pose.rs`; the fixtures are shared.

use super::tick;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::World;
use crate::types::Vec2;

#[path = "stance_tests_fixtures.rs"]
#[allow(dead_code)] // shared fixtures: each includer uses only its subset
mod fixtures;
use fixtures::{AT, duel, index, run, tree};

#[test]
fn a_sniper_with_room_goes_prone_and_a_moving_one_stands() {
    // 400 px from its target: past the 300 px enter gate and the 260 px keep gate.
    let (mut w, me, them) = duel(index("Sniper"), 400.0);
    run(&mut w, me, Some(them), 120, 1.0 / 60.0, false);
    assert_eq!(
        w.units[me].stance.prone, 1.0,
        "a sniper with room and a standing target must lie down"
    );
    // Extracted `:20707`: a goal appearing stands it up, which a moving body is.
    w.units[me].vel = Vec2 { x: 40.0, y: 0.0 };
    run(&mut w, me, Some(them), 60, 1.0 / 60.0, true);
    assert_eq!(w.units[me].stance.prone, 0.0, "moving must stand it up");
    assert!(!w.units[me].stance.prone_want);
}

#[test]
fn a_close_target_keeps_a_sniper_on_its_feet() {
    // Inside the 300 px enter gate and the 260 px keep gate: never lies down.
    let (mut w, me, them) = duel(index("Sniper"), 120.0);
    run(&mut w, me, Some(them), 300, 1.0 / 60.0, false);
    assert_eq!(w.units[me].stance.prone, 0.0);
}

#[test]
fn prone_costs_time_in_both_directions() {
    // The ramp is 0.7 s down and 0.55 s up (`:20720-20721`), not a jump.
    let (mut w, me, them) = duel(index("Sniper"), 400.0);
    // Arm it directly so the roll's timing does not decide the assertion.
    w.units[me].stance.prone_want = true;
    run(&mut w, me, Some(them), 1, 1.0 / 60.0, false);
    assert!(
        w.units[me].stance.prone > 0.0 && w.units[me].stance.prone < 1.0,
        "one tick must not be flat on the ground"
    );
    run(&mut w, me, Some(them), 60, 1.0 / 60.0, false);
    assert_eq!(w.units[me].stance.prone, 1.0);
}

#[test]
fn wet_ground_undoes_the_prone_wish() {
    let (mut w, me, them) = duel(index("Sniper"), 400.0);
    w.units[me].stance.prone_want = true;
    w.terrains
        .push(crate::sim::world::mk_terrain(TerrainKind::Water, AT, 40.0));
    run(&mut w, me, Some(them), 1, 1.0 / 60.0, false);
    assert!(
        !w.units[me].stance.prone_want,
        "extracted `:20717`: wet ground is no place to lie"
    );
}

#[test]
fn an_ape_takes_a_tree_and_hangs_then_rests_on_the_ground() {
    let (mut w, me, them) = duel(index("Ape"), 400.0);
    let ti = tree(
        &mut w,
        Vec2 {
            x: AT.x + 20.0,
            y: AT.y,
        },
    );
    // The scan is gated to a cadence; give it several periods.
    run(&mut w, me, Some(them), 90, 1.0 / 60.0, false);
    assert_eq!(
        w.units[me].stance.perch,
        ti as u32 + 1,
        "the nearest live tree must be taken"
    );
    run(&mut w, me, Some(them), 120, 1.0 / 60.0, false);
    assert_eq!(w.units[me].stance.climb, 1.0, "it must reach the canopy");
    // Extracted `:17828`: a target inside 110 px pulls it back down.
    w.units[them].pos = Vec2 {
        x: AT.x + 40.0,
        y: AT.y,
    };
    run(&mut w, me, Some(them), 2, 1.0 / 60.0, false);
    assert_eq!(w.units[me].stance.perch, 0, "a close target ends the perch");
    run(&mut w, me, Some(them), 120, 1.0 / 60.0, false);
    assert_eq!(w.units[me].stance.climb, 0.0, "it must come back down");
}

#[test]
fn a_dead_tree_is_never_climbed() {
    let (mut w, me, them) = duel(index("Ape"), 400.0);
    let ti = tree(
        &mut w,
        Vec2 {
            x: AT.x + 20.0,
            y: AT.y,
        },
    );
    w.terrains[ti].hp = 0.0;
    run(&mut w, me, Some(them), 120, 1.0 / 60.0, false);
    assert_eq!(w.units[me].stance.perch, 0);
}

#[test]
fn a_second_climber_cannot_take_a_held_tree() {
    let (mut w, me, them) = duel(index("Ape"), 400.0);
    let ti = tree(
        &mut w,
        Vec2 {
            x: AT.x + 20.0,
            y: AT.y,
        },
    );
    // Another live ape already holds this tree (`M`, `:20738`).
    let mut other = crate::sim::unit::mk_unit(
        9,
        0,
        index("Ape"),
        Vec2 {
            x: AT.x + 30.0,
            y: AT.y,
        },
    );
    other.stance.perch = ti as u32 + 1;
    w.units.push(other);
    run(&mut w, me, Some(them), 120, 1.0 / 60.0, false);
    assert_eq!(w.units[me].stance.perch, 0, "a held tree is not free");
}

#[test]
fn the_attack_pose_falls_over_the_units_own_time() {
    let mut w = World::new(400.0, 400.0, 1);
    let mut u = crate::sim::unit::mk_unit(0, 0, crate::sim::defs::index_of("Snake"), AT);
    u.stance.attack = 1.0;
    w.units.push(u);
    tick(&mut w, 0, None, 0.15);
    assert!(
        (w.units[0].stance.attack - 0.5).abs() < 1e-4,
        "half of the 0.3 s pose is half the ramp, got {}",
        w.units[0].stance.attack
    );
    tick(&mut w, 0, None, 0.2);
    assert_eq!(w.units[0].stance.attack, 0.0, "it must land on zero");
}
#[test]
fn a_giants_attack_pose_falls_over_six_tenths_not_three() {
    let mut w = World::new(400.0, 400.0, 1);
    let mut u = crate::sim::world::mk_unit(0, 0, index("Giant"), AT);
    u.stance.attack = 1.0;
    w.units.push(u);
    // Extracted `look.attack.time = 0.6` (`unit_giant.js:67`): half the pose is still
    // standing at 0.3 s, where the default 0.3 s ramp would already be zero.
    tick(&mut w, 0, None, 0.3);
    assert!(
        (w.units[0].stance.attack - 0.5).abs() < 1e-4,
        "half of the Giant's 0.6 s pose is not half: {}",
        w.units[0].stance.attack
    );
    tick(&mut w, 0, None, 0.15);
    assert!(
        w.units[0].stance.attack > 0.0,
        "0.45 s into a 0.6 s pose went to zero"
    );
    tick(&mut w, 0, None, 0.15);
    assert_eq!(
        w.units[0].stance.attack, 0.0,
        "the pose never landed on zero"
    );
}

#[test]
fn a_strike_arms_the_attack_pose() {
    // Extracted `u.attack[i] = 1` at the strike (`:356`, `11494`): the pose must start from a real
    // blow, then fall on its own.
    let (mut w, me, them) = duel(index("Zombie"), 20.0);
    w.units[them].pos = Vec2 {
        x: AT.x + 10.0,
        y: AT.y,
    };
    assert_eq!(w.units[me].stance.attack, 0.0);
    crate::sim::attack::attack(&mut w, me, Some(them));
    assert_eq!(w.units[me].stance.attack, 1.0, "a landed strike arms it");
    run(&mut w, me, Some(them), 10, 1.0 / 60.0, false);
    assert!(
        w.units[me].stance.attack < 1.0,
        "the pose must fall once it is armed"
    );
}

#[cfg(test)]
#[path = "stance_tests_pose.rs"]
mod pose_tests;
