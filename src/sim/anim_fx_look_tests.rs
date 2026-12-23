//! Look spring, aim clamp and gait lean: exact bundle values.

use crate::sim::anim::fx::{Env, step_unit};
use crate::sim::defs::index_of;
use crate::sim::snapshot::Snapshot;
use crate::sim::world::{Unit, World, mk_unit};
use crate::types::Vec2;

fn unit(name: &str) -> Unit {
    mk_unit(0, 0, index_of(name), Vec2::default())
}

fn one(u: &mut Unit, dt: f32) {
    step_unit(u, dt, Env::default());
}

#[test]
fn look_spring_steps_with_260_26_and_reaches_the_facing() {
    let mut u = unit("Soldier");
    u.facing = 0.0;
    one(&mut u, 1.0 / 60.0);
    assert_eq!(u.anim.fx.look, 0.0, "the first look initialises at facing");
    // Turn to 0.9 rad: `Ge` with k=260, d=26 over the bundle's two substeps
    // (`:26007-26015`), target look + angle_diff(look, vt) = 0.9.
    let dt = 1.0 / 60.0;
    u.facing = 0.9;
    one(&mut u, dt);
    let c = dt / 2.0;
    let mut x = 0.0f32;
    let mut v = 0.0f32;
    for _ in 0..2 {
        v += (260.0 * (0.9 - x) - 26.0 * v) * c;
        x += v * c;
    }
    assert!(
        (u.anim.fx.look - x).abs() < 1e-5,
        "look {} want {x}",
        u.anim.fx.look
    );
    assert!((u.anim.fx.look_v - v).abs() < 1e-4, "look_v wrong");
    for _ in 0..600 {
        one(&mut u, dt);
    }
    assert!((u.anim.fx.look - 0.9).abs() < 1e-4, "look never settled");
    assert_eq!(u.anim.fx.wt, 1.0, "positive x facing is right");
    assert!((u.anim.fx.aim - 0.9).abs() < 1e-4, "aim is not kt");
}

#[test]
fn look_wraps_across_pi_and_clamps_aim_to_1_1() {
    let mut u = unit("Soldier");
    u.facing = std::f32::consts::PI - 0.1;
    one(&mut u, 1.0 / 60.0);
    assert!(
        (u.anim.fx.aim - 0.1).abs() < 1e-4,
        "left aim {}",
        u.anim.fx.aim
    );
    assert_eq!(u.anim.fx.wt, -1.0);
    // Clamp +-1.1 (`:26024-26028`).
    let mut down = unit("Soldier");
    down.facing = std::f32::consts::FRAC_PI_2;
    one(&mut down, 0.0);
    assert_eq!(down.anim.fx.aim, 1.1, "aim did not clamp at 1.1");
    let mut left = unit("Soldier");
    left.facing = -std::f32::consts::FRAC_PI_2;
    one(&mut left, 0.0);
    assert_eq!(left.anim.fx.aim, -1.1, "aim did not clamp at -1.1");
}

#[test]
fn gait_lean_is_the_bundles_formula_with_wt_and_heavy() {
    let phase = 0.7f32;
    let want = |stride: f32, xt: f32, wt: f32| {
        (phase.sin() * (0.07 + 0.09 * xt) * stride + (0.05f32 * stride).min(0.12) + 0.08 * xt) * wt
    };
    let mut light = unit("Soldier");
    light.facing = 0.0;
    light.anim.walk_phase = phase;
    light.anim.stride_size = 0.8;
    one(&mut light, 0.0);
    let w = want(0.8, 0.0, 1.0);
    assert!(
        (light.anim.fx.lean - w).abs() < 1e-6,
        "light {}",
        light.anim.fx.lean
    );
    let mut giant = unit("Giant");
    giant.facing = 0.0;
    giant.anim.walk_phase = phase;
    giant.anim.stride_size = 1.2;
    one(&mut giant, 0.0);
    let w = want(1.2, 1.2f32.min(1.0), 1.0);
    assert!(
        (giant.anim.fx.lean - w).abs() < 1e-6,
        "giant {}",
        giant.anim.fx.lean
    );
    let mut left = unit("Soldier");
    left.facing = std::f32::consts::PI;
    left.anim.walk_phase = phase;
    left.anim.stride_size = 0.8;
    one(&mut left, 0.0);
    let w = want(0.8, 0.0, -1.0);
    assert!(
        (left.anim.fx.lean - w).abs() < 1e-6,
        "left {}",
        left.anim.fx.lean
    );
    // Dragon also declares gait.heavy 1 (`:1504`); a Boar does not.
    let mut dragon = unit("Dragon");
    dragon.facing = 0.0;
    dragon.anim.walk_phase = phase;
    dragon.anim.stride_size = 0.5;
    one(&mut dragon, 0.0);
    assert!((dragon.anim.fx.lean - want(0.5, 0.5, 1.0)).abs() < 1e-6);
    let mut boar = unit("Boar");
    boar.facing = 0.0;
    boar.anim.walk_phase = phase;
    boar.anim.stride_size = 0.5;
    one(&mut boar, 0.0);
    assert!((boar.anim.fx.lean - want(0.5, 0.0, 1.0)).abs() < 1e-6);
}

#[test]
fn snapshot_aim_is_the_look_spring_and_snake_leans_zero() {
    let mut w = World::new(200.0, 200.0, 1);
    let mut u = unit("Soldier");
    u.facing = 0.5;
    w.units.push(u);
    step_unit(&mut w.units[0], 1.0 / 60.0, Env::default());
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert_eq!(s.motion[0].aim, w.units[0].anim.fx.aim, "aim not spring");
    w.units[0].anim.fx.lean = 0.4;
    s.rebuild(&w);
    assert_eq!(s.motion[0].lean, 0.4, "lean not published");
    // A Snake takes writeSnake and skips the general Jt block (`:25988`).
    let mut snake = unit("Snake");
    snake.anim.fx.lean = 0.4;
    w.units[0] = snake;
    s.rebuild(&w);
    assert_eq!(s.motion[0].lean, 0.0, "Snake took the general lean");
}
