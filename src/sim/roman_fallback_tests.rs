//! Pins for the ungrouped Roman fallback (`c3e6031.pretty.js:5711-5726`) and
//! the controls that keep grouped march and non-Roman Charge on their branches.

use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::step;
use crate::sim::step_move;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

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
fn ungrouped_roman_without_memory_idles_instead_of_centroid_fallback() {
    let mut w = World::new(800.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Roman"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units[0].state = state::ADVANCE;
    w.units[0].facing = 0.75;
    step_move::move_by_state(&mut w, 0, None, Some(Vec2 { x: 700.0, y: 100.0 }), 0.1);
    let u = &w.units[0];
    assert_eq!(u.state, state::IDLE);
    assert_eq!(u.facing, 0.75, "Idle must not face the centroid");
    assert_eq!(u.pos, Vec2 { x: 100.0, y: 100.0 });
    assert_eq!(u.vel, Vec2 { x: 0.0, y: 0.0 });
}

#[test]
fn ungrouped_roman_deadband_is_strict_24_px() {
    for (dx, want_idle) in [(23.9f32, true), (24.0f32, false)] {
        let mut w = World::new(800.0, 600.0, 1);
        w.units.push(mk_unit(
            0,
            0,
            index_of("Roman"),
            Vec2 { x: 100.0, y: 100.0 },
        ));
        w.units[0].state = state::ADVANCE;
        w.units[0].facing = 0.25;
        w.units.push(mk_unit(
            1,
            1,
            index_of("Soldier"),
            Vec2 {
                x: 100.0 + dx,
                y: 100.0,
            },
        ));
        step_move::move_by_state(&mut w, 0, Some(1), None, DT);
        let u = &w.units[0];
        if want_idle {
            assert_eq!(u.state, state::IDLE, "dx {dx}");
            assert_eq!(u.facing, 0.25, "dx {dx}: Idle turned");
            assert_eq!(u.pos, Vec2 { x: 100.0, y: 100.0 }, "dx {dx}");
        } else {
            assert_eq!(u.state, state::ADVANCE, "dx {dx}");
            assert_eq!(u.facing, 0.0, "dx {dx}: did not face the point");
            assert!(u.pos.x > 100.0, "dx {dx}: did not move");
        }
    }
}

#[test]
fn ungrouped_roman_advances_faces_and_walks_at_walk_speed() {
    let mut w = World::new(800.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Roman"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 200.0 },
    ));
    for _ in 0..60 {
        step_move::move_by_state(&mut w, 0, Some(1), None, DT);
    }
    let u = &w.units[0];
    assert_eq!(u.state, state::ADVANCE);
    assert!(
        (u.facing - std::f32::consts::FRAC_PI_2).abs() < 1e-5,
        "facing {}",
        u.facing
    );
    assert!((u.vel.y - 54.0).abs() < 0.05, "walk speed {:?}", u.vel);
    assert!(u.vel.x.abs() < 0.05, "drifted off the point: {:?}", u.vel);
    assert!(!u.pathing, "pathing set without a nav route");
}

#[test]
fn grouped_roman_march_and_non_roman_charge_are_unchanged() {
    let mut w = grouped(false);
    w.cohorts[0].marching = true;
    w.cohorts[0].front = 0.0;
    w.cohorts[0].contact_age = 0.0;
    for _ in 0..30 {
        w.time += DT;
        step::step(&mut w, 0, None, None, DT);
    }
    let u = &w.units[0];
    assert_eq!(u.state, state::ADVANCE);
    assert!(u.vel.x > 0.0, "grouped Roman did not march: {:?}", u.vel);
    assert!(u.vel.y.abs() < 0.05, "drifted off the front: {:?}", u.vel);

    let mut s = World::new(800.0, 600.0, 1);
    s.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    s.units[0].state = state::CHARGE;
    step_move::move_by_state(&mut s, 0, None, None, DT);
    assert_eq!(s.units[0].state, state::CHARGE);
    assert_eq!(s.units[0].vel, Vec2 { x: 0.0, y: 0.0 });
}
