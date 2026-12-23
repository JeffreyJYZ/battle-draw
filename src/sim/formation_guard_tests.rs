//! Bundle `formation` early skip (`c3e6031.pretty.js:5899-5900`): a cohort
//! with `alive == 0 || drilled == 0 || size == 0` is skipped whole, so its
//! charging release, periodic relayout and wheel never touch it. The separate
//! animation system still tracks every cohort's stamp (`:23836-23846`).

use crate::sim::defs::index_of;
use crate::sim::formation::formation_sync::{sync_cohort_formations, update_cohort_state};
use crate::sim::world::{Cohort, World, mk_unit};
use crate::types::Vec2;

fn soldier_world() -> World {
    let mut w = World::new(800.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units[0].cohort = 0;
    w.units[0].slot_x = 77.0;
    w.units[0].slot_y = -77.0;
    w.cohorts.push(Cohort {
        joined: 1,
        size: 1,
        faction: 0,
        front: 0.25,
        files: 1,
        laid_out: 2,
        contact_age: f32::INFINITY,
        ..Cohort::default()
    });
    w
}

fn tick(w: &mut World, dt: f32) {
    update_cohort_state(w, dt);
    sync_cohort_formations(w, dt);
}

#[test]
fn empty_cohort_skips_charging_and_relayout() {
    let mut w = World::new(800.0, 600.0, 1);
    w.cohorts.push(Cohort {
        joined: 0,
        size: 0,
        faction: 0,
        charging: true,
        front: 0.25,
        files: 1,
        laid_out: 2,
        marching: true,
        wheeling: true,
        contact_age: 4.0,
        ..Cohort::default()
    });
    w.tick = 12;
    tick(&mut w, 0.0);
    let c = &w.cohorts[0];
    assert!(c.charging, "empty cohort released its charge");
    assert_eq!(c.front, 0.25, "empty cohort turned its front");
    assert!(c.marching, "empty cohort cleared marching");
    assert!(c.wheeling, "empty cohort cleared wheeling");
    assert_eq!(c.laid_out, 2, "empty cohort re-laid out");
}

#[test]
fn non_drilled_cohort_skips_charging_and_wheel() {
    let mut w = soldier_world();
    let c = &mut w.cohorts[0];
    c.charging = true;
    c.contact_age = 4.0;
    c.marching = true;
    c.wheeling = true;
    tick(&mut w, 0.0);
    let c = &w.cohorts[0];
    assert!(c.charging, "non-drilled cohort released its charge");
    assert_eq!(c.front, 0.25, "non-drilled cohort turned its front");
    assert!(c.marching, "non-drilled cohort cleared marching");
    assert!(c.wheeling, "non-drilled cohort cleared wheeling");
}

#[test]
fn non_drilled_cohort_skips_periodic_relayout() {
    let mut w = soldier_world();
    w.tick = 0;
    tick(&mut w, 0.0);
    assert_eq!(w.units[0].slot_x, 77.0, "non-drilled cohort was relaid");
    assert_eq!(w.units[0].slot_y, -77.0, "non-drilled cohort was relaid");
    assert_eq!(w.cohorts[0].laid_out, 2, "non-drilled laid_out changed");
}

#[test]
fn drilled_non_empty_cohort_still_relays_out() {
    let mut w = World::new(800.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Roman"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units[0].cohort = 0;
    w.units[0].slot_x = 77.0;
    w.units[0].slot_y = -77.0;
    w.cohorts.push(Cohort {
        joined: 1,
        size: 1,
        faction: 0,
        laid_out: 2,
        ..Cohort::default()
    });
    w.tick = 0;
    tick(&mut w, 0.0);
    assert_eq!(w.units[0].slot_x, 0.0, "drilled cohort did not lay out");
    assert_eq!(w.units[0].slot_y, 0.0, "drilled cohort did not lay out");
    assert_eq!(w.cohorts[0].laid_out, 1);
}

#[test]
fn empty_cohort_still_runs_the_animation_stamp_copy() {
    let mut w = World::new(800.0, 600.0, 1);
    w.time = 5.0;
    w.cohorts.push(Cohort {
        joined: 0,
        size: 0,
        marching: true,
        march_live: true,
        ..Cohort::default()
    });
    tick(&mut w, 0.0);
    assert!(!w.cohorts[0].march_live, "animation stamp copy froze");
    assert_eq!(w.cohorts[0].march_stamp, Some(5.0));
}
