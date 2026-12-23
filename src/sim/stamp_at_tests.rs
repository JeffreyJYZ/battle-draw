//! The Roman cohort's `stampAt` size bob (`c3e6031.pretty.js:23830-23847`, `:24172-24175`).
//!
//! The stamp is per cohort and set the tick a marching cohort stops, then the pose
//! subtracts `0.07 * sin(PI*t/0.22)` from the drawn size for `0 <= t < 0.22`.

use crate::sim::defs::index_of;
use crate::sim::roman_march::{self, STAMP_DIP, STAMP_WINDOW};
use crate::sim::snapshot::Snapshot;
use crate::sim::world::{Cohort, World, mk_unit};
use crate::types::Vec2;

/// One tick's cohort phases: `groups.update`, then formation.
fn step(w: &mut World, dt: f32) {
    w.update_cohorts(dt);
    w.shape_cohorts(dt);
}

/// One Roman in cohort 0, with an intel object 400 px ahead so the wheel can march.
fn roman(w: &mut World) -> usize {
    w.units.push(mk_unit(
        0,
        0,
        index_of("Roman"),
        Vec2 { x: 100.0, y: 300.0 },
    ));
    w.units[0].cohort = 0;
    w.cohorts.push(Cohort {
        cx: 100.0,
        cy: 300.0,
        contact_age: 10.0,
        has_intel: true,
        intel_x: 500.0,
        intel_y: 300.0,
        ..Cohort::default()
    });
    0
}

#[test]
fn the_stamp_bob_is_the_bundles_sine_window() {
    assert_eq!(roman_march::stamp_dip(-0.01), 0.0);
    assert_eq!(roman_march::stamp_dip(0.0), 0.0);
    assert!(
        (roman_march::stamp_dip(0.11) - STAMP_DIP).abs() < 1e-6,
        "not the sine peak at half the window: {}",
        roman_march::stamp_dip(0.11)
    );
    assert_eq!(roman_march::stamp_dip(STAMP_WINDOW), 0.0);
    assert_eq!(roman_march::stamp_dip(1.0), 0.0);
}

#[test]
fn a_cohort_that_stops_marching_stamps_the_clock_and_bobs() {
    let mut w = World::new(800.0, 600.0, 1);
    let i = roman(&mut w);
    w.time = 1.0;
    step(&mut w, 1.0 / 60.0);
    assert!(w.cohorts[0].marching, "the wheel did not march");
    assert!(w.cohorts[0].march_live);
    assert_eq!(w.cohorts[0].march_stamp, None);
    // Bring the object inside the wheel's 24 px standoff: marching drops.
    w.cohorts[0].intel_x = 110.0;
    w.time = 5.0;
    step(&mut w, 1.0 / 60.0);
    assert!(!w.cohorts[0].marching);
    assert!(!w.cohorts[0].march_live);
    assert_eq!(w.cohorts[0].march_stamp, Some(5.0));
    assert_eq!(roman_march::stamp_dip_at(&w, i), 0.0, "bob before it grows");
    w.time = 5.11;
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert!(
        (s.motion[0].march_dip - STAMP_DIP).abs() < 1e-5,
        "the snapshot did not carry the bob: {}",
        s.motion[0].march_dip
    );
    w.time = 5.3;
    assert_eq!(roman_march::stamp_dip_at(&w, i), 0.0, "bob past its window");
}

#[test]
fn charging_does_not_stamp() {
    let mut w = World::new(800.0, 600.0, 1);
    roman(&mut w);
    w.time = 1.0;
    step(&mut w, 1.0 / 60.0);
    assert!(w.cohorts[0].march_live);
    w.cohorts[0].charging = true;
    w.time = 5.0;
    step(&mut w, 1.0 / 60.0);
    assert!(!w.cohorts[0].marching, "charging kept marching");
    assert_eq!(w.cohorts[0].march_stamp, None, "charging stamped");
    assert!(!w.cohorts[0].march_live);
}

#[test]
fn only_drilled_units_in_a_cohort_read_the_stamp() {
    let mut w = World::new(800.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 300.0 },
    ));
    w.units.push(mk_unit(
        1,
        0,
        index_of("Roman"),
        Vec2 { x: 100.0, y: 300.0 },
    ));
    w.units[0].cohort = 0;
    w.units[1].cohort = 0;
    w.cohorts.push(Cohort {
        march_stamp: Some(1.0),
        ..Cohort::default()
    });
    w.time = 1.11;
    assert_eq!(roman_march::stamp_dip_at(&w, 0), 0.0, "a Soldier bobbed");
    assert!((roman_march::stamp_dip_at(&w, 1) - STAMP_DIP).abs() < 1e-5);
    w.units[1].cohort = -1;
    assert_eq!(
        roman_march::stamp_dip_at(&w, 1),
        0.0,
        "an ungrouped Roman bobbed"
    );
}
