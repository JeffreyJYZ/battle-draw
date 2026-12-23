//! The Piranha's wet brain arms through the production `step` dispatch
//! (`c3e6031.pretty.js:5296-5434`): victim retention and the six-tick rescan,
//! the HP gate and nearest pick, Charge, Engage, the schooling wander, the
//! frozen-prey seek, the absent Flee arm and a non-Piranha control.

use super::init;
use crate::sim::defs::index_of;
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::step::step;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

fn spawn(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

fn pond(w: &mut World, at: Vec2, radius: f32) {
    w.terrains.push(mk_terrain(TerrainKind::Water, at, radius));
    w.rebuild_water();
}

fn setup(w: &mut World) {
    w.rebuild_grid();
    for i in 0..w.units.len() {
        init(w, i);
    }
}

fn tick(w: &mut World, i: usize) {
    w.units[i].react = 0.0;
    w.units[i].react_time = 0.0;
    step(w, i, None, None, DT);
}

#[test]
fn a_victim_is_kept_until_the_six_tick_rescan() {
    let mut w = World::new(1280.0, 720.0, 7);
    pond(&mut w, Vec2 { x: 650.0, y: 300.0 }, 600.0);
    let p = spawn(&mut w, "Piranha", 0, 300.0, 300.0);
    let s = spawn(&mut w, "Soldier", 1, 340.0, 300.0);
    setup(&mut w);
    w.tick = 0;
    tick(&mut w, p);
    assert_eq!(w.units[p].piranha.last_victim, s as i32);
    w.units[s].pos = Vec2 {
        x: 1000.0,
        y: 300.0,
    };
    w.rebuild_grid();
    w.tick = 1; // (1 + 0) % 6 != 0: no rescan
    tick(&mut w, p);
    assert_eq!(w.units[p].piranha.last_victim, s as i32);
    assert_eq!(w.units[p].state, state::CHARGE);
    w.tick = 6; // rescan
    tick(&mut w, p);
    assert_eq!(w.units[p].piranha.last_victim, -1);
    assert_eq!(w.units[p].state, state::ADVANCE);
}

#[test]
fn the_scan_picks_the_nearest_within_its_hp_gate() {
    let mut w = World::new(1280.0, 720.0, 9);
    pond(&mut w, Vec2 { x: 400.0, y: 300.0 }, 500.0);
    let p = spawn(&mut w, "Piranha", 0, 300.0, 300.0);
    let full = spawn(&mut w, "Soldier", 1, 500.0, 300.0); // 200 px, full HP
    let hurt = spawn(&mut w, "Soldier", 1, 520.0, 300.0); // 220 px, wounded
    w.units[hurt].hp = 0.5 * w.units[hurt].max_hp;
    setup(&mut w);
    w.tick = 0;
    tick(&mut w, p);
    assert_eq!(w.units[p].piranha.last_victim, hurt as i32);
    w.units[hurt].hp = w.units[hurt].max_hp;
    w.tick = 6;
    tick(&mut w, p);
    assert_eq!(
        w.units[p].piranha.last_victim, -1,
        "a full-HP body past 170 is out of reach; the nearer full one at 200 too"
    );
    let _ = full;
}

#[test]
fn a_far_victim_charges_at_run_speed_straight_at_it() {
    let mut w = World::new(1280.0, 720.0, 13);
    pond(&mut w, Vec2 { x: 640.0, y: 360.0 }, 500.0);
    let p = spawn(&mut w, "Piranha", 0, 300.0, 300.0);
    spawn(&mut w, "Soldier", 1, 420.0, 300.0);
    setup(&mut w);
    w.tick = 0;
    tick(&mut w, p);
    assert_eq!(w.units[p].state, state::CHARGE);
    assert!((w.units[p].anim.fx.goal_vel.x - 150.0).abs() < 1e-4);
    assert!(w.units[p].anim.fx.goal_vel.y.abs() < 1e-4);
}

#[test]
fn a_contact_victim_is_engaged_with_a_half_walk_goal() {
    let mut w = World::new(1280.0, 720.0, 17);
    pond(&mut w, Vec2 { x: 640.0, y: 360.0 }, 500.0);
    let p = spawn(&mut w, "Piranha", 0, 300.0, 300.0);
    spawn(&mut w, "Soldier", 1, 315.8, 300.0);
    setup(&mut w);
    w.units[p].cooldown = 100.0;
    w.tick = 0;
    tick(&mut w, p);
    assert_eq!(w.units[p].state, state::ENGAGE);
    assert!(w.units[p].facing.abs() < 1e-6);
    assert!((w.units[p].anim.fx.goal_vel.x - 30.0).abs() < 1e-4);
    assert!(w.units[p].anim.fx.goal_vel.y.abs() < 1e-4);
}

#[test]
fn no_target_wanders_with_the_schooling_heading_term() {
    let mut w = World::new(1280.0, 720.0, 19);
    pond(&mut w, Vec2 { x: 640.0, y: 360.0 }, 600.0);
    let p = spawn(&mut w, "Piranha", 0, 640.0, 360.0);
    setup(&mut w);
    let wander0 = w.units[p].wander;
    let heading = w.units[p].piranha.heading;
    let mut r = w.rng.clone();
    let s = r.signed();
    let wander = wander0 + 3.0 * s * DT;
    let (hx, hy) = (heading.det_cos(), heading.det_sin());
    let nx = hx + 0.35 * wander.det_cos();
    let ny = hy + 0.35 * wander.det_sin();
    let g = nx.det_hypot(ny);
    let speed = 60.0 * (1.0 + 0.25 * (0.7 * w.time + 1.7 * p as f32).det_sin());
    w.tick = 0;
    tick(&mut w, p);
    assert_eq!(w.units[p].state, state::ADVANCE);
    assert!((w.units[p].anim.fx.goal_vel.x - (nx / g) * speed).abs() < 1e-4);
    assert!((w.units[p].anim.fx.goal_vel.y - (ny / g) * speed).abs() < 1e-4);
}

#[test]
fn a_fleeing_piranha_still_runs_its_brain_and_leaves_flee() {
    let mut w = World::new(1280.0, 720.0, 23);
    pond(&mut w, Vec2 { x: 640.0, y: 360.0 }, 600.0);
    let p = spawn(&mut w, "Piranha", 0, 640.0, 360.0);
    setup(&mut w);
    w.units[p].state = state::FLEE;
    w.tick = 0;
    tick(&mut w, p);
    assert_ne!(
        w.units[p].state,
        state::FLEE,
        "the Piranha brain has no Flee arm"
    );
    assert_eq!(w.units[p].state, state::ADVANCE);
}

#[test]
fn with_ice_it_seeks_a_frozen_enemy_on_its_own_pond() {
    let mut w = World::new(1280.0, 720.0, 29);
    pond(&mut w, Vec2 { x: 640.0, y: 360.0 }, 400.0);
    let p = spawn(&mut w, "Piranha", 0, 640.0, 360.0);
    let s = spawn(&mut w, "Soldier", 1, 700.0, 360.0);
    w.terrains.push(mk_terrain(
        TerrainKind::Ice,
        Vec2 { x: 700.0, y: 360.0 },
        40.0,
    ));
    w.rebuild_water();
    setup(&mut w);
    w.tick = 0;
    let p0 = w.units[p].pos;
    tick(&mut w, p);
    assert_eq!(w.units[p].piranha.last_victim, s as i32);
    assert_eq!(w.units[p].state, state::ADVANCE);
    let a = (p0.y - w.units[s].pos.y).det_atan2(p0.x - w.units[s].pos.x) + 0.9;
    let nx = w.units[s].pos.x + 14.0 * a.det_cos() - p0.x;
    let ny = w.units[s].pos.y + 14.0 * a.det_sin() - p0.y;
    let g = nx.det_hypot(ny);
    assert!((w.units[p].anim.fx.goal_vel.x - (nx / g) * 78.0).abs() < 1e-3);
    assert!((w.units[p].anim.fx.goal_vel.y - (ny / g) * 78.0).abs() < 1e-3);
}

#[test]
fn a_non_piranha_keeps_the_generic_machine_and_its_fields() {
    let mut w = World::new(1280.0, 720.0, 31);
    let s = spawn(&mut w, "Soldier", 0, 300.0, 300.0);
    let p = spawn(&mut w, "Piranha", 1, 340.0, 300.0);
    setup(&mut w);
    let heading = w.units[p].piranha.heading;
    w.units[s].react = 0.0;
    w.units[s].react_target = Some(p);
    w.units[s].target = Some(p);
    w.units[s].conceal.target_gen = w.units[p].generation;
    step(&mut w, s, Some(p), None, DT);
    assert_eq!(w.units[s].state, state::ENGAGE);
    assert_eq!(w.units[p].piranha.last_victim, -1);
    assert_eq!(w.units[p].piranha.heading, heading);
}
