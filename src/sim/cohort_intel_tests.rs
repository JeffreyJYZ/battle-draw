//! Hunt intel is driven by the cohort's `huntRange`, not by sight.
//!
//! Bundle `c3e6031.pretty.js:5844-5868`: `huntRange <= 0` skips, `r < hunt^2`
//! takes the nearest enemy cohort centroid. Snake 600, Necromancer 0, most
//! defs unlimited (`1/0`).

use super::*;
use crate::sim::defs::index_of;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn pair(left: &str, right: &str, gap: f32) -> World {
    let mut w = World::new(4000.0, 4000.0, 7);
    w.join_cohort(0, 0);
    w.join_cohort(1, 1);
    let mut a = mk_unit(0, 0, index_of(left), Vec2 { x: 100.0, y: 100.0 });
    a.cohort = 0;
    w.units.push(a);
    let mut b = mk_unit(
        1,
        1,
        index_of(right),
        Vec2 {
            x: 100.0 + gap,
            y: 100.0,
        },
    );
    b.cohort = 1;
    w.units.push(b);
    w
}

#[test]
fn a_snake_cohort_acquires_intel_inside_six_hundred_px() {
    let mut w = pair("Snake", "Soldier", 500.0);
    pass(&mut w);
    assert!(
        w.cohorts[0].has_intel,
        "Snake huntRange 600 must find the foe"
    );
    assert!((w.cohorts[0].intel_x - 600.0).abs() < 1e-6);
    assert!((w.cohorts[0].intel_y - 100.0).abs() < 1e-6);
}

#[test]
fn a_snake_cohort_has_no_intel_past_six_hundred_px() {
    let mut w = pair("Snake", "Soldier", 700.0);
    pass(&mut w);
    assert!(!w.cohorts[0].has_intel, "700 px is outside huntRange 600");
}

#[test]
fn a_necromancer_cohort_never_acquires_intel() {
    // Necromancer huntRange 0: the bundle's `o <= 0` skip (`:5846`).
    let mut w = pair("Necromancer", "Soldier", 300.0);
    pass(&mut w);
    assert!(!w.cohorts[0].has_intel);
}

#[test]
fn an_unlimited_cohort_acquires_intel_at_any_distance() {
    let mut w = pair("Soldier", "Soldier", 2000.0);
    pass(&mut w);
    assert!(w.cohorts[0].has_intel, "huntRange 1/0 is unlimited");
    assert!((w.cohorts[0].intel_x - 2100.0).abs() < 1e-6);
}
