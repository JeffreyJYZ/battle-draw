//! Tests for `motion`, split out to keep the file under 200 lines.

use super::*;
use crate::sim::fmath::Det;

use super::*;
use crate::sim::defs::index_of;
use crate::sim::world::mk_unit;

fn ramp(mass: f32, accel: f32) -> f32 {
    let mut u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 0.0, y: 0.0 });
    u.strength = mass;
    let m = Motion {
        accel,
        decel: accel,
        turn_rate: 7.0,
        mass,
        max_speed: 500.0,
        vehicle: false,
    };
    for _ in 0..20 {
        steer(&mut u, Vec2 { x: 300.0, y: 0.0 }, &m, 1.0 / 60.0);
    }
    (u.vel.x * u.vel.x + u.vel.y * u.vel.y).sqrt()
}

#[test]
fn heavy_unit_accelerates_slower_over_the_same_ticks() {
    // Same accel, 4x mass: the heavy body must be slower after 20 ticks.
    let light = ramp(1.0, 600.0);
    let heavy = ramp(4.0, 600.0);
    assert!(heavy < light, "heavy {heavy} light {light}");
    // 1/sqrt(4) = half the speed.
    assert!((light / heavy - 2.0).abs() < 0.05, "{light} vs {heavy}");
}

#[test]
fn decel_brings_a_moving_unit_down() {
    let mut u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 0.0, y: 0.0 });
    u.vel = Vec2 { x: 200.0, y: 0.0 };
    let m = motion_for(index_of("Soldier"));
    for _ in 0..120 {
        steer(&mut u, Vec2 { x: 0.0, y: 0.0 }, &m, 1.0 / 60.0);
    }
    assert!(u.vel.x.abs() < 1.0, "still moving at {}", u.vel.x);
}

#[test]
fn turn_rate_is_a_speed_limit_on_heading() {
    // Vehicle: pointing +x at speed, asked to go -y. One tick turns it by
    // at most turnRate*dt.
    let mut u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 0.0, y: 0.0 });
    u.vel = Vec2 { x: 100.0, y: 0.0 };
    let m = Motion {
        accel: 600.0,
        decel: 600.0,
        turn_rate: 3.0,
        mass: 1.0,
        max_speed: 300.0,
        vehicle: true,
    };
    steer_vehicle(&mut u, Vec2 { x: 0.0, y: -200.0 }, &m, 1.0 / 60.0);
    let heading = u.vel.y.det_atan2(u.vel.x);
    assert!(heading.abs() <= 3.0 / 60.0 + 1e-4, "turned {heading}");
}
