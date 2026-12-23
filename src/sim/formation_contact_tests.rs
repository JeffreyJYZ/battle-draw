//! Pins for the formation-review fixes: the pathing gate on the formation
//! force, the bundle's charge-release condition with its intel front turn, and
//! the charging branch that skips the periodic re-layout.

use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::flock::steer;
use crate::sim::formation::formation_sync::{
    mark_engaged, sync_cohort_formations, update_cohort_state,
};
use crate::sim::formation::layout_cohort;
use crate::sim::world::{Cohort, World, mk_unit};
use crate::types::Vec2;

/// One tick's cohort phases in bundle order: `groups.update`, then the
/// formation system.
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

fn roman_world(at: Vec2) -> World {
    let mut w = World::new(800.0, 600.0, 1);
    w.units.push(mk_unit(0, 0, index_of("Roman"), at));
    w.units[0].cohort = 0;
    w.cohorts.push(Cohort {
        joined: 1,
        size: 1,
        faction: 0,
        charging: false,
        front: 0.0,
        files: 1,
        laid_out: 1,
        ..Cohort::default()
    });
    w.units[0].slot_x = 10.0;
    w.units[0].slot_y = -5.0;
    w
}

#[test]
fn pathing_unit_gets_no_formation_force() {
    let mut w = roman_world(Vec2 { x: 0.0, y: 0.0 });
    let goal = Vec2 { x: 5.0, y: 7.0 };
    w.units[0].pathing = false;
    let normal = steer(&mut w, 0, goal);
    assert!(
        (normal.x - goal.x).abs() > 1e-3 || (normal.y - goal.y).abs() > 1e-3,
        "a normal unit got no formation force: {normal:?}"
    );
    w.units[0].pathing = true;
    let routed = steer(&mut w, 0, goal);
    assert_eq!(routed.x, goal.x, "a pathing unit was pulled in x");
    assert_eq!(routed.y, goal.y, "a pathing unit was pulled in y");
}

#[test]
fn charge_release_waits_three_seconds_without_contact() {
    let mut w = roman_world(Vec2 { x: 100.0, y: 100.0 });
    w.cohorts[0].charging = true;
    w.cohorts[0].contact_age = 0.0;
    for _ in 0..3 {
        step(&mut w, 1.0);
        assert!(w.cohorts[0].charging, "released before 3 s");
    }
    step(&mut w, 1.0);
    assert!(!w.cohorts[0].charging, "never released after 3 s");
    assert!(!w.cohorts[0].in_contact);
}

#[test]
fn charge_holds_while_a_member_is_engaged() {
    let mut w = roman_world(Vec2 { x: 100.0, y: 100.0 });
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 110.0, y: 100.0 },
    ));
    w.units[0].target = Some(1);
    w.cohorts[0].charging = true;
    w.cohorts[0].contact_age = 0.0;
    for _ in 0..10 {
        step_engaged(&mut w, 1.0);
    }
    assert!(w.cohorts[0].in_contact);
    assert!(w.cohorts[0].charging, "an engaged charge was released");
}

#[test]
fn release_turns_front_to_the_intel_centroid() {
    let mut w = roman_world(Vec2 { x: 100.0, y: 100.0 });
    w.cohorts[0].cx = 100.0;
    w.cohorts[0].cy = 100.0;
    w.cohorts[0].has_intel = true;
    w.cohorts[0].intel_x = 130.0;
    w.cohorts[0].intel_y = 140.0;
    w.cohorts[0].charging = true;
    w.cohorts[0].contact_age = 4.0;
    step(&mut w, 0.0);
    assert!(!w.cohorts[0].charging);
    let want = (40.0f32).atan2(30.0);
    assert!((w.cohorts[0].front - want).abs() < 1e-5, "front not turned");
}

#[test]
fn relayout_skipped_while_charging_then_runs_on_release() {
    let mut w = World::new(800.0, 600.0, 1);
    for (i, (x, y)) in [(100.0, 300.0), (140.0, 300.0)].iter().enumerate() {
        w.units.push(mk_unit(
            i as u32,
            0,
            index_of("Roman"),
            Vec2 { x: *x, y: *y },
        ));
        w.units[i].cohort = 0;
    }
    w.join_cohort(0, 0);
    w.cohorts[0].joined = 2;
    w.cohorts[0].size = 2;
    layout_cohort(&mut w, 0, true);
    // A casualty: a relayout would now collapse the two slots into one.
    w.units[1].alive = false;
    w.cohorts[0].size = 1;
    w.cohorts[0].charging = true;
    w.cohorts[0].contact_age = 0.0;
    let before: Vec<(f32, f32)> = w.units.iter().map(|u| (u.slot_x, u.slot_y)).collect();
    for _ in 0..24 {
        w.tick += 1;
        step(&mut w, 0.1);
    }
    assert!(w.cohorts[0].charging, "released inside 3 s");
    let during: Vec<(f32, f32)> = w.units.iter().map(|u| (u.slot_x, u.slot_y)).collect();
    assert_eq!(during, before, "slots were re-laid while charging");
    // Past 3 s the release re-lays, and the moved unit's slot must follow.
    w.cohorts[0].contact_age = 4.0;
    step(&mut w, 0.0);
    assert!(!w.cohorts[0].charging);
    let after: Vec<(f32, f32)> = w.units.iter().map(|u| (u.slot_x, u.slot_y)).collect();
    assert_ne!(after, before, "release did not re-lay the cohort");
}

#[test]
fn formation_weight_zero_still_reads_the_def_block() {
    // Guard against a def lookup regression in the gated path: the Roman block
    // is drilled with a nonzero formation weight.
    let f = UNIT_DEFS[index_of("Roman")].flock();
    assert!(f.formation > 0.0);
}

#[test]
fn non_drilled_cohort_does_not_wheel() {
    let mut w = World::new(800.0, 600.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 0.0, y: 0.0 }));
    w.units[0].cohort = 0;
    w.cohorts.push(Cohort {
        joined: 1,
        size: 1,
        front: 0.0,
        files: 1,
        laid_out: 1,
        contact_x: 100.0,
        contact_y: 100.0,
        ..Cohort::default()
    });
    step(&mut w, 0.1);
    assert_eq!(w.cohorts[0].front, 0.0);
    assert!(!w.cohorts[0].wheeling);
}
