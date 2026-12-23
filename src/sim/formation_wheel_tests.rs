//! Pins for the drilled-cohort front wheel and contact reporting
//! (`c3e6031.pretty.js:5916-5953`, `:2850-2862`).

use crate::sim::defs::index_of;
use crate::sim::formation::formation_sync::{
    mark_engaged, sync_cohort_formations, update_cohort_state,
};
use crate::sim::world::{Cohort, World, mk_unit};
use crate::types::Vec2;
use std::f32::consts::PI;

/// One tick's cohort phases in bundle order: `groups.update`, then formation.
fn step(w: &mut World, dt: f32) {
    update_cohort_state(w, dt);
    sync_cohort_formations(w, dt);
}

/// `step` plus the brain's engagement mark for unit 0's target.
fn step_engaged(w: &mut World, dt: f32) {
    if let Some(t) = w.units[0].target {
        mark_engaged(w, 0, t);
    }
    step(w, dt);
}

fn roman_world() -> World {
    let mut w = World::new(800.0, 600.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of("Roman"), Vec2 { x: 0.0, y: 0.0 }));
    w.units[0].cohort = 0;
    w.cohorts.push(Cohort {
        joined: 1,
        size: 1,
        faction: 0,
        front: 0.0,
        files: 1,
        laid_out: 1,
        ..Cohort::default()
    });
    w
}

fn soldier(w: &mut World, team: u8, at: Vec2) -> usize {
    let id = w.units.len() as u32;
    w.units.push(mk_unit(id, team, index_of("Soldier"), at));
    id as usize
}

#[test]
fn front_wheels_toward_contact_at_the_out_of_contact_rate() {
    let mut w = roman_world();
    w.cohorts[0].contact_x = 100.0;
    w.cohorts[0].contact_y = 100.0;
    w.cohorts[0].contact_age = 0.0;
    step(&mut w, 0.1);
    // Object angle pi/4 from the origin, rate 0.9 rad/s, step 0.09.
    assert!((w.cohorts[0].front - 0.09).abs() < 1e-6, "front");
    assert!(w.cohorts[0].wheeling);
}

#[test]
fn in_contact_wheels_at_the_slower_rate() {
    let mut w = roman_world();
    let foe = soldier(&mut w, 1, Vec2 { x: 0.0, y: 30.0 });
    w.units[0].target = Some(foe);
    w.cohorts[0].contact_x = 0.0;
    w.cohorts[0].contact_y = 30.0;
    w.cohorts[0].contact_age = 0.0;
    step_engaged(&mut w, 0.1);
    assert!(w.cohorts[0].in_contact);
    // Contact point (0,30), angle pi/2, rate 0.4 rad/s, step 0.04.
    assert!((w.cohorts[0].front - 0.04).abs() < 1e-6, "front");
}

#[test]
fn front_uses_the_intel_centroid_once_contact_is_stale() {
    let mut w = roman_world();
    w.cohorts[0].contact_age = 5.0;
    w.cohorts[0].has_intel = true;
    w.cohorts[0].intel_x = 0.0;
    w.cohorts[0].intel_y = 100.0;
    step(&mut w, 0.1);
    assert!((w.cohorts[0].front - 0.09).abs() < 1e-6, "front");
    assert_eq!(w.cohorts[0].obj_y, 100.0);
}

#[test]
fn no_object_holds_front_and_clears_marching() {
    let mut w = roman_world();
    w.cohorts[0].contact_age = 6.0;
    w.cohorts[0].front = 0.5;
    w.cohorts[0].marching = true;
    step(&mut w, 0.1);
    assert_eq!(w.cohorts[0].front, 0.5);
    assert!(!w.cohorts[0].marching);
}

#[test]
fn marching_needs_alignment_range_and_no_contact() {
    let mut w = roman_world();
    w.cohorts[0].front = PI / 4.0;
    w.cohorts[0].contact_x = 100.0;
    w.cohorts[0].contact_y = 100.0;
    w.cohorts[0].contact_age = 0.0;
    step(&mut w, 0.0);
    assert!(w.cohorts[0].marching, "aligned and far");

    w.cohorts[0].contact_x = 10.0;
    w.cohorts[0].contact_y = 10.0;
    w.cohorts[0].contact_age = 0.0;
    step(&mut w, 0.0);
    assert!(!w.cohorts[0].marching, "inside 24 px");

    w.cohorts[0].contact_x = 100.0;
    w.cohorts[0].contact_y = 100.0;
    w.cohorts[0].contact_age = 0.0;
    w.cohorts[0].front = PI / 4.0 + 0.5;
    step(&mut w, 0.0);
    assert!(!w.cohorts[0].marching, "misaligned");

    let foe = soldier(&mut w, 1, Vec2 { x: 30.0, y: 0.0 });
    w.units[0].target = Some(foe);
    w.cohorts[0].front = 0.0;
    w.cohorts[0].contact_age = f32::INFINITY;
    step_engaged(&mut w, 0.0);
    assert!(w.cohorts[0].in_contact);
    assert!(!w.cohorts[0].marching, "engaged");
}

#[test]
fn pressure_angle_overrides_the_object() {
    let mut w = roman_world();
    w.cohorts[0].contact_x = 0.0;
    w.cohorts[0].contact_y = 100.0;
    w.cohorts[0].contact_age = 0.0;
    w.cohorts[0].front = PI / 2.0;
    w.units[0].threat_x = 1.0;
    w.units[0].threat = 1.0;
    step(&mut w, 0.5);
    // Pressure points at angle 0 and fills the smooth in one step.
    let want = PI / 2.0 - 0.9 * 0.5;
    assert!((w.cohorts[0].front - want).abs() < 1e-6, "front");
}

#[test]
fn weak_pressure_clears_wheeling_and_holds_front() {
    let mut w = roman_world();
    w.cohorts[0].contact_age = 6.0;
    w.cohorts[0].front = 1.0;
    w.cohorts[0].wheeling = true;
    w.units[0].threat_x = 1.0;
    w.units[0].threat = 100.0;
    step(&mut w, 0.5);
    assert!(!w.cohorts[0].wheeling);
    assert_eq!(w.cohorts[0].front, 1.0);
}

#[test]
fn charging_clears_wheel_state_before_release() {
    let mut w = roman_world();
    w.cohorts[0].charging = true;
    w.cohorts[0].wheeling = true;
    w.cohorts[0].marching = true;
    w.cohorts[0].contact_age = 4.0;
    step(&mut w, 0.0);
    assert!(!w.cohorts[0].charging);
    assert!(!w.cohorts[0].wheeling);
    assert!(!w.cohorts[0].marching);
}

#[test]
fn wheel_is_bit_deterministic() {
    let run = || {
        let mut w = roman_world();
        w.cohorts[0].contact_x = 80.0;
        w.cohorts[0].contact_y = -40.0;
        w.units[0].threat_x = 0.5;
        w.units[0].threat_y = 0.25;
        w.units[0].threat = 0.75;
        for _ in 0..120 {
            step(&mut w, 1.0 / 60.0);
        }
        (
            w.cohorts[0].front.to_bits(),
            w.cohorts[0].obj_x.to_bits(),
            w.cohorts[0].calm_pressure_x.to_bits(),
        )
    };
    assert_eq!(run(), run());
}
