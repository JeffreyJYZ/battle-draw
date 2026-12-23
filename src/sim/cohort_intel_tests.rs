//! Hunt intel is driven by the cohort's `huntRange`, not by sight.
//!
//! Bundle `c3e6031.pretty.js:5844-5868`: `huntRange <= 0` skips, `r < hunt^2`
//! takes the nearest enemy cohort centroid. Snake 600, Necromancer 0, most
//! defs unlimited (`1/0`).

use super::*;
use crate::sim::battle::Battle;
use crate::sim::defs::index_of;
use crate::sim::world::{World, mk_unit};
use crate::types::{Drawing, Vec2};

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
fn intel_since_stamps_only_on_the_acquisition_edge() {
    // `1 === hasIntel[g] && 0 === r && (intelSince[g] = time)` (`:5868`).
    let mut w = pair("Soldier", "Soldier", 2000.0);
    w.time = 5.0;
    pass(&mut w);
    assert!(w.cohorts[0].has_intel);
    assert_eq!(
        w.cohorts[0].intel_since, 5.0,
        "acquisition edge not stamped"
    );
    // Still in sight: hasIntel stays 1, so the clock is not re-armed.
    w.time = 7.0;
    pass(&mut w);
    assert_eq!(w.cohorts[0].intel_since, 5.0, "held intel re-stamped");
    // Lost the foe: hasIntel 0, no write.
    w.units[1].alive = false;
    w.time = 9.0;
    pass(&mut w);
    assert!(!w.cohorts[0].has_intel);
    assert_eq!(w.cohorts[0].intel_since, 5.0, "lost intel wrote the clock");
    // Reacquired: a new 0 -> 1 edge stamps again.
    w.units[1].alive = true;
    w.time = 11.0;
    pass(&mut w);
    assert_eq!(w.cohorts[0].intel_since, 11.0, "reacquisition not stamped");
}

#[test]
fn an_unlimited_cohort_acquires_intel_at_any_distance() {
    let mut w = pair("Soldier", "Soldier", 2000.0);
    pass(&mut w);
    assert!(w.cohorts[0].has_intel, "huntRange 1/0 is unlimited");
    assert!((w.cohorts[0].intel_x - 2100.0).abs() < 1e-6);
}

fn battle_pair(left: &str, right: &str, gap: f32) -> Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, 7);
    b.world = pair(left, right, gap);
    b.world.units[0].stun = 100.0;
    b.world.units[1].stun = 100.0;
    b.started = true;
    b
}

#[test]
fn strategy_runs_only_on_fifteenth_ticks() {
    let mut b = battle_pair("Soldier", "Soldier", 500.0);
    for tick in 1..15 {
        b.tick(1.0 / 60.0);
        assert_eq!(b.world.tick, tick);
        assert!(
            !b.world.cohorts[0].has_intel,
            "strategy ran at tick {tick}, before tick 15"
        );
    }
    b.tick(1.0 / 60.0);
    assert_eq!(b.world.tick, 15);
    assert!(
        b.world.cohorts[0].has_intel,
        "strategy did not run at tick 15"
    );
    // Off-cadence ticks return before clearing `hasIntel` (`:5823`).
    b.world.units[1].alive = false;
    b.tick(1.0 / 60.0);
    assert_eq!(b.world.tick, 16);
    assert!(
        b.world.cohorts[0].has_intel,
        "an off-cadence tick cleared intel"
    );
    for _ in 0..14 {
        b.tick(1.0 / 60.0);
    }
    assert_eq!(b.world.tick, 30);
    assert!(!b.world.cohorts[0].has_intel, "tick 30 did not rescan");
}

#[test]
fn holding_skips_the_strategy_pass() {
    let mut b = battle_pair("Soldier", "Soldier", 500.0);
    b.world.cohorts[0].has_intel = true;
    b.world.cohorts[0].intel_since = 3.0;
    b.started = false;
    for _ in 0..15 {
        b.tick(1.0 / 60.0);
    }
    assert_eq!(b.world.tick, 0, "a held battle advanced the tick");
    assert!(b.world.cohorts[0].has_intel, "a held battle cleared intel");
    assert_eq!(b.world.cohorts[0].intel_since, 3.0);
}
