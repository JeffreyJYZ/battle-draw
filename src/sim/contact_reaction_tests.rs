//! Pins for the per-brush wiring of `m` (`c3e6031.pretty.js:11849-11878`).

use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// One unit of `name` in cohort 0, centroid (100, 100), advancing east.
fn solo(name: &str) -> World {
    let mut w = World::new(4000.0, 4000.0, 7);
    w.join_cohort(0, 0);
    let mut u = mk_unit(0, 0, index_of(name), Vec2 { x: 100.0, y: 100.0 });
    u.cohort = 0;
    u.state = state::ADVANCE;
    u.vel = Vec2 { x: 10.0, y: 0.0 };
    u.react_time = 0.5;
    w.units.push(u);
    w.cohorts[0].cx = 100.0;
    w.cohorts[0].cy = 100.0;
    w
}

fn contact(w: &mut World, x: f32, y: f32, age: f32, since: f32) {
    w.cohorts[0].contact_x = x;
    w.cohorts[0].contact_y = y;
    w.cohorts[0].contact_age = age;
    w.cohorts[0].contact_since = since;
}

#[test]
fn every_wired_brush_carries_its_call_site_memory() {
    for (name, memory) in [
        ("Dragon", 6.0),
        ("Flamethrower", 4.0),
        ("Grenadier", 4.0),
        ("Rat", 5.0),
        ("Ant", 4.0),
        ("Zombie", 6.0),
        ("Cavalry", 5.0),
        ("Ape", 5.0),
        ("Mage", 4.0),
        ("Snake", 5.0),
        ("Giant", 6.0),
        ("Archer", 4.0),
        ("Ninja", 4.0),
        ("Soldier", 4.0),
    ] {
        assert_eq!(super::memory(name), Some(memory), "{name}");
    }
    // The Roman brain calls `y`, and the Sniper's contact branch is hold_alert.
    assert_eq!(super::memory("Roman"), None);
    assert_eq!(super::memory("Sniper"), None);
    assert_eq!(super::memory("Boar"), None);
}

#[test]
fn a_wired_brush_follows_a_fresh_contact() {
    for name in ["Dragon", "Mage", "Soldier", "Cavalry"] {
        let mut w = solo(name);
        contact(&mut w, 300.0, 100.0, 1.0, 0.0);
        w.time = 2.0;
        assert!(super::apply(&mut w, 0, 0.1), "{name}");
        assert!(w.units[0].pos.x > 100.0, "{name}: {:?}", w.units[0].pos);
    }
}

#[test]
fn a_brush_that_never_calls_m_is_untouched() {
    let mut w = solo("Boar");
    contact(&mut w, 300.0, 100.0, 1.0, 0.0);
    w.time = 2.0;
    assert!(!super::apply(&mut w, 0, 0.1));
    assert_eq!(w.units[0].pos, Vec2 { x: 100.0, y: 100.0 });
}

#[test]
fn the_memory_is_the_brush_own_literal() {
    let mut w = solo("Dragon");
    contact(&mut w, 300.0, 100.0, 4.5, 0.0);
    w.time = 10.0;
    w.units[0].vel = Vec2 { x: 0.0, y: 0.0 };
    assert!(super::goal(&w, 0).is_some(), "Dragon memory is 6");

    let mut w = solo("Mage");
    contact(&mut w, 300.0, 100.0, 4.5, 0.0);
    w.time = 10.0;
    w.units[0].vel = Vec2 { x: 0.0, y: 0.0 };
    assert!(super::goal(&w, 0).is_none(), "Mage memory is 4");
}

#[test]
fn intel_is_followed_after_its_own_reaction() {
    let mut w = solo("Mage");
    contact(&mut w, 0.0, 0.0, 10.0, 0.0);
    w.cohorts[0].has_intel = true;
    w.cohorts[0].intel_x = 100.0;
    w.cohorts[0].intel_y = 300.0;
    w.cohorts[0].intel_since = 0.0;
    w.time = 0.4;
    w.units[0].vel = Vec2 { x: 0.0, y: 0.0 };
    assert!(super::goal(&w, 0).is_none(), "before reactTime");
    w.time = 0.6;
    let goal = super::goal(&w, 0).expect("intel goal");
    assert!(goal.y > 0.0 && goal.x.abs() < 1e-4, "{goal:?}");
}

#[test]
fn the_velocity_fallback_keeps_its_gates() {
    let mut w = solo("Mage");
    contact(&mut w, 300.0, 100.0, 1.0, 0.0);
    w.time = 0.2;
    w.units[0].vel = Vec2 { x: 30.0, y: 0.0 };
    assert!(super::goal(&w, 0).is_some());
    w.units[0].state = state::ENGAGE;
    assert!(super::goal(&w, 0).is_none(), "only Advance falls back");
    w.units[0].state = state::ADVANCE;
    w.units[0].vel = Vec2 { x: 5.0, y: 0.0 };
    assert!(super::goal(&w, 0).is_none(), "below 0.3 * speed");
}

#[test]
fn a_point_inside_the_deadband_is_refused() {
    let mut w = solo("Mage");
    contact(&mut w, 120.0, 100.0, 1.0, 0.0);
    w.time = 2.0;
    assert!(super::goal(&w, 0).is_none(), "20 px is inside 24");
}

#[test]
fn apply_writes_advance() {
    let mut w = solo("Mage");
    w.units[0].state = state::IDLE;
    contact(&mut w, 300.0, 100.0, 1.0, 0.0);
    w.time = 2.0;
    assert!(super::apply(&mut w, 0, 0.1));
    assert_eq!(w.units[0].state, state::ADVANCE);
}

#[test]
fn an_ungrouped_brush_gets_nothing() {
    let mut w = solo("Mage");
    w.units[0].cohort = -1;
    contact(&mut w, 300.0, 100.0, 1.0, 0.0);
    w.time = 2.0;
    assert!(!super::apply(&mut w, 0, 0.1));
}

#[test]
fn the_shared_movement_path_runs_the_hook() {
    let mut w = solo("Mage");
    contact(&mut w, 300.0, 100.0, 1.0, 0.0);
    w.time = 2.0;
    crate::sim::step_move::move_by_state(&mut w, 0, None, None, 0.1);
    assert!(w.units[0].pos.x > 100.0, "{:?}", w.units[0].pos);
}
