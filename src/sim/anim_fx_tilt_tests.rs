//! Ice slip tilt and cough tilt, with their gates.

use crate::sim::anim::fx::{Env, cough_pulse, step_unit};
use crate::sim::defs::index_of;
use crate::sim::plague;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn unit(name: &str) -> crate::sim::world::Unit {
    mk_unit(0, 0, index_of(name), Vec2::default())
}

fn one(u: &mut crate::sim::world::Unit, dt: f32, env: Env) {
    step_unit(u, dt, env);
}

#[test]
fn slip_tilt_is_the_0_35_l_n_spring_and_gated_by_ice_and_brush() {
    let env = Env {
        time: 0.0,
        ice: true,
        plague: false,
    };
    let mut u = unit("Soldier");
    u.facing = 0.0;
    u.vel = Vec2 { x: 96.0, y: 0.0 };
    one(&mut u, 1.0 / 60.0, env);
    let slip = 8.0f32 / 60.0;
    let want = -0.35 * slip;
    assert!(
        (u.anim.fx.lean - want).abs() < 1e-5,
        "slip tilt {}",
        u.anim.fx.lean
    );
    // R is the 0.8*walkSpeed ramp: 48 px/s is half.
    let mut half = unit("Soldier");
    half.vel = Vec2 { x: 48.0, y: 0.0 };
    one(&mut half, 1.0 / 60.0, env);
    let want = 0.35 * -0.5 * (0.625 * 8.0 / 60.0);
    assert!((half.anim.fx.lean - want).abs() < 1e-5);
    // Off ice, the slip tilt is zero even with speed.
    let mut off = unit("Soldier");
    off.vel = Vec2 { x: 96.0, y: 0.0 };
    one(&mut off, 1.0 / 60.0, Env::default());
    assert_eq!(off.anim.fx.lean, 0.0);
    // Gates: prop, aquatic, hopper and iceGrip >= 0.5 do not slip.
    for name in [
        "AntHill", "Piranha", "Slime", "Giant", "Ape", "Dragon", "Cheetah",
    ] {
        let mut g = unit(name);
        g.vel = Vec2 { x: 96.0, y: 0.0 };
        one(&mut g, 1.0 / 60.0, env);
        assert_eq!(g.anim.fx.slip, 0.0, "{name} slipped on ice");
        assert_eq!(g.anim.fx.lean, 0.0, "{name} tilted on ice");
    }
    // Cavalry has iceGrip 0.05 (< 0.5), so it slips.
    let mut cav = unit("Cavalry");
    cav.vel = Vec2 { x: 96.0, y: 0.0 };
    one(&mut cav, 1.0 / 60.0, env);
    assert!(cav.anim.fx.slip > 0.0, "Cavalry did not slip");
}

#[test]
fn cough_pulse_and_tilt_match_the_bundle_curve() {
    assert_eq!(cough_pulse(0.05), 0.0);
    assert!((cough_pulse(0.08) - 0.976).abs() < 1e-5);
    assert!((cough_pulse(0.39) - 0.883).abs() < 1e-5);
    let env = Env {
        time: 1.0,
        ice: false,
        plague: true,
    };
    let mut u = unit("Soldier");
    u.facing = 0.0;
    u.cough_at = 0.9;
    one(&mut u, 0.0, env);
    let t = (1.0f32 - 0.9) / 0.8;
    let te = cough_pulse(t);
    let want = 0.12 * (std::f32::consts::PI * t).sin() + 0.32 * te;
    assert!(
        (u.anim.fx.lean - want).abs() < 1e-5,
        "cough {}",
        u.anim.fx.lean
    );
    // Gates: no plague onset, coughAt 0 and t >= 1 draw nothing.
    for (o, at, time) in [
        (Env::default(), 0.9, 1.0),
        (
            Env {
                plague: false,
                ..env
            },
            0.9,
            1.0,
        ),
        (env, 0.0, 1.0),
    ] {
        let mut g = unit("Soldier");
        g.cough_at = at;
        one(&mut g, 0.0, Env { time, ..o });
        assert_eq!(g.anim.fx.lean, 0.0);
    }
    let mut late = unit("Soldier");
    late.cough_at = 0.2;
    one(&mut late, 0.0, env);
    assert_eq!(late.anim.fx.lean, 0.0, "expired cough tilted");
    let mut left = unit("Soldier");
    left.facing = std::f32::consts::PI;
    left.cough_at = 0.9;
    one(&mut left, 0.0, env);
    assert!((left.anim.fx.lean + want).abs() < 1e-5, "left cough mirror");
}

#[test]
fn motion_apply_publishes_the_goal_velocity_for_slip() {
    let mut w = World::new(200.0, 200.0, 1);
    w.units.push(unit("Soldier"));
    w.units[0].vel = Vec2 { x: 96.0, y: 0.0 };
    crate::sim::motion::apply(&mut w, 0, Vec2 { x: 0.0, y: 0.0 }, 1.0 / 60.0);
    assert_eq!(w.units[0].anim.fx.goal_vel, Vec2 { x: 0.0, y: 0.0 });
    crate::sim::motion::apply(&mut w, 0, Vec2 { x: 40.0, y: -10.0 }, 1.0 / 60.0);
    assert_eq!(w.units[0].anim.fx.goal_vel, Vec2 { x: 40.0, y: -10.0 });
}

#[test]
fn cough_requires_plague_past_its_four_second_onset() {
    let mut w = World::new(100.0, 100.0, 1);
    let mut u = unit("Soldier");
    u.plague = 5.0;
    u.plague_at = 0.0;
    w.units.push(u);
    w.time = 3.9;
    assert!(!Env::of(&w, 0).plague, "onset fired before 4 s");
    w.time = 4.0;
    assert!(Env::of(&w, 0).plague, "onset missed at 4 s");
    assert!(plague::past_onset(&w, 0));
}
