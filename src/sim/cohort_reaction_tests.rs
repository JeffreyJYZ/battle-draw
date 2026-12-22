//! Pins for the bundle's group-memory movement helper `m`
//! (`c3e6031.pretty.js:11849-11878`) and its lane projection `v` (`:11880-11892`).

use super::*;
use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// One Soldier in cohort 0, centroid at (100, 100), advancing east at 10 px/s.
fn solo() -> World {
    let mut w = World::new(4000.0, 4000.0, 7);
    w.join_cohort(0, 0);
    let mut u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 100.0, y: 100.0 });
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
fn a_reacted_fresh_contact_heads_for_the_contact_point() {
    let mut w = solo();
    contact(&mut w, 200.0, 100.0, 1.0, 0.0);
    w.time = 1.0;
    let goal = reaction_goal(&w, 0, 60.0, 4.0).expect("contact goal");
    assert!(
        (goal.x - 60.0).abs() < 1e-4 && goal.y.abs() < 1e-4,
        "{goal:?}"
    );
}

#[test]
fn a_contact_inside_the_reaction_delay_falls_back_to_velocity() {
    let mut w = solo();
    contact(&mut w, 200.0, 100.0, 1.0, 0.0);
    w.time = 0.4;
    w.units[0].vel = Vec2 { x: 30.0, y: 0.0 };
    let goal = reaction_goal(&w, 0, 60.0, 4.0).expect("velocity goal");
    assert!(
        (goal.x - 60.0).abs() < 1e-4 && goal.y.abs() < 1e-4,
        "{goal:?}"
    );
}

#[test]
fn a_stale_contact_leaves_no_contact_goal() {
    let mut w = solo();
    contact(&mut w, 200.0, 100.0, 4.5, 0.0);
    w.time = 9.0;
    // No intel either, so the helper returns false.
    assert_eq!(reaction_goal(&w, 0, 60.0, 4.0), None);
}

#[test]
fn intel_is_followed_only_after_its_own_reaction() {
    let mut w = solo();
    contact(&mut w, 0.0, 0.0, 10.0, 0.0);
    w.cohorts[0].has_intel = true;
    w.cohorts[0].intel_x = 100.0;
    w.cohorts[0].intel_y = 200.0;
    w.cohorts[0].intel_since = 5.0;
    w.time = 5.4;
    w.units[0].vel = Vec2 { x: 30.0, y: 0.0 };
    let early = reaction_goal(&w, 0, 60.0, 4.0).expect("velocity fallback");
    assert!(
        early.y.abs() < 1e-4,
        "intel taken before reactTime: {early:?}"
    );
    w.time = 5.6;
    let goal = reaction_goal(&w, 0, 60.0, 4.0).expect("intel goal");
    assert!(
        goal.x.abs() < 1e-4 && (goal.y - 60.0).abs() < 1e-4,
        "{goal:?}"
    );
}

#[test]
fn a_contact_outranks_intel_while_it_is_fresh() {
    let mut w = solo();
    contact(&mut w, 200.0, 100.0, 1.0, 0.0);
    w.cohorts[0].has_intel = true;
    w.cohorts[0].intel_x = 100.0;
    w.cohorts[0].intel_y = 300.0;
    w.time = 2.0;
    let goal = reaction_goal(&w, 0, 60.0, 4.0).expect("contact goal");
    assert!(
        (goal.x - 60.0).abs() < 1e-4 && goal.y.abs() < 1e-4,
        "{goal:?}"
    );
}

#[test]
fn the_velocity_fallback_needs_advance_and_a_real_speed() {
    let mut w = solo();
    // Fresh contact but the reaction has not elapsed, so the fallback runs.
    contact(&mut w, 200.0, 100.0, 1.0, 0.0);
    w.time = 0.4;
    w.units[0].vel = Vec2 { x: 5.0, y: 0.0 };
    // 5 < 0.3 * 60: too slow to keep a goal.
    assert_eq!(reaction_goal(&w, 0, 60.0, 4.0), None);
    w.units[0].vel = Vec2 { x: 30.0, y: 0.0 };
    w.units[0].state = state::ENGAGE;
    assert_eq!(
        reaction_goal(&w, 0, 60.0, 4.0),
        None,
        "only Advance falls back"
    );
    w.units[0].state = state::ADVANCE;
    assert!(reaction_goal(&w, 0, 60.0, 4.0).is_some());
    // With neither contact nor intel the helper refuses even in Advance.
    contact(&mut w, 0.0, 0.0, 10.0, 0.0);
    assert_eq!(reaction_goal(&w, 0, 60.0, 4.0), None);
}

#[test]
fn a_point_inside_twenty_four_px_is_refused() {
    let mut w = solo();
    contact(&mut w, 110.0, 100.0, 1.0, 0.0);
    w.time = 2.0;
    assert_eq!(reaction_goal(&w, 0, 60.0, 4.0), None, "576 is strict");
    contact(&mut w, 125.0, 100.0, 1.0, 0.0);
    assert!(
        reaction_goal(&w, 0, 60.0, 4.0).is_some(),
        "25 px is outside"
    );
}

#[test]
fn the_lane_projection_keeps_eighty_five_percent_of_the_offset() {
    let mut w = solo();
    w.units[0].pos = Vec2 { x: 100.0, y: 160.0 };
    // Lane runs east from the centroid: the 60 px perpendicular offset keeps 85%.
    let p = lane_point(&w, 0, 0, 200.0, 100.0);
    assert!((p.x - 200.0).abs() < 1e-4);
    assert!((p.y - 151.0).abs() < 1e-4, "{p:?}");
}

#[test]
fn an_ungrouped_unit_gets_no_reaction_goal() {
    let mut w = solo();
    w.units[0].cohort = -1;
    contact(&mut w, 200.0, 100.0, 1.0, 0.0);
    w.time = 2.0;
    assert_eq!(reaction_goal(&w, 0, 60.0, 4.0), None);
}
