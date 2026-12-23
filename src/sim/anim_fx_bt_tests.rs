//! Bt look tilt for Rat, Ant, SoldierAnt and Piranha.

use crate::sim::anim::fx::{Env, step_unit};
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::world::{Unit, mk_unit};
use crate::types::Vec2;

fn unit(name: &str) -> Unit {
    mk_unit(0, 0, index_of(name), Vec2::default())
}

fn one(u: &mut Unit, dt: f32, env: Env) {
    step_unit(u, dt, env);
}

#[test]
fn rat_bt_is_direct_while_ant_and_piranha_smooth_tilt() {
    let env = Env::default();
    let mut rat = unit("Rat");
    rat.facing = 0.4;
    rat.vel = Vec2 {
        x: UNIT_DEFS[rat.def].run_speed.unwrap() / 3.0,
        y: 0.0,
    };
    one(&mut rat, 1.0 / 60.0, env);
    assert!(
        (rat.anim.fx.lean - 0.4).abs() < 1e-5,
        "rat {}",
        rat.anim.fx.lean
    );

    let mut ant = unit("Ant");
    ant.facing = 0.4;
    ant.vel = Vec2 {
        x: UNIT_DEFS[ant.def].run_speed.unwrap() / 3.0,
        y: 0.0,
    };
    one(&mut ant, 1.0 / 60.0, env);
    let want = 0.4 * (8.0f32 / 60.0).min(1.0);
    assert!(
        (ant.anim.fx.lean - want).abs() < 1e-5,
        "ant {}",
        ant.anim.fx.lean
    );
    assert!((ant.anim.fx.tilt - want).abs() < 1e-6);

    let mut fish = unit("Piranha");
    fish.facing = 0.4;
    fish.vel = Vec2 {
        x: UNIT_DEFS[fish.def].run_speed.unwrap() / 3.0,
        y: 0.0,
    };
    one(&mut fish, 1.0 / 60.0, env);
    assert!((fish.anim.fx.lean - want).abs() < 1e-5);

    let mut soldier = unit("Soldier");
    soldier.facing = 0.4;
    soldier.vel = Vec2 { x: 200.0, y: 0.0 };
    one(&mut soldier, 1.0 / 60.0, env);
    assert_eq!(soldier.anim.fx.lean, 0.0, "Soldier has no Bt");
}

#[test]
fn bt_uses_pi_mirror_clamp_and_speed_ramp() {
    let env = Env::default();
    let run = UNIT_DEFS[index_of("Rat")].run_speed.unwrap();
    let mut left = unit("Rat");
    left.facing = std::f32::consts::PI - 0.3;
    left.vel = Vec2 {
        x: run / 3.0,
        y: 0.0,
    };
    one(&mut left, 1.0 / 60.0, env);
    assert_eq!(left.anim.fx.wt, -1.0);
    assert!(
        (left.anim.fx.lean + 0.3).abs() < 1e-5,
        "left Bt {} want -0.3",
        left.anim.fx.lean
    );
    // Hysteresis keeps wt=1 at look=1.77 (cos -0.198 > -0.2), so raw 1.77
    // clamps to 1.75 (`:26099`).
    let mut fast = unit("Rat");
    fast.facing = 0.0;
    one(&mut fast, 0.0, env);
    fast.facing = 1.77;
    fast.anim.fx.look = 1.77;
    fast.vel = Vec2 {
        x: run / 3.0,
        y: 0.0,
    };
    one(&mut fast, 0.0, env);
    assert_eq!(fast.anim.fx.wt, 1.0);
    assert!(
        (fast.anim.fx.lean - 1.75).abs() < 1e-5,
        "clamp {}",
        fast.anim.fx.lean
    );
    // Speed ramp e = min(1, speed / runSpeed * 3).
    let mut slow = unit("Rat");
    slow.facing = 0.4;
    slow.vel = Vec2 {
        x: run / 6.0,
        y: 0.0,
    };
    one(&mut slow, 0.0, env);
    assert!((slow.anim.fx.lean - 0.2).abs() < 1e-5, "speed ramp wrong");
}
