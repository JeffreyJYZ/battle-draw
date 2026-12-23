//! The Rat's post-brain modifiers through the production `step` path: the idle
//! pause hold/start and the goal wobble (`c3e6031.pretty.js:14079-14116`).

use super::PAUSE_SUB;
use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::step::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

fn spawn(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

fn rat(w: &mut World, x: f32, y: f32) -> usize {
    let i = spawn(w, "Rat", 0, x, y);
    w.units[i].react_time = 0.0;
    i
}

#[test]
fn the_idle_pause_holds_a_zero_goal_until_its_timer() {
    let mut w = World::new(800.0, 800.0, 3);
    let i = rat(&mut w, 300.0, 300.0);
    w.units[i].state = state::IDLE;
    w.units[i].sub_state = PAUSE_SUB;
    w.units[i].timer = 5.0;
    w.time = 1.0;
    step(&mut w, i, None, None, DT);
    assert_eq!(w.units[i].sub_state, PAUSE_SUB, "still holding");
    assert_eq!(w.units[i].anim.fx.goal_vel, Vec2 { x: 0.0, y: 0.0 });
    // Time past the timer clears it.
    w.time = 6.0;
    step(&mut w, i, None, None, DT);
    assert_ne!(w.units[i].sub_state, PAUSE_SUB);
}

#[test]
fn the_idle_pause_starts_on_its_rare_roll() {
    let mut started = false;
    for seed in 0..4000u64 {
        let mut w = World::new(800.0, 800.0, seed);
        let i = rat(&mut w, 300.0, 300.0);
        w.units[i].state = state::IDLE;
        w.units[i].threat = 0.0;
        step(&mut w, i, None, None, DT);
        if w.units[i].sub_state == PAUSE_SUB {
            started = true;
            assert!(w.units[i].timer > w.time, "seed {seed}: timer armed");
            break;
        }
    }
    assert!(started, "0.005 roll never fired in 4000 seeds");
}

#[test]
fn the_wobble_rotates_the_goal_by_the_gap_scaled_sine() {
    let mut w = World::new(800.0, 800.0, 7);
    let i = rat(&mut w, 300.0, 300.0);
    let e = spawn(&mut w, "Rat", 1, 400.0, 300.0);
    w.time = 0.15625; // 1.6*time*TAU = PI/2, so the sine is 1.
    step(&mut w, i, Some(e), None, DT);
    let gap = 100.0 - w.units[i].radius - w.units[e].radius;
    let a = 0.3 * (gap / 40.0).min(1.0);
    let g = w.units[i].anim.fx.goal_vel;
    assert!((g.x - 120.0 * a.cos()).abs() < 1e-3, "{g:?}");
    assert!((g.y - 120.0 * a.sin()).abs() < 1e-3, "{g:?}");
}
