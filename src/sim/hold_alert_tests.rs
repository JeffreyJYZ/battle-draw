//! Pins for the holds-ground group-contact reaction
//! (`c3e6031.pretty.js:12918-12936`) driven through the production step.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::step;
use crate::sim::world::{Cohort, mk_unit};
use crate::types::Vec2;

/// One unit at (100, 100) in cohort 0, whose remembered contact is at (200, 100).
fn held(def: &str) -> World {
    let mut w = World::new(800.0, 600.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of(def), Vec2 { x: 100.0, y: 100.0 }));
    w.units[0].cohort = 0;
    w.units[0].react_time = 0.45;
    w.cohorts.push(Cohort {
        joined: 1,
        size: 1,
        faction: 0,
        contact_x: 200.0,
        contact_y: 100.0,
        contact_age: 1.0,
        contact_since: 0.0,
        ..Cohort::default()
    });
    w.time = 2.0;
    w
}

#[test]
fn a_holds_ground_unit_alerts_and_faces_the_contact_point() {
    let mut w = held("Sniper");
    step::step(&mut w, 0, None, None, 0.1);
    assert_eq!(w.units[0].state, state::ALERT, "not alerted");
    assert!(
        w.units[0].facing.abs() < 1e-6,
        "facing {}",
        w.units[0].facing
    );
}

#[test]
fn a_contact_inside_the_reaction_time_does_not_alert() {
    let mut w = held("Sniper");
    w.time = 0.2;
    step::step(&mut w, 0, None, None, 0.1);
    assert_ne!(w.units[0].state, state::ALERT, "alerted before reactTime");
}

#[test]
fn a_contact_older_than_the_memory_does_not_alert() {
    let mut w = held("Sniper");
    w.cohorts[0].contact_age = 4.5;
    step::step(&mut w, 0, None, None, 0.1);
    assert_ne!(w.units[0].state, state::ALERT, "alerted past contactMemory");
}

#[test]
fn a_non_holds_ground_unit_does_not_react() {
    let mut w = held("Soldier");
    step::step(&mut w, 0, None, None, 0.1);
    assert_ne!(w.units[0].state, state::ALERT, "the Soldier reacted");
}

#[test]
fn an_ungrouped_holds_ground_unit_does_not_react() {
    let mut w = held("Sniper");
    w.units[0].cohort = -1;
    step::step(&mut w, 0, None, None, 0.1);
    assert_ne!(w.units[0].state, state::ALERT, "an ungrouped unit reacted");
}
