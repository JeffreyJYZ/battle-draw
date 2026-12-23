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

fn stale_sniper() -> World {
    let mut w = held("Sniper");
    w.cohorts[0].contact_age = 4.5;
    w
}

#[test]
fn a_declined_hold_contact_falls_through_to_idle_reload_brake_and_keeps_facing() {
    let mut w = stale_sniper();
    w.units[0].state = state::ADVANCE;
    w.units[0].state_time = 1.0;
    w.units[0].ammo = 4.0;
    w.units[0].vel = Vec2 { x: 20.0, y: 0.0 };
    w.units[0].facing = 1.25;
    let goal = Some(Vec2 { x: 700.0, y: 100.0 });
    step::step(&mut w, 0, None, goal, 0.1);
    assert_eq!(w.units[0].state, state::IDLE, "not Idle");
    assert_eq!(w.units[0].state_time, 0.0, "state_time not reset");
    assert_eq!(w.units[0].reload, 3.6, "magazine reload gate missed");
    assert_eq!(w.units[0].vel, Vec2 { x: 0.0, y: 0.0 }, "not braked");
    assert_eq!(w.units[0].pos, Vec2 { x: 100.0, y: 100.0 }, "advanced");
    assert!(
        (w.units[0].facing - 1.25).abs() < 1e-6,
        "facing {}",
        w.units[0].facing
    );
}

#[test]
fn every_declined_hold_reason_falls_through_to_idle_and_reload() {
    for (age, time, cohort) in [(4.5, 2.0, 0), (1.0, 0.2, 0), (1.0, 2.0, -1)] {
        let mut w = held("Sniper");
        w.cohorts[0].contact_age = age;
        w.time = time;
        w.units[0].cohort = cohort;
        w.units[0].ammo = 4.0;
        step::step(&mut w, 0, None, None, 0.1);
        assert_eq!(w.units[0].state, state::IDLE, "case {age}/{time}/{cohort}");
        assert_eq!(w.units[0].reload, 3.6, "case {age}/{time}/{cohort}");
    }
}

#[test]
fn the_hold_fallthrough_reload_gate_only_starts_below_five_with_no_reload_running() {
    let mut w = stale_sniper();
    w.units[0].ammo = 5.0;
    step::step(&mut w, 0, None, None, 0.1);
    assert_eq!(w.units[0].state, state::IDLE);
    assert_eq!(w.units[0].reload, 0.0, "full magazine started reload");

    let mut w = stale_sniper();
    w.units[0].ammo = 4.0;
    w.units[0].reload = 1.0;
    step::step(&mut w, 0, None, None, 0.1);
    assert_eq!(w.units[0].state, state::IDLE);
    assert!(
        (w.units[0].reload - 0.9).abs() < 1e-4,
        "running reload was restarted: {}",
        w.units[0].reload
    );
}

#[test]
fn the_hold_fallthrough_reload_timer_runs_three_point_six_seconds_and_refills_five() {
    const DT: f32 = 1.0 / 64.0;
    let mut w = stale_sniper();
    w.units[0].ammo = 4.0;
    step::step(&mut w, 0, None, None, DT);
    assert_eq!(w.units[0].reload, 3.6);
    // 3.6 s * 64 = 230.4 ticks: 230 decrements leave it running, the 231st ends it.
    for _ in 0..230 {
        step::step(&mut w, 0, None, None, DT);
    }
    assert!(w.units[0].reload > 0.0, "reload ended early");
    assert_eq!(w.units[0].ammo, 4.0, "ammo refilled early");
    assert_eq!(w.units[0].state, state::IDLE);
    step::step(&mut w, 0, None, None, DT);
    assert_eq!(w.units[0].reload, 0.0, "reload did not finish at 3.6 s");
    assert_eq!(w.units[0].ammo, 5.0, "magazine did not refill to five");
    assert_eq!(w.units[0].state, state::IDLE);
}

#[test]
fn a_hold_alert_that_fires_does_not_reload() {
    let mut w = held("Sniper");
    w.units[0].ammo = 2.0;
    step::step(&mut w, 0, None, None, 0.1);
    assert_eq!(w.units[0].state, state::ALERT);
    assert_eq!(w.units[0].reload, 0.0);
    assert!(w.units[0].facing.abs() < 1e-6);
}
