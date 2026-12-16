//! Movement constants: accel, decel, turn rate and the extracted turn falloff.
//!
//! Rewritten 2026-12-16: the three old inverse-sqrt-mass tests asserted a port
//! invention. Bundle `tt`/`et` (`c3:17097-17173`) carry no mass term.

use super::*;
use crate::sim::fmath::Det;
use crate::sim::motion::{self, Motion};
use crate::sim::world::mk_unit;

fn ramp(accel: f32, ticks: u32) -> f32 {
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), Vec2 { x: 0.0, y: 0.0 });
    let m = Motion {
        accel,
        decel: accel,
        turn_rate: 7.0,
        mass: 1.0,
        max_speed: 500.0,
        vehicle: false,
        turn_speed_falloff: f32::INFINITY,
        accel_grip: 1.0,
        decel_grip: 1.0,
    };
    for _ in 0..ticks {
        motion::steer(&mut u, Vec2 { x: 300.0, y: 0.0 }, &m, 1.0 / 60.0);
    }
    (u.vel.x.det_powi(2) + u.vel.y.det_powi(2)).sqrt()
}

#[test]
fn equal_accel_produces_equal_speed_in_the_bundle() {
    // 2026-12-16: formerly `light > heavy * 1.5` from the mass divisor.
    let a = ramp(600.0, 20);
    let b = ramp(600.0, 20);
    assert!((a - b).abs() < 1e-6, "{a} vs {b}");
}

#[test]
fn speed_is_linear_in_accel_not_in_inverse_sqrt_mass() {
    // 2026-12-16: formerly asserted a 2x ratio from 4x mass.
    let a = ramp(600.0, 10);
    let b = ramp(1200.0, 10);
    assert!(a < 300.0 && b < 300.0, "both must stay under the cap");
    assert!((b / a - 2.0).abs() < 0.01, "{a} vs {b}");
}

#[test]
fn the_definitions_carry_mass_but_motion_does_not_use_it() {
    let ninja = defs::UNIT_DEFS[defs::index_of("Ninja")].mass.unwrap_or(1.0);
    let giant = defs::UNIT_DEFS[defs::index_of("Giant")].mass.unwrap_or(1.0);
    assert!(giant > ninja, "giant {giant} ninja {ninja}");
    // Same accel, different mass: identical speed, matching `tt`.
    let gm = motion::motion_for(defs::index_of("Giant"));
    let nm = motion::motion_for(defs::index_of("Ninja"));
    let mut g = mk_unit(0, 0, defs::index_of("Giant"), Vec2 { x: 0.0, y: 0.0 });
    let mut n = mk_unit(0, 0, defs::index_of("Ninja"), Vec2 { x: 0.0, y: 0.0 });
    let m = Motion {
        accel: 600.0,
        decel: 600.0,
        turn_rate: 7.0,
        mass: 1.0,
        max_speed: 200.0,
        vehicle: false,
        turn_speed_falloff: f32::INFINITY,
        accel_grip: 1.0,
        decel_grip: 1.0,
    };
    for _ in 0..30 {
        motion::steer(&mut g, Vec2 { x: 200.0, y: 0.0 }, &m, 1.0 / 60.0);
        motion::steer(&mut n, Vec2 { x: 200.0, y: 0.0 }, &m, 1.0 / 60.0);
    }
    let gs = (g.vel.x.det_powi(2) + g.vel.y.det_powi(2)).sqrt();
    let ns = (n.vel.x.det_powi(2) + n.vel.y.det_powi(2)).sqrt();
    assert!((gs - ns).abs() < 1e-6, "giant {gs} ninja {ns}");
    assert_eq!(gm.mass, giant);
    assert_eq!(nm.mass, ninja);
}

#[test]
fn decel_stops_a_braked_unit() {
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), Vec2 { x: 0.0, y: 0.0 });
    u.vel = Vec2 { x: 200.0, y: 0.0 };
    let m = motion::motion_for(defs::index_of("Soldier"));
    for _ in 0..120 {
        motion::steer(&mut u, Vec2 { x: 0.0, y: 0.0 }, &m, 1.0 / 60.0);
    }
    assert!(u.vel.x.abs() < 1.0);
}

#[test]
fn turn_rate_limits_a_vehicle_heading_change() {
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), Vec2 { x: 0.0, y: 0.0 });
    u.vel = Vec2 { x: 100.0, y: 0.0 };
    let m = Motion {
        accel: 600.0,
        decel: 600.0,
        turn_rate: 3.0,
        mass: 1.0,
        max_speed: 300.0,
        vehicle: true,
        turn_speed_falloff: f32::INFINITY,
        accel_grip: 1.0,
        decel_grip: 1.0,
    };
    motion::steer_vehicle(&mut u, Vec2 { x: 0.0, y: -200.0 }, &m, 1.0 / 60.0);
    let heading = u.vel.y.det_atan2(u.vel.x);
    assert!(heading.abs() <= 3.0 / 60.0 + 1e-4, "turned {heading}");
}

#[test]
fn a_giant_runs_to_its_own_max_speed_not_a_mass_scaled_one() {
    // Fail-on-old: 63.5 px/s² took 1.42 s to reach 90; the bundle's 220
    // reaches it in 0.41 s.
    let m = motion::motion_for(defs::index_of("Giant"));
    let mut u = mk_unit(0, 0, defs::index_of("Giant"), Vec2 { x: 0.0, y: 0.0 });
    let mut ticks = 0;
    while u.vel.x < 90.0 && ticks < 200 {
        motion::steer(&mut u, Vec2 { x: 200.0, y: 0.0 }, &m, 1.0 / 60.0);
        ticks += 1;
    }
    assert!(
        (ticks as f32 / 60.0 - 90.0 / 220.0).abs() < 0.02,
        "reached 90 in {} ticks",
        ticks
    );
}

#[test]
fn heavy_unit_travels_the_same_distance_when_accel_is_equal() {
    // 2026-12-16: formerly `travel(1.0) > travel(4.0)` from the mass divisor.
    let travel = |mass: f32| {
        let mut u = mk_unit(0, 0, defs::index_of("Soldier"), Vec2 { x: 100.0, y: 100.0 });
        let m = Motion {
            accel: 600.0,
            decel: 600.0,
            turn_rate: 7.0,
            mass,
            max_speed: 168.0,
            vehicle: false,
            turn_speed_falloff: f32::INFINITY,
            accel_grip: 1.0,
            decel_grip: 1.0,
        };
        for _ in 0..60 {
            motion::steer(&mut u, Vec2 { x: 138.0, y: 0.0 }, &m, 1.0 / 60.0);
            u.pos.x += u.vel.x / 60.0;
        }
        u.pos.x - 100.0
    };
    assert!((travel(1.0) - travel(4.0)).abs() < 1e-6);
}
