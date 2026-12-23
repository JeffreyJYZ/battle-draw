//! Idle wander pins: module 510's exact RNG order, timers, neighbour filter,
//! per-brush speeds/dt, Zombie's heading wander and Snake's `O` weave.

use super::{fallback, wander};
use crate::sim::defs::index_of;
use crate::sim::fmath::Det;
use crate::sim::rng::Rng;
use crate::sim::state;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn unit_world(name: &str, seed: u64) -> (World, usize) {
    let mut w = World::new(4000.0, 4000.0, seed);
    let mut u = mk_unit(0, 0, index_of(name), Vec2 { x: 100.0, y: 100.0 });
    u.facing = 0.5;
    u.cohort = -1;
    w.units.push(u);
    (w, 0)
}

fn assert_next_rng(a: &mut Rng, b: &mut Rng) {
    assert_eq!(a.next_f32(), b.next_f32(), "RNG stream diverged");
}

#[test]
fn a_roam_start_without_neighbours_draws_range_then_signed_then_signed() {
    let (mut w, i) = unit_world("Dragon", 7);
    let dt = 0.1;
    let goal = wander::wander(&mut w, i, dt, 19.0, 120.0).expect("started roaming");
    let mut rng = Rng::new(7);
    let until = rng.range(1.0, 3.5);
    let angle = 0.5 + 1.3 * rng.signed();
    let angle = angle + rng.signed() * 1.5 * dt;
    assert!(w.units[i].roaming);
    assert!((w.units[i].roam_until - until).abs() < 1e-6);
    assert!((w.units[i].wander - angle).abs() < 1e-5);
    assert!((goal.x - angle.det_cos() * 19.0).abs() < 1e-4);
    assert!((goal.y - angle.det_sin() * 19.0).abs() < 1e-4);
    assert_next_rng(&mut w.rng, &mut rng);
}

#[test]
fn a_roam_start_with_a_same_group_ally_uses_atan2_and_point_six() {
    let (mut w, i) = unit_world("Dragon", 9);
    w.units[i].cohort = 0;
    let mut ally = mk_unit(1, 0, index_of("Dragon"), Vec2 { x: 110.0, y: 100.0 });
    ally.cohort = 0;
    w.units.push(ally);
    // Excluded controls: other type, other cohort, other team and dead.
    let mut other_type = mk_unit(2, 0, index_of("Soldier"), Vec2 { x: 100.0, y: 105.0 });
    other_type.cohort = 0;
    w.units.push(other_type);
    let mut other_group = mk_unit(3, 0, index_of("Dragon"), Vec2 { x: 100.0, y: 108.0 });
    other_group.cohort = 1;
    w.units.push(other_group);
    let mut other_team = mk_unit(4, 1, index_of("Dragon"), Vec2 { x: 100.0, y: 112.0 });
    other_team.cohort = 0;
    w.units.push(other_team);
    let mut dead = mk_unit(5, 0, index_of("Dragon"), Vec2 { x: 100.0, y: 115.0 });
    dead.cohort = 0;
    dead.alive = false;
    w.units.push(dead);

    let goal = wander::wander(&mut w, i, 0.1, 19.0, 120.0).expect("started roaming");
    let mut rng = Rng::new(9);
    let until = rng.range(1.0, 3.5);
    let angle = 0.0f32.det_atan2(-1.0) + rng.signed() * 0.6;
    let angle = angle + rng.signed() * 1.5 * 0.1;
    assert!((w.units[i].roam_until - until).abs() < 1e-6);
    assert!((w.units[i].wander - angle).abs() < 1e-5);
    assert!((goal.x - angle.det_cos() * 19.0).abs() < 1e-4);
    assert_next_rng(&mut w.rng, &mut rng);
}

#[test]
fn a_roam_stop_draws_one_range_and_scales_by_a_quarter_for_two_allies() {
    let (mut w, i) = unit_world("Dragon", 11);
    w.units[i].cohort = 0;
    for (id, x, y) in [(1u32, 110.0, 100.0), (2, 100.0, 110.0)] {
        let mut a = mk_unit(id, 0, index_of("Dragon"), Vec2 { x, y });
        a.cohort = 0;
        w.units.push(a);
    }
    assert!(wander::wander(&mut w, i, 0.1, 19.0, 120.0).is_some());
    w.time = w.units[i].roam_until;
    let mut rng = Rng::new(11);
    let _ = rng.range(1.0, 3.5);
    let _ = rng.signed();
    let _ = rng.signed();
    let stop_draw = rng.range(1.5, 5.0);
    let before_wander = w.units[i].wander;
    assert!(wander::wander(&mut w, i, 0.1, 19.0, 120.0).is_none());
    assert!(!w.units[i].roaming);
    assert!((w.units[i].roam_until - (w.time + stop_draw * 0.25)).abs() < 1e-6);
    assert_eq!(w.units[i].wander, before_wander);
    assert_next_rng(&mut w.rng, &mut rng);

    // While resting, neither query nor draw runs; before the deadline it returns None.
    let mut before = w.rng.clone();
    w.time += 0.1;
    assert!(wander::wander(&mut w, i, 0.1, 19.0, 120.0).is_none());
    assert_next_rng(&mut w.rng, &mut before);
}

