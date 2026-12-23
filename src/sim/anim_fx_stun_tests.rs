//! `wt` hysteresis, AntHill zero and stun velocity tilt.

use crate::sim::anim::fx::{Env, step_unit};
use crate::sim::defs::index_of;
use crate::sim::world::{Unit, mk_unit};
use crate::types::Vec2;

fn unit(name: &str) -> Unit {
    mk_unit(0, 0, index_of(name), Vec2::default())
}

fn one(u: &mut Unit, dt: f32) {
    step_unit(u, dt, Env::default());
}

#[test]
fn wt_has_the_0_2_hysteresis_and_flip_kick() {
    let mut u = unit("Soldier");
    u.facing = 0.0;
    one(&mut u, 1.0 / 60.0);
    assert_eq!(u.anim.fx.wt, 1.0);
    // cos(1.4) and cos(-1.4) lie inside (-0.2, 0.2): the previous sign holds.
    for (look, want) in [(1.4f32, 1.0f32), (-1.4, 1.0), (-2.0, -1.0), (1.2, 1.0)] {
        u.facing = look;
        u.anim.fx.look = look;
        u.vel = Vec2::default();
        let before = u.anim.fx.wt;
        let sway_v = u.anim.sway_v;
        one(&mut u, 0.0);
        if before != want {
            let want_v = sway_v + 5.0 * want;
            assert!(
                (u.anim.sway_v - want_v).abs() < 1e-5,
                "flip kick {} want {want_v}",
                u.anim.sway_v
            );
        }
        assert_eq!(u.anim.fx.wt, want, "at look {look}");
    }
}

#[test]
fn ant_hill_forces_wt_one_and_zeroes_terms() {
    let mut u = unit("AntHill");
    u.facing = std::f32::consts::PI;
    one(&mut u, 1.0 / 60.0);
    assert_eq!(u.anim.fx.wt, 1.0, "AntHill must face right");
    assert_eq!(u.anim.fx.lean, 0.0, "AntHill Jt is zeroed");
    let mut tilted = unit("AntHill");
    tilted.stun = 1.5;
    tilted.vel = Vec2 { x: 250.0, y: 0.0 };
    tilted.anim.walk_phase = 0.7;
    tilted.anim.stride_size = 1.0;
    one(&mut tilted, 0.0);
    assert_eq!(tilted.anim.fx.lean, 0.0, "AntHill lean not zeroed");
}

#[test]
fn stun_velocity_tilt_clamps_at_0_45_and_needs_stun() {
    let tilt = |stun: f32, vx: f32, facing: f32| {
        let mut u = unit("Soldier");
        u.facing = facing;
        u.stun = stun;
        u.vel = Vec2 { x: vx, y: 0.0 };
        one(&mut u, 0.0);
        u.anim.fx.lean
    };
    assert_eq!(tilt(0.0, 300.0, 0.0), 0.0, "unstunned unit tilted");
    let want = (300.0f32 / 300.0).clamp(-0.45, 0.45);
    assert!((tilt(1.0, 300.0, 0.0) - want).abs() < 1e-6);
    let want = (100.0f32 / 300.0).clamp(-0.45, 0.45);
    assert!((tilt(1.0, 100.0, 0.0) - want).abs() < 1e-6);
    assert!((tilt(1.0, 100.0, std::f32::consts::PI) - want).abs() < 1e-6);
    assert!((tilt(1.0, -100.0, 0.0) + want).abs() < 1e-6);
}
