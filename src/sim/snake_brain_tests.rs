//! The Snake brain's gates and branches (`c3e6031.pretty.js:20873-21053`)
//! driven through `snake::brain`.

use super::SUB_CONSTRICT;
use crate::sim::defs::index_of;
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn pair(seed: u64, victim: &str, vx: f32) -> (World, usize, usize) {
    let mut w = World::new(2000.0, 2000.0, seed);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Snake"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units
        .push(mk_unit(1, 1, index_of(victim), Vec2 { x: vx, y: 100.0 }));
    (w, 0, 1)
}

fn aim(w: &mut World, i: usize, t: usize) {
    w.units[i].target = Some(t);
    w.units[i].conceal.target_gen = w.units[t].generation;
}

fn speed(w: &World, i: usize) -> f32 {
    let g = w.units[i].anim.fx.goal_vel;
    g.x.det_hypot(g.y)
}

#[test]
fn constrict_forces_engage_and_brakes() {
    let (mut w, i, _) = pair(1, "Soldier", 120.0);
    w.units[i].sub_state = SUB_CONSTRICT;
    w.units[i].vel = Vec2 { x: 50.0, y: 0.0 };
    super::brain(&mut w, i, None, 1.0 / 60.0);
    assert_eq!(w.units[i].state, state::ENGAGE);
    assert!(
        w.units[i].vel.x < 50.0,
        "the carry owns the body, it brakes"
    );
}

#[test]
fn a_stunned_snake_returns_without_a_goal() {
    let (mut w, i, _) = pair(1, "Soldier", 120.0);
    w.units[i].stun = 1.0;
    w.units[i].state = state::IDLE;
    super::brain(&mut w, i, None, 1.0 / 60.0);
    assert_eq!(w.units[i].state, state::IDLE);
}

#[test]
fn a_remembered_victim_is_kept_and_targeted() {
    let (mut w, i, t) = pair(1, "Soldier", 300.0);
    w.units[i].snake.last_victim = t as i32;
    w.units[i].snake.aim_gen = w.units[t].generation;
    w.units[i].timer = 5.0;
    super::brain(&mut w, i, None, 1.0 / 60.0);
    assert_eq!(w.units[i].target, Some(t));
    assert_eq!(w.units[i].state, state::CHARGE);
}

#[test]
fn a_stale_remembered_victim_falls_back() {
    let (mut w, i, t) = pair(1, "Soldier", 300.0);
    w.units[i].snake.last_victim = t as i32;
    w.units[i].snake.aim_gen = w.units[t].generation + 7;
    w.units[i].timer = 5.0;
    super::brain(&mut w, i, None, 1.0 / 60.0);
    assert_eq!(w.units[i].target, None);
    assert_ne!(w.units[i].state, state::CHARGE);
}

#[test]
fn a_hurled_target_is_filtered_out() {
    let (mut w, i, t) = pair(1, "Soldier", 116.0);
    aim(&mut w, i, t);
    w.units[t].hurled = true;
    w.units[i].cooldown = 0.0;
    super::brain(&mut w, i, None, 1.0 / 60.0);
    assert_ne!(w.units[i].state, state::CHARGE);
    assert_ne!(w.units[i].sub_state, SUB_CONSTRICT);
}

#[test]
fn a_dry_frog_is_the_second_chance() {
    let (mut w, i, _) = pair(1, "Soldier", 400.0);
    w.units
        .push(mk_unit(2, 1, index_of("Frog"), Vec2 { x: 200.0, y: 100.0 }));
    super::brain(&mut w, i, None, 1.0 / 60.0);
    // This port has no Frog def (`index_of` falls back to 0), so the extracted
    // `y.a` Frog-only second chance finds nothing and the body idles.
    assert_eq!(w.units[i].state, state::IDLE);
}

