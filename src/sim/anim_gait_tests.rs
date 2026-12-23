//! Stride size and limp: the bundle's speed ramp and wound limp, not a binary gait.

use super::gait::{
    FLEE_STRIDE, STRIDE_DEAD, STRIDE_GAIN, STRIDE_MAX, UNDEAD_LIMP, limp_target, step as gait_step,
    stride_target,
};
use super::*;
use crate::sim::defs::index_of;
use crate::sim::world;
use crate::types::Vec2;

fn unit(name: &str) -> Unit {
    world::mk_unit(0, 0, index_of(name), Vec2::default())
}

fn settle(u: &mut Unit, speed: f32, ticks: usize) {
    u.vel.x = speed;
    for _ in 0..ticks {
        gait_step(u, 1.0 / 60.0);
    }
}

#[test]
fn a_standing_unit_has_no_stride_and_no_limp() {
    let mut u = unit("Soldier");
    settle(&mut u, 0.0, 60);
    assert_eq!(u.anim.stride_size, 0.0);
    assert_eq!(u.anim.limp, 0.0);
}

#[test]
fn stride_ramps_with_speed_instead_of_snapping() {
    let mut u = unit("Soldier");
    let walk = UNIT_DEFS[u.def].walk_speed.unwrap();
    // Half the ramp: (0.3 * walk + 8) px/s.
    settle(&mut u, STRIDE_GAIN * walk * 0.5 + STRIDE_DEAD, 90);
    assert!(
        (u.anim.stride_size - 0.5).abs() < 0.02,
        "half speed should be half a stride, got {}",
        u.anim.stride_size
    );
    let half = u.anim.stride_size;
    // A slower body is a smaller stride: the channel is continuous, not 0/1.
    settle(&mut u, STRIDE_GAIN * walk * 0.25 + STRIDE_DEAD, 90);
    assert!(
        u.anim.stride_size > 0.0 && u.anim.stride_size < half,
        "quarter speed {} is not between 0 and {half}",
        u.anim.stride_size
    );
}

#[test]
fn a_running_unit_saturates_at_one() {
    let mut u = unit("Soldier");
    let walk = UNIT_DEFS[u.def].walk_speed.unwrap();
    settle(&mut u, STRIDE_GAIN * walk + STRIDE_DEAD, 90);
    assert!(
        (u.anim.stride_size - 1.0).abs() < 0.02,
        "a full walk should be a full stride, got {}",
        u.anim.stride_size
    );
    assert!(stride_target(&u) <= STRIDE_MAX);
}

#[test]
fn fleeing_scales_the_stride_above_one() {
    let mut u = unit("Soldier");
    let walk = UNIT_DEFS[u.def].walk_speed.unwrap();
    settle(&mut u, STRIDE_GAIN * walk * 0.5 + STRIDE_DEAD, 90);
    let calm = u.anim.stride_size;
    u.state = crate::sim::state::FLEE;
    gait_step(&mut u, 1.0 / 60.0);
    assert!(
        (u.anim.stride_size - (calm * FLEE_STRIDE).min(STRIDE_MAX * FLEE_STRIDE)).abs() < 0.05,
        "flee should multiply the stride, got {} from {calm}",
        u.anim.stride_size
    );
}

#[test]
fn limp_follows_wounds_and_clamps() {
    let mut u = unit("Soldier");
    u.max_hp = 100.0;
    for (hp, want) in [(45.0, 0.0), (30.0, 0.5), (15.0, 1.0), (1.0, 1.0)] {
        u.hp = hp;
        assert!(
            (limp_target(&u) - want).abs() < 1e-5,
            "at {hp} hp limp is {}, want {want}",
            limp_target(&u)
        );
    }
}

#[test]
fn slip_and_stagger_raise_the_stride_target() {
    let mut u = unit("Soldier");
    u.stun = 1.0;
    u.anim.fx.slip = 0.5;
    assert!((stride_target(&u) - 0.45).abs() < 1e-6);
    u.anim.fx.slip = 0.0;
    u.anim.fx.stagger = 1.0;
    assert!((stride_target(&u) - 0.9).abs() < 1e-6);
}

#[test]
fn an_undead_body_may_carry_a_fixed_limp() {
    let mut u = unit("Zombie");
    u.hp = u.max_hp;
    let mut seen = [false; 2];
    for id in 0..20u32 {
        u.id = id;
        let limp = limp_target(&u);
        assert!(limp == 0.0 || limp == UNDEAD_LIMP);
        seen[usize::from(limp > 0.0)] = true;
    }
    assert!(seen[0] && seen[1], "the undead roll never varied");
}
