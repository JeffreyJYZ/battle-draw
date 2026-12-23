//! Per-brush false-branch pins: pure Idle, reload gates, Ant's colony gate,
//! and non-calling controls (`c3e6031.pretty.js`).

use super::{fallback, goal, memory};
use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::step_move;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

fn world(name: &str) -> (World, usize) {
    let mut w = World::new(4000.0, 4000.0, 7);
    let u = mk_unit(0, 0, index_of(name), Vec2 { x: 100.0, y: 100.0 });
    w.units.push(u);
    (w, 0)
}

fn contact(w: &mut World) {
    w.join_cohort(0, 0);
    w.units[0].cohort = 0;
    w.cohorts[0].contact_x = 300.0;
    w.cohorts[0].contact_y = 100.0;
    w.cohorts[0].contact_age = 1.0;
    w.cohorts[0].contact_since = 0.0;
    w.cohorts[0].cx = 100.0;
    w.cohorts[0].cy = 100.0;
    w.units[0].react_time = 0.5;
    w.time = 2.0;
}

#[test]
fn every_caller_including_soldier_ant_has_its_memory() {
    assert_eq!(memory("SoldierAnt"), Some(4.0));
    for name in ["Boar", "Necromancer", "Roman", "Sniper", "Knight"] {
        assert_eq!(memory(name), None, "{name}");
    }
}

#[test]
fn pure_idle_brushes_brake_and_take_idle() {
    for name in [
        "Ant",
        "Cavalry",
        "Mage",
        "Archer",
        "Ninja",
        "Soldier",
        "Flamethrower",
        "Grenadier",
    ] {
        let (mut w, i) = world(name);
        w.units[i].state = state::IDLE;
        w.units[i].vel = Vec2 { x: 20.0, y: 0.0 };
        assert!(fallback(&mut w, i, DT), "{name}");
        assert_eq!(w.units[i].state, state::IDLE, "{name}");
        assert!(w.units[i].vel.x < 20.0, "{name}: did not brake");
        assert_eq!(
            w.units[i].anim.fx.goal_vel,
            Vec2 { x: 0.0, y: 0.0 },
            "{name}: wrote a wander goal"
        );
    }
}

#[test]
fn flamethrower_reloads_below_ninety_for_two_point_two() {
    let (mut w, i) = world("Flamethrower");
    w.units[i].state = state::IDLE;
    w.units[i].ammo = 89.0;
    assert!(fallback(&mut w, i, DT));
    assert_eq!(w.units[i].reload, 2.2);
    // At full ammo, or already reloading, the gate does not restart.
    let (mut w, i) = world("Flamethrower");
    w.units[i].state = state::IDLE;
    w.units[i].ammo = 90.0;
    assert!(fallback(&mut w, i, DT));
    assert_eq!(w.units[i].reload, 0.0);
    let (mut w, i) = world("Flamethrower");
    w.units[i].state = state::IDLE;
    w.units[i].ammo = 10.0;
    w.units[i].reload = 1.0;
    assert!(fallback(&mut w, i, DT));
    assert_eq!(w.units[i].reload, 1.0);
}

#[test]
fn grenadier_reloads_below_six_for_four_seconds() {
    let (mut w, i) = world("Grenadier");
    w.units[i].state = state::IDLE;
    w.units[i].ammo = 5.0;
    assert!(fallback(&mut w, i, DT));
    assert_eq!(w.units[i].reload, 4.0);
    let (mut w, i) = world("Grenadier");
    w.units[i].state = state::IDLE;
    w.units[i].ammo = 6.0;
    assert!(fallback(&mut w, i, DT));
    assert_eq!(w.units[i].reload, 0.0);
}

#[test]
fn soldier_reloads_below_its_eight_round_magazine() {
    let (mut w, i) = world("Soldier");
    w.units[i].state = state::IDLE;
    w.units[i].ammo = 7.0;
    assert!(fallback(&mut w, i, DT));
    assert_eq!(w.units[i].reload, 2.4);
    let (mut w, i) = world("Soldier");
    w.units[i].state = state::IDLE;
    w.units[i].ammo = 8.0;
    assert!(fallback(&mut w, i, DT));
    assert_eq!(w.units[i].reload, 0.0);
}

#[test]
fn ant_and_soldier_ant_only_reach_m_without_a_live_colony() {
    for name in ["Ant", "SoldierAnt"] {
        let (mut w, i) = world(name);
        w.units[i].colony = 1;
        contact(&mut w);
        assert!(goal(&w, i).is_none(), "{name}: live colony reached m");
        assert!(!fallback(&mut w, i, DT), "{name}: live colony took Idle");

        let (mut w, i) = world(name);
        w.units[i].colony = 0;
        contact(&mut w);
        assert!(goal(&w, i).is_some(), "{name}: invalid colony missed m");
        w.units[i].state = state::IDLE;
        assert!(
            fallback(&mut w, i, DT),
            "{name}: invalid colony missed Idle"
        );
        assert_eq!(w.units[i].state, state::IDLE);
    }
}

#[test]
fn non_calling_brushes_keep_their_own_path() {
    for name in ["Boar", "Necromancer", "Roman", "Sniper"] {
        let (mut w, i) = world(name);
        w.units[i].state = state::ADVANCE;
        let before = w.units[i].pos;
        assert!(!fallback(&mut w, i, DT), "{name}");
        assert_eq!(w.units[i].pos, before, "{name}");
        assert_eq!(w.units[i].state, state::ADVANCE, "{name}");
    }
}

#[test]
fn an_ungrouped_caller_still_goes_idle() {
    let (mut w, i) = world("Mage");
    w.units[i].state = state::IDLE;
    w.units[i].cohort = -1;
    assert!(fallback(&mut w, i, DT));
    assert_eq!(w.units[i].state, state::IDLE);
}

#[test]
fn the_hook_replaces_the_centroid_fallback_only_for_callers() {
    let (mut w, i) = world("Mage");
    w.units[i].state = state::ADVANCE;
    step_move::move_by_state(&mut w, i, None, Some(Vec2 { x: 700.0, y: 100.0 }), DT);
    assert_eq!(w.units[i].state, state::IDLE);
    assert_eq!(w.units[i].pos, Vec2 { x: 100.0, y: 100.0 });

    let (mut w, i) = world("Boar");
    w.units[i].state = state::ADVANCE;
    step_move::move_by_state(&mut w, i, None, Some(Vec2 { x: 700.0, y: 100.0 }), DT);
    assert!(w.units[i].pos.x > 100.0, "the Boar lost its centroid path");
}
