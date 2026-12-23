//! Snake's `O(t,i,dt)` weave and its true-branch `Advance + O` call
//! (`c3e6031.pretty.js:20895-20902`, `:21038-21053`).

use super::{apply, goal, wander};
use crate::sim::defs::index_of;
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn snake(seed: u64) -> (World, usize) {
    let mut w = World::new(4000.0, 4000.0, seed);
    let mut u = mk_unit(0, 0, index_of("Snake"), Vec2 { x: 100.0, y: 100.0 });
    u.facing = 0.5;
    u.cohort = -1;
    w.units.push(u);
    (w, 0)
}

#[test]
fn snake_o_advances_travelled_rotates_velocity_and_goal_and_records_weave() {
    let (mut w, i) = snake(23);
    w.units[i].vel = Vec2 { x: 10.0, y: 0.0 };
    let dt = 1.0 / 60.0;
    let out = wander::snake_o(&mut w, i, dt, Vec2 { x: 0.0, y: 37.8 });
    let travelled = 10.0 * dt;
    let angle = 0.7 * ((travelled / (12.0 * 5.5)) * std::f32::consts::TAU).det_sin();
    let delta = angle.clamp(-0.7, 0.7);
    assert!((w.units[i].snake_travelled - travelled).abs() < 1e-6);
    assert!((w.units[i].snake_weave - angle).abs() < 1e-6);
    assert!((w.units[i].vel.x - 10.0 * delta.det_cos()).abs() < 1e-5);
    assert!((w.units[i].vel.y - 10.0 * delta.det_sin()).abs() < 1e-5);
    assert!((out.x + 37.8 * angle.det_sin()).abs() < 1e-4);
    assert!((out.y - 37.8 * angle.det_cos()).abs() < 1e-4);
}

#[test]
fn snake_o_clamps_the_velocity_delta_but_not_the_goal_rotation() {
    let (mut w, i) = snake(31);
    w.units[i].vel = Vec2 { x: 10.0, y: 0.0 };
    w.units[i].snake_weave = -0.7;
    w.units[i].snake_travelled = 16.3333;
    let dt = 1.0 / 60.0;
    let out = wander::snake_o(&mut w, i, dt, Vec2 { x: 0.0, y: 37.8 });
    let travelled = 16.3333 + 10.0 * dt;
    let angle = 0.7 * ((travelled / (12.0 * 5.5)) * std::f32::consts::TAU).det_sin();
    let raw = angle - (-0.7);
    assert!(raw.abs() > 0.7, "fixture did not cross the clamp: {raw}");
    let delta = raw.clamp(-0.7, 0.7);
    assert!((w.units[i].snake_weave - angle).abs() < 1e-6);
    assert!((w.units[i].vel.x - 10.0 * delta.det_cos()).abs() < 1e-5);
    assert!((w.units[i].vel.y - 10.0 * delta.det_sin()).abs() < 1e-5);
    assert!((out.x + 37.8 * angle.det_sin()).abs() < 1e-4);
    assert!((out.y - 37.8 * angle.det_cos()).abs() < 1e-4);
}

#[test]
fn snake_true_branch_uses_run_speed_and_applies_o() {
    let (mut w, i) = snake(29);
    w.join_cohort(0, 0);
    w.units[i].cohort = 0;
    w.units[i].state = state::IDLE;
    w.units[i].vel = Vec2 { x: 10.0, y: 0.0 };
    w.units[i].react_time = 0.5;
    w.cohorts[0].cx = 100.0;
    w.cohorts[0].cy = 100.0;
    w.cohorts[0].contact_x = 300.0;
    w.cohorts[0].contact_y = 100.0;
    w.cohorts[0].contact_age = 1.0;
    w.cohorts[0].contact_since = 0.0;
    w.time = 2.0;
    let g = goal(&w, i).expect("fresh contact goal");
    assert!(
        (g.x.det_hypot(g.y) - 158.0).abs() < 1e-4,
        "Snake uses runSpeed"
    );
    assert!(apply(&mut w, i, 0.1));
    assert_eq!(w.units[i].state, state::ADVANCE);
    assert!(w.units[i].snake_travelled > 0.0, "Snake O did not run");
    let gv = w.units[i].anim.fx.goal_vel;
    assert!((gv.x.det_hypot(gv.y) - 158.0).abs() < 1e-3);
}
