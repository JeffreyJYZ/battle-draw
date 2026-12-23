//! Hit stamps and the jolt/squash/sway springs.

use crate::sim::anim::fx::{Env, spring, step_unit};
use crate::sim::damage;
use crate::sim::defs::index_of;
use crate::sim::sway;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

fn unit(name: &str, x: f32) -> crate::sim::world::Unit {
    mk_unit(0, 0, index_of(name), Vec2 { x, y: 100.0 })
}

#[test]
fn damage_stamps_hit_pow_and_hit_dx_from_the_source() {
    let mut w = World::new(400.0, 400.0, 1);
    let attacker = unit("Soldier", 100.0);
    let target = unit("Soldier", 120.0);
    w.units.push(attacker);
    w.units.push(target);
    w.time = 1.5;
    damage::apply(&mut w, 1, 10.0, 0);
    let u = &w.units[1];
    assert!(
        (u.anim.fx.hit_pow - 0.25).abs() < 1e-6,
        "pow {}",
        u.anim.fx.hit_pow
    );
    assert_eq!(u.anim.fx.hit_dx, 1.0, "dx sign wrong");
    assert_eq!(u.hit_at, 1.5);
    // A 60-damage hit saturates hitPow at 1 (2.5 * 0.6 = 1.5 -> 1).
    let mut w2 = World::new(400.0, 400.0, 1);
    let a = unit("Soldier", 100.0);
    let t = unit("Soldier", 80.0);
    w2.units.push(a);
    w2.units.push(t);
    damage::apply(&mut w2, 1, 60.0, 0);
    assert_eq!(w2.units[1].anim.fx.hit_pow, 1.0);
    assert_eq!(w2.units[1].anim.fx.hit_dx, -1.0);
}

#[test]
fn hit_impulse_kicks_jolt_squash_sway_and_springs_decay() {
    let mut u = unit("Soldier", 200.0);
    step_unit(&mut u, DT, Env::default());
    u.vel = Vec2::default();
    u.hit_at = 2.0;
    u.anim.fx.hit_pow = 0.25;
    u.anim.fx.hit_dx = 1.0;
    step_unit(&mut u, DT, Env::default());
    // Impulse (`:26181-26183`): joltV = dx*pow*9 = 2.25, squashV = -1.5,
    // swayV kick = -dx*pow*13.5 = -3.375; then the 260/13 and 320/12 springs.
    let (j, jv) = {
        let (mut x, mut v) = (0.0, 2.25);
        spring(&mut x, &mut v, 0.0, 260.0, 13.0, DT);
        (x, v)
    };
    let (s, sv) = {
        let (mut x, mut v) = (0.0, -1.5);
        spring(&mut x, &mut v, 0.0, 320.0, 12.0, DT);
        (x, v)
    };
    assert!((u.anim.fx.jolt - j).abs() < 1e-6, "jolt {}", u.anim.fx.jolt);
    assert!((u.anim.fx.jolt_v - jv).abs() < 1e-5);
    assert!(
        (u.anim.fx.squash_a - s).abs() < 1e-6,
        "squash {}",
        u.anim.fx.squash_a
    );
    assert!((u.anim.fx.squash_v - sv).abs() < 1e-5);
    assert!((u.anim.fx.lean - j).abs() < 1e-6, "jolt missing from lean");
    // Sway receives the same impulse before its 90/6 spring and +-0.9 clamp.
    let (mut sx, mut sv0) = (0.0f32, -3.375f32);
    sway::integrate(&mut sx, &mut sv0, 0.0, DT);
    assert!((u.anim.sway - sx.clamp(-0.9, 0.9)).abs() < 1e-5);
    assert!((u.anim.sway_v - sv0).abs() < 1e-4);
    // Seen hit is stamped, so the next step continues the spring with no new kick.
    let (mut jx, mut jv2) = (j, jv);
    spring(&mut jx, &mut jv2, 0.0, 260.0, 13.0, DT);
    step_unit(&mut u, DT, Env::default());
    assert!((u.anim.fx.jolt - jx).abs() < 1e-6, "jolt retriggered");
    assert_eq!(u.anim.fx.seen_hit, 2.0);
    for _ in 0..120 {
        step_unit(&mut u, DT, Env::default());
    }
    assert!(
        u.anim.fx.jolt.abs() < 1e-3,
        "jolt never settled: {}",
        u.anim.fx.jolt
    );
}

#[test]
fn sway_targets_sin_2phase_stride_and_velocity_kick() {
    let mut u = unit("Soldier", 200.0);
    step_unit(&mut u, DT, Env::default());
    u.facing = 0.0;
    u.vel = Vec2 { x: 10.0, y: 0.0 };
    u.anim.walk_phase = std::f32::consts::FRAC_PI_4;
    u.anim.stride_size = 0.5;
    u.anim.last_vx = 0.0;
    step_unit(&mut u, 0.0, Env::default());
    let kick = -0.045 * 10.0;
    assert!(
        (u.anim.sway_v - kick).abs() < 1e-6,
        "kick {}",
        u.anim.sway_v
    );
    assert_eq!(u.anim.last_vx, 10.0);
    // One real tick springs toward sin(2*pi/4)*0.5*0.12 = 0.06.
    let (mut x, mut v) = (0.0f32, kick);
    let target = 0.06f32;
    let c = DT / 2.0;
    for _ in 0..2 {
        v += (90.0 * (target - x) - 6.0 * v) * c;
        x += v * c;
    }
    step_unit(&mut u, DT, Env::default());
    assert!(
        (u.anim.sway - x).abs() < 1e-5,
        "sway {} want {x}",
        u.anim.sway
    );
}
