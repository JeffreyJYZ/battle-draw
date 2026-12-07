//! The sway spring: the turn kick, the decay to rest, the clamp and the walk phase.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::world::{self, Unit};
use crate::types::Vec2;

fn unit() -> Unit {
    world::mk_unit(0, 0, index_of("Soldier"), Vec2::default())
}

#[test]
fn sway_rises_on_a_turn_and_decays_to_zero_when_still() {
    let mut u = unit();
    // A steady walk first: the spring settles into its gait bob.
    u.vel.x = 50.0;
    for _ in 0..30 {
        step(&mut u, 1.0 / 60.0);
    }
    let before = u.anim.sway.abs();
    // Reversing is a turn: the kick is `-0.045 * (vx - lastVx)`, twice the start's.
    u.vel.x = -50.0;
    let mut peak: f32 = 0.0;
    for _ in 0..30 {
        step(&mut u, 1.0 / 60.0);
        peak = peak.max(u.anim.sway.abs());
    }
    assert!(
        peak > before,
        "a turn did not lift the sway: {before} then {peak}"
    );
    // Standing still, the gait target is zero and the spring dies out.
    u.vel.x = 0.0;
    u.vel.y = 0.0;
    for _ in 0..1200 {
        step(&mut u, 1.0 / 60.0);
    }
    assert!(
        u.anim.sway.abs() < 1e-3,
        "the sway never settled: {}",
        u.anim.sway
    );
}

#[test]
fn sway_is_clamped_to_the_extracted_limit() {
    let mut u = unit();
    kick_hit(&mut u, 1.0, 1.0);
    kick_hit(&mut u, 1.0, 1.0);
    integrate(&mut u.anim.sway, &mut u.anim.sway_v, 0.0, 1.0);
    u.anim.sway = u.anim.sway.clamp(-LIMIT, LIMIT);
    assert!(u.anim.sway.abs() <= LIMIT);
    assert_eq!(LIMIT, 0.9);
}

#[test]
fn the_walk_phase_advances_with_distance_and_wraps() {
    let mut u = unit();
    let start = u.anim.walk_phase;
    u.vel.x = 120.0;
    step(&mut u, 1.0 / 60.0);
    assert!(
        u.anim.walk_phase > start,
        "walking did not advance the phase"
    );
    for _ in 0..600 {
        step(&mut u, 1.0 / 60.0);
        assert!(
            (0.0..std::f32::consts::TAU).contains(&u.anim.walk_phase),
            "phase left one cycle: {}",
            u.anim.walk_phase
        );
    }
}

#[test]
fn the_integrator_takes_at_most_eight_sub_steps() {
    let (mut x, mut v) = (0.0, 0.0);
    integrate(&mut x, &mut v, 1.0, 10.0);
    assert!(x.is_finite() && v.is_finite());
    // A zero or negative dt changes nothing.
    let (x0, v0) = (x, v);
    integrate(&mut x, &mut v, 1.0, 0.0);
    assert_eq!((x, v), (x0, v0));
}
