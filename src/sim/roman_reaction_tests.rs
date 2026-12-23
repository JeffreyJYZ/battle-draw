//! Pins for `y` (`c3e6031.pretty.js:11893-11902`) and its two Roman call
//! sites: targetless drilled Charge (`:5676`) and ungrouped fallback (`:5711`).

use super::*;
use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;
const RUN_SPEED: f32 = 108.0;

fn grouped(charging: bool) -> World {
    let mut w = World::new(4000.0, 4000.0, 7);
    w.join_cohort(0, 0);
    let mut u = mk_unit(0, 0, index_of("Roman"), Vec2 { x: 100.0, y: 100.0 });
    u.cohort = 0;
    w.units.push(u);
    w.cohorts[0].cx = 100.0;
    w.cohorts[0].cy = 100.0;
    w.cohorts[0].charging = charging;
    w
}

#[test]
fn y_prefers_contact_then_intel_and_projects_with_lane_v() {
    assert_eq!(MEMORY, 5.0);
    let mut w = grouped(true);
    w.units[0].pos.y = 116.0;
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 500.0, y: 100.0 },
    ));
    // 85% of the 16 px lane offset is 13.6.
    w.units[0].react_time = 100.0;
    w.cohorts[0].contact_age = 4.99;
    w.cohorts[0].contact_since = 999.0;
    w.cohorts[0].contact_x = 200.0;
    w.cohorts[0].contact_y = 100.0;
    w.cohorts[0].has_intel = true;
    w.cohorts[0].intel_x = 250.0;
    w.cohorts[0].intel_y = 100.0;
    let p = point(&w, 0, Some(1), MEMORY).expect("fresh contact");
    assert!(
        (p.x - 200.0).abs() < 1e-4 && (p.y - 113.6).abs() < 1e-4,
        "{p:?}"
    );

    // `contactAge < n` is strict: 5.0 falls through to intel, also projected.
    w.cohorts[0].contact_age = 5.0;
    let p = point(&w, 0, Some(1), MEMORY).expect("intel");
    assert!(
        (p.x - 250.0).abs() < 1e-4 && (p.y - 113.6).abs() < 1e-4,
        "{p:?}"
    );

    // With neither memory the target arm copies raw coordinates, no `v`.
    w.cohorts[0].has_intel = false;
    assert_eq!(
        point(&w, 0, Some(1), MEMORY),
        Some(Vec2 { x: 500.0, y: 100.0 })
    );
    assert_eq!(point(&w, 0, None, MEMORY), None);
}

#[test]
fn y_without_group_falls_to_target_or_none() {
    let mut w = World::new(4000.0, 4000.0, 7);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Roman"),
        Vec2 { x: 100.0, y: 116.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 300.0, y: 100.0 },
    ));
    assert_eq!(
        point(&w, 0, Some(1), MEMORY),
        Some(Vec2 { x: 300.0, y: 100.0 }),
        "an ungrouped target point is not lane-projected"
    );
    assert_eq!(point(&w, 0, None, MEMORY), None);
    let mut w = grouped(true);
    w.cohorts[0].contact_age = f32::INFINITY;
    assert_eq!(point(&w, 0, None, MEMORY), None);
}

#[test]
fn targetless_charging_roman_follows_fresh_contact_at_run_speed() {
    let mut w = grouped(true);
    w.units[0].pos.y = 116.0;
    w.cohorts[0].contact_age = 4.9;
    w.cohorts[0].contact_x = 300.0;
    w.cohorts[0].contact_y = 100.0;
    for _ in 0..30 {
        w.time += DT;
        step::step(&mut w, 0, None, None, DT);
    }
    let u = &w.units[0];
    assert_eq!(u.state, state::CHARGE, "charging branch did not set Charge");
    assert!(!u.pathing, "pathing set without a nav route");
    let speed = (u.vel.x * u.vel.x + u.vel.y * u.vel.y).sqrt();
    assert!((speed - RUN_SPEED).abs() < 0.05, "speed {speed}");
    assert!(u.vel.x > 100.0, "not advancing toward contact: {:?}", u.vel);
    assert!(
        u.vel.y < -0.5,
        "raw contact used, not lane-projected: {:?}",
        u.vel
    );
}

#[test]
fn targetless_charging_roman_follows_intel_at_run_speed() {
    let mut w = grouped(true);
    w.cohorts[0].contact_age = f32::INFINITY;
    w.cohorts[0].has_intel = true;
    w.cohorts[0].intel_x = 100.0;
    w.cohorts[0].intel_y = 300.0;
    for _ in 0..30 {
        w.time += DT;
        step::step(&mut w, 0, None, None, DT);
    }
    let u = &w.units[0];
    assert_eq!(u.state, state::CHARGE);
    assert!(
        u.vel.x.abs() < 0.05 && (u.vel.y - RUN_SPEED).abs() < 0.05,
        "{:?}",
        u.vel
    );
}

#[test]
fn targetless_charging_roman_without_memory_has_no_goal() {
    let mut w = grouped(true);
    w.cohorts[0].contact_age = f32::INFINITY;
    w.units[0].vel = Vec2 { x: 20.0, y: 0.0 };
    w.time = 1.0;
    step::step(&mut w, 0, None, None, DT);
    let u = &w.units[0];
    assert_eq!(u.state, state::CHARGE, "charging branch did not set Charge");
    assert_eq!(u.anim.fx.goal_vel, Vec2 { x: 0.0, y: 0.0 });
    assert!(u.vel.x < 20.0, "did not brake with no goal: {:?}", u.vel);
    assert!(!u.pathing);
}
