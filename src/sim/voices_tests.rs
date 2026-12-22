//! The heard-march read: the Roman count `A` and the two bed thresholds.
//!
//! `c3e6031.pretty.js:8613-8627` counts alive Romans in a marching, non-charging
//! cohort; `:8628-8639` switches `amb-march` on at 4 and `amb-march-crowd` at 11.

use crate::sim::defs::index_of;
use crate::sim::voices::{MARCH_CROWD_MIN, MARCH_MIN, March};
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// A world with `n` bodies of one brush in cohort 0, whose flags are set.
fn cohort_world(brush: &str, n: usize, marching: bool, charging: bool) -> World {
    let mut w = World::new(400.0, 400.0, 5);
    w.cohorts.resize(1, Default::default());
    w.cohorts[0].marching = marching;
    w.cohorts[0].charging = charging;
    for i in 0..n {
        let mut u = mk_unit(
            i as u32,
            0,
            index_of(brush),
            Vec2 {
                x: 20.0 + 10.0 * i as f32,
                y: 100.0,
            },
        );
        u.cohort = 0;
        w.units.push(u);
    }
    w
}

#[test]
fn the_bed_thresholds_are_four_and_eleven() {
    for (n, march, crowd) in [
        (0, false, false),
        (3, false, false),
        (4, true, false),
        (10, true, false),
        (11, true, true),
        (12, true, true),
    ] {
        let w = cohort_world("Roman", n, true, false);
        assert_eq!(March::read(&w).count, n as u32);
        assert_eq!(
            March::read(&w).beds(),
            (march, crowd),
            "{n} marching Romans"
        );
    }
    assert_eq!((MARCH_MIN, MARCH_CROWD_MIN), (4, 11));
}

#[test]
fn a_charging_cohort_is_not_counted() {
    let w = cohort_world("Roman", 6, true, true);
    assert_eq!(March::read(&w).count, 0);
    assert!(!March::read(&w).heard());
}

#[test]
fn a_standing_cohort_is_not_counted() {
    let w = cohort_world("Roman", 6, false, false);
    assert_eq!(March::read(&w).count, 0);
}

#[test]
fn only_romans_count() {
    let w = cohort_world("Soldier", 6, true, false);
    assert_eq!(March::read(&w).count, 0);
}

#[test]
fn the_dead_and_the_ungrouped_are_not_counted() {
    let mut w = cohort_world("Roman", 5, true, false);
    w.units[0].alive = false;
    w.units[1].cohort = -1;
    assert_eq!(March::read(&w).count, 3, "three of five remain");
}

#[test]
fn the_step_skip_needs_the_march_heard() {
    let w = cohort_world("Roman", 4, true, false);
    let m = March::read(&w);
    assert!(m.heard());
    assert!(m.skips_step(&w, 0), "a marching Roman should skip");
    let few = cohort_world("Roman", 3, true, false);
    let m = March::read(&few);
    assert!(!m.heard());
    assert!(
        !m.skips_step(&few, 0),
        "one Roman below the threshold still steps"
    );
    let charging = cohort_world("Roman", 4, true, true);
    assert!(!March::read(&charging).skips_step(&charging, 0));
    let soldier = cohort_world("Soldier", 4, true, false);
    assert!(!March::read(&soldier).skips_step(&soldier, 0));
}