#[test]
fn neighbour_reach_is_inclusive_at_reach_plus_own_radius() {
    let (mut w, i) = unit_world("Dragon", 13);
    w.units[i].cohort = 0;
    let mut at = mk_unit(1, 0, index_of("Dragon"), Vec2 { x: 239.0, y: 100.0 });
    at.cohort = 0;
    w.units.push(at);
    let goal = wander::wander(&mut w, i, 0.1, 19.0, 120.0).expect("roaming");
    let mut rng = Rng::new(13);
    let _ = rng.range(1.0, 3.5);
    let angle = 0.0f32.det_atan2(-1.0) + rng.signed() * 0.6;
    assert!((w.units[i].wander - (angle + rng.signed() * 1.5 * 0.1)).abs() < 1e-5);
    assert!(goal.x < 0.0);
    // One px further outside is excluded and takes the no-neighbour heading arm.
    let (mut w, i) = unit_world("Dragon", 13);
    w.units[i].cohort = 0;
    let mut out = mk_unit(1, 0, index_of("Dragon"), Vec2 { x: 239.1, y: 100.0 });
    out.cohort = 0;
    w.units.push(out);
    let _ = wander::wander(&mut w, i, 0.1, 19.0, 120.0).expect("roaming");
    let mut rng = Rng::new(13);
    let _ = rng.range(1.0, 3.5);
    let angle = 0.5 + 1.3 * rng.signed();
    assert!((w.units[i].wander - (angle + rng.signed() * 1.5 * 0.1)).abs() < 1e-5);
}

#[test]
fn every_wander_brush_uses_its_own_speed_and_dt_source() {
    // Snake is not here: its Idle wander now runs inside `snake::brain`
    // (`:20895-20902`), tested in `snake_brain_tests`.
    for (name, speed, fixed_dt) in [
        ("Dragon", 19.0f32, false),
        ("Rat", 30.0, true),
        ("Ape", 54.0, false),
        ("Giant", 23.0, true),
    ] {
        let (mut w, i) = unit_world(name, 17);
        w.units[i].state = state::IDLE;
        assert!(fallback(&mut w, i, 0.1), "{name}");
        let dt = if fixed_dt { 1.0 / 60.0 } else { 0.1 };
        let mut rng = Rng::new(17);
        let until = rng.range(1.0, 3.5);
        let angle = 0.5 + 1.3 * rng.signed();
        let angle = angle + rng.signed() * 1.5 * dt;
        assert_eq!(w.units[i].state, state::IDLE, "{name}");
        assert!((w.units[i].roam_until - until).abs() < 1e-6, "{name}");
        assert!((w.units[i].wander - angle).abs() < 1e-5, "{name}");
        let g = w.units[i].anim.fx.goal_vel;
        assert!((g.x.det_hypot(g.y) - speed).abs() < 1e-4, "{name}: {g:?}");
        assert_next_rng(&mut w.rng, &mut rng);
    }
}

#[test]
fn zombie_heading_wander_uses_time_and_index_with_no_rng() {
    let (mut w, i) = unit_world("Zombie", 19);
    w.units[i].state = state::IDLE;
    w.units[i].wander = 0.4;
    w.time = 2.0;
    let mut before = w.rng.clone();
    assert!(fallback(&mut w, i, 0.05));
    let phase = 2.0 * (0.35 + (0.618034 * 0.0f32).det_fmod(1.0) * 0.4) + 2.39996 * 0.0f32;
    let angle = 0.4 + 1.2 * phase.det_sin() * 0.05;
    assert!((w.units[i].wander - angle).abs() < 1e-6);
    let g = w.units[i].anim.fx.goal_vel;
    assert!((g.x - angle.det_cos() * 66.0 * 0.3).abs() < 1e-4);
    assert!((g.y - angle.det_sin() * 66.0 * 0.3).abs() < 1e-4);
    assert_next_rng(&mut w.rng, &mut before);
}