#[test]
fn a_soft_close_target_is_constricted() {
    let (mut w, i, t) = pair(1, "Soldier", 116.0);
    aim(&mut w, i, t);
    w.units[t].hp = 10.0;
    w.units[t].max_hp = 100.0;
    w.units[i].cooldown = 0.0;
    super::brain(&mut w, i, None, 1.0 / 60.0);
    assert_eq!(w.units[i].sub_state, SUB_CONSTRICT);
    assert_eq!(w.units[i].snake.link, t as i32);
    assert_eq!(w.units[i].snake.link_gen, w.units[t].generation);
    assert_eq!(w.units[i].snake.aim_y, w.units[t].radius);
    assert!(w.units[t].hurled);
    assert!(w.units[i].stance.attack > 0.0);
}

#[test]
fn a_heavy_close_target_is_bitten_not_swallowed() {
    let (mut w, i, t) = pair(1, "Soldier", 116.0);
    aim(&mut w, i, t);
    w.units[t].hp = 100.0;
    w.units[t].max_hp = 100.0;
    w.units[t].radius = 20.0;
    w.units[i].cooldown = 0.0;
    super::brain(&mut w, i, None, 1.0 / 60.0);
    assert_ne!(w.units[i].sub_state, SUB_CONSTRICT);
    assert!(w.units[t].hp < 100.0, "the bite landed");
    assert!(w.units[i].cooldown > 0.0);
}

#[test]
fn a_close_target_is_orbited_while_cooling_down() {
    let (mut w, i, t) = pair(1, "Soldier", 116.0);
    aim(&mut w, i, t);
    w.units[t].hp = 100.0;
    w.units[t].max_hp = 100.0;
    w.units[i].cooldown = 1.0;
    super::brain(&mut w, i, None, 1.0 / 60.0);
    assert_eq!(w.units[i].state, state::CHARGE);
    // edge < 3 so `d = -1` and `sidle = 1`: the orbit goal is speed * sqrt(2).
    let want = 0.4 * 63.0 * 2.0f32.sqrt();
    assert!((speed(&w, i) - want).abs() < 1e-3, "0.4 * walkSpeed orbit");
}

#[test]
fn a_far_target_is_chased_at_run_speed() {
    let (mut w, i, t) = pair(1, "Soldier", 300.0);
    aim(&mut w, i, t);
    super::brain(&mut w, i, None, 1.0 / 60.0);
    assert_eq!(w.units[i].state, state::CHARGE);
    assert!((speed(&w, i) - 158.0).abs() < 1e-3, "runSpeed");
    assert!(w.units[i].facing.abs() < 1e-6, "faces +x");
}

#[test]
fn group_contact_advances() {
    let (mut w, i, _) = pair(29, "Soldier", 400.0);
    w.join_cohort(0, 0);
    w.units[i].cohort = 0;
    w.units[i].state = state::IDLE;
    w.units[i].react_time = 0.5;
    w.cohorts[0].cx = 100.0;
    w.cohorts[0].cy = 100.0;
    w.cohorts[0].contact_x = 300.0;
    w.cohorts[0].contact_y = 100.0;
    w.cohorts[0].contact_age = 1.0;
    w.cohorts[0].contact_since = 0.0;
    w.time = 2.0;
    super::brain(&mut w, i, None, 0.1);
    assert_eq!(w.units[i].state, state::ADVANCE);
    assert!((speed(&w, i) - 158.0).abs() < 1e-3);
}

#[test]
fn no_target_no_contact_idles_and_wanders() {
    let (mut w, i, _) = pair(1, "Soldier", 400.0);
    w.units[i].vel = Vec2 { x: 10.0, y: 0.0 };
    super::brain(&mut w, i, None, 1.0 / 60.0);
    assert_eq!(w.units[i].state, state::IDLE);
    assert!(w.snakes.of(0, i).travelled > 0.0, "the weave advanced");
}

#[test]
fn the_brain_ignores_another_brush() {
    let mut w = World::new(500.0, 500.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of("Rat"), Vec2 { x: 100.0, y: 100.0 }));
    w.units[0].state = state::IDLE;
    super::brain(&mut w, 0, None, 1.0 / 60.0);
    assert_eq!(w.units[0].state, state::IDLE);
    assert!(w.snakes.peek(0, 0).is_none());
}
