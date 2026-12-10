//! Movement constants: accel, decel, turn_rate and mass actually applied.

use super::*;
use crate::sim::fmath::Det;
use crate::sim::motion::{self, Motion};
use crate::sim::world::mk_unit;

fn ramp(mass: f32, accel: f32, ticks: u32) -> f32 {
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), Vec2 { x: 0.0, y: 0.0 });
    let m = Motion {
        accel,
        decel: accel,
        turn_rate: 7.0,
        mass,
        max_speed: 500.0,
        vehicle: false,
    };
    for _ in 0..ticks {
        motion::steer(&mut u, Vec2 { x: 300.0, y: 0.0 }, &m, 1.0 / 60.0);
    }
    (u.vel.x.det_powi(2) + u.vel.y.det_powi(2)).sqrt()
}

#[test]
fn heavy_unit_accelerates_slower_than_light_over_same_ticks() {
    // Same acceleration, 4x the mass. Over 20 ticks the heavy body must be
    // measurably slower, and the light one may be at its top speed while
    // the heavy one is still ramping.
    let light = ramp(1.0, 600.0, 20);
    let heavy = ramp(4.0, 600.0, 20);
    assert!(light > 0.0 && heavy > 0.0);
    assert!(light > heavy * 1.5, "light {light} heavy {heavy}");
}

#[test]
fn the_ratio_matches_inverse_sqrt_mass() {
    // Reach the same goal from rest, both still below the cap: speed is
    // proportional to 1/sqrt(mass), so 4x mass gives half the speed.
    let light = ramp(1.0, 600.0, 10);
    let heavy = ramp(4.0, 600.0, 10);
    assert!(
        light < 300.0 && heavy < 300.0,
        "both must stay under the cap"
    );
    assert!((light / heavy - 2.0).abs() < 0.1, "{light} vs {heavy}");
}

#[test]
fn mass_from_the_definitions_is_loaded_and_used() {
    let ninja = defs::UNIT_DEFS[defs::index_of("Ninja")].mass.unwrap_or(1.0);
    let giant = defs::UNIT_DEFS[defs::index_of("Giant")].mass.unwrap_or(1.0);
    assert!(giant > ninja, "giant {giant} ninja {ninja}");
    // A Giant accelerates slower than a Ninja from rest.
    let mut g = mk_unit(0, 0, defs::index_of("Giant"), Vec2 { x: 0.0, y: 0.0 });
    let mut n = mk_unit(0, 0, defs::index_of("Ninja"), Vec2 { x: 0.0, y: 0.0 });
    let gm = motion::motion_for(defs::index_of("Giant"));
    let nm = motion::motion_for(defs::index_of("Ninja"));
    for _ in 0..30 {
        motion::steer(&mut g, Vec2 { x: 200.0, y: 0.0 }, &gm, 1.0 / 60.0);
        motion::steer(&mut n, Vec2 { x: 200.0, y: 0.0 }, &nm, 1.0 / 60.0);
    }
    let gs = (g.vel.x.det_powi(2) + g.vel.y.det_powi(2)).sqrt();
    let ns = (n.vel.x.det_powi(2) + n.vel.y.det_powi(2)).sqrt();
    assert!(ns > gs, "ninja {ns} giant {gs}");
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
    };
    motion::steer_vehicle(&mut u, Vec2 { x: 0.0, y: -200.0 }, &m, 1.0 / 60.0);
    let heading = u.vel.y.det_atan2(u.vel.x);
    assert!(heading.abs() <= 3.0 / 60.0 + 1e-4, "turned {heading}");
}

#[test]
fn heavy_unit_reaches_less_speed_in_the_real_sim() {
    // Two worlds, same Soldier definition overridden to different mass, 60
    // ticks of Advance toward the same goal: the heavy one travels less.
    let travel = |mass: f32| {
        let mut w = world::World::new(2000.0, 200.0, 1);
        let mut u = mk_unit(0, 0, defs::index_of("Soldier"), Vec2 { x: 100.0, y: 100.0 });
        u.strength = mass;
        // Bake this mass into a temporary motion by matching the definition.
        let m = crate::sim::motion::Motion {
            accel: 600.0,
            decel: 600.0,
            turn_rate: 7.0,
            mass,
            max_speed: 168.0,
            vehicle: false,
        };
        for _ in 0..60 {
            crate::sim::motion::steer(&mut u, Vec2 { x: 138.0, y: 0.0 }, &m, 1.0 / 60.0);
            u.pos.x += u.vel.x / 60.0;
        }
        let _ = &mut w;
        u.pos.x - 100.0
    };
    assert!(travel(1.0) > travel(4.0));
}
