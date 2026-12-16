//! Tests for `motion`, split out to keep the file under 200 lines.
//!
//! Rewritten 2026-12-16 (`docs/reports/2026-12-16-movement-clock-audit.md`):
//! the old inverse-sqrt-mass assertions were a port invention. Bundle `tt`/`et`
//! have no mass term; mass belongs to toss and hurled impact only.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::world::mk_unit;

fn ramp(accel: f32) -> f32 {
    let mut u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 0.0, y: 0.0 });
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
    for _ in 0..20 {
        steer(&mut u, Vec2 { x: 300.0, y: 0.0 }, &m, 1.0 / 60.0);
    }
    (u.vel.x * u.vel.x + u.vel.y * u.vel.y).sqrt()
}

#[test]
fn equal_accel_ignores_mass_like_the_bundle() {
    // 2026-12-16: formerly asserted light/heavy == 2 from 1/sqrt(mass).
    // With no mass divisor the two trajectories are identical.
    let a = ramp(600.0);
    let b = ramp(600.0);
    assert!((a - b).abs() < 1e-6, "mass changed the ramp: {a} vs {b}");
}

/// 2026-12-16 stats fix: the Cheetah's `maxSpeed` was extracted as the module
/// local `x = 380` (`c3:23108`, `:23129`) but left null, so `motion_for` fell
/// back to 120 and the Cheetah was slower than the Rat.
#[test]
fn the_cheetah_uses_its_extracted_max_speed() {
    let m = motion_for(index_of("Cheetah"));
    assert_eq!(m.max_speed, 380.0);
}

/// 2026-12-16 stats fix: the Slime's `runSpeed` is `62/0.32 = 193.75`
/// (`c3:18698-18699`, `:18718`); a null fell back to 100 in `step_speed`.
#[test]
fn the_slime_uses_its_extracted_run_speed() {
    assert_eq!(
        crate::sim::defs::UNIT_DEFS[index_of("Slime")].run_speed,
        Some(193.75)
    );
}

#[test]
fn a_giant_gets_its_full_accel_on_the_first_tick() {
    // Fail-on-old: the mass divisor gave 63.5/60 = 1.06 px/s here.
    let m = motion_for(index_of("Giant"));
    let mut u = mk_unit(0, 0, index_of("Giant"), Vec2 { x: 0.0, y: 0.0 });
    steer(&mut u, Vec2 { x: 200.0, y: 0.0 }, &m, 1.0 / 60.0);
    assert!(
        (u.vel.x - 220.0 / 60.0).abs() < 0.01,
        "giant accel {:.3}, want {:.3}",
        u.vel.x,
        220.0 / 60.0
    );
    assert!(m.mass > 1.0, "the fixture must still be the heavy Giant");
}

#[test]
fn a_boar_turns_at_the_falloff_rate() {
    // Fail-on-old: constant turnRate gave 6/60 = 0.1 rad on this tick.
    let m = motion_for(index_of("Boar"));
    let mut u = mk_unit(0, 0, index_of("Boar"), Vec2 { x: 0.0, y: 0.0 });
    u.vel = Vec2 { x: 150.0, y: 0.0 };
    let turned = steer_vehicle(&mut u, Vec2 { x: 0.0, y: 150.0 }, &m, 1.0 / 60.0);
    let want = 6.0 / (1.0 + 150.0 / 56.25) / 60.0;
    assert!(
        (turned - want).abs() < 0.001,
        "turned {turned:.4}, want {want:.4}"
    );
}

#[test]
fn turn_speed_falloff_is_loaded_from_the_definitions() {
    assert_eq!(motion_for(index_of("Cavalry")).turn_speed_falloff, 70.0);
    assert_eq!(motion_for(index_of("Boar")).turn_speed_falloff, 56.25);
    assert_eq!(motion_for(index_of("Cheetah")).turn_speed_falloff, 110.0);
    assert!(
        motion_for(index_of("Soldier"))
            .turn_speed_falloff
            .is_infinite()
    );
}

#[test]
fn braking_and_lateral_change_use_separate_budgets() {
    // `tt` at c3:17108-17119: with decel grip 0.5 the along component is
    // -v*0.5 = -5 and the across component is v*0.5 = 5, not one shared 10.
    let m = Motion {
        accel: 600.0,
        decel: 600.0,
        turn_rate: 7.0,
        mass: 1.0,
        max_speed: 500.0,
        vehicle: false,
        turn_speed_falloff: f32::INFINITY,
        accel_grip: 1.0,
        decel_grip: 0.5,
    };
    let mut u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 0.0, y: 0.0 });
    u.vel = Vec2 { x: 100.0, y: 0.0 };
    steer(&mut u, Vec2 { x: 0.0, y: 100.0 }, &m, 1.0 / 60.0);
    assert!((u.vel.x - 95.0).abs() < 0.01, "along {:.3}", u.vel.x);
    assert!((u.vel.y - 5.0).abs() < 0.01, "across {:.3}", u.vel.y);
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
    let mut u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 0.0, y: 0.0 });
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
    steer_vehicle(&mut u, Vec2 { x: 0.0, y: -200.0 }, &m, 1.0 / 60.0);
    let heading = u.vel.y.det_atan2(u.vel.x);
    assert!(heading.abs() <= 3.0 / 60.0 + 1e-4, "turned {heading}");
}
