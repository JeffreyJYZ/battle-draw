//! Tests for the z axis: toss peak, airtime, landing, airborne melee exclusion.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::world::mk_unit;
use crate::types::Vec2;

/// Extracted toss on a light body: peak height is `vz² / 2g`, airtime `2·vz/g`.
#[test]
fn a_boar_toss_peaks_at_the_extracted_height_and_lands() {
    // Boar tossUp 450 (`c3e6031:22459`), tossSpeed 170. A Soldier mass 1, so
    // l = 1 and vz = 450.
    let mut w = World::new(600.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Soldier"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    let airtime = toss(&mut w, 0, 1.0, 0.0, 170.0, 450.0);
    let want_vz = 450.0;
    let want_peak = want_vz * want_vz / (2.0 * GRAVITY); // 112.5
    let want_air = 2.0 * want_vz / GRAVITY; // 1.0 s
    assert!((airtime - want_air).abs() < 1e-4, "airtime {airtime}");
    assert!((w.units[0].vz - want_vz).abs() < 1e-4);

    // Integrate to the peak.
    let dt = 1.0 / 600.0;
    let mut peak = 0.0f32;
    let mut t = 0.0f32;
    let mut landed = None;
    while t < 3.0 {
        integrate(&mut w, 0, dt);
        t += dt;
        peak = peak.max(w.units[0].z);
        if landed.is_none() && t > dt * 2.0 && w.units[0].z <= 0.0 && w.units[0].vz <= 0.0 {
            landed = Some(t);
        }
    }
    assert!(
        (peak - want_peak).abs() < 1.0,
        "peak {peak} want {want_peak}"
    );
    let land = landed.expect("never landed");
    assert!(
        (land - want_air).abs() < 0.02,
        "landed at {land} want {want_air}"
    );
}

/// A tossed body is airborne while it has height or upward speed, so ground melee
/// skips it (extracted `Et`, `11322`; guards at `76`, `1894`, `6217`).
#[test]
fn an_airborne_unit_cannot_be_reached_by_ground_melee() {
    let mut w = World::new(600.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 302.0, y: 300.0 },
    ));
    // Toss the second unit airborne.
    toss(&mut w, 1, 1.0, 0.0, 170.0, 450.0);
    let dt = 1.0 / 60.0;
    let mut hit_while_air = false;
    while w.units[1].airborne() && w.time < 2.0 {
        w.time += dt;
        super::super::attack::attack(&mut w, 0, Some(1));
        if w.units[1].hp < w.units[1].max_hp {
            hit_while_air = true;
        }
        integrate(&mut w, 1, dt);
    }
    assert!(!hit_while_air, "ground melee landed on an airborne body");
}

/// A heavy body (mass >= HEAVY_MASS 8) gets only a shove and never leaves the
/// ground (extracted `Ot` heavy branch, `11329-11334`).
#[test]
fn a_heavy_body_is_shoved_not_tossed() {
    let mut w = World::new(600.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Giant"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    let airtime = toss(&mut w, 0, 1.0, 0.0, 170.0, 450.0);
    assert_eq!(airtime, 0.0);
    assert_eq!(w.units[0].vz, 0.0, "a heavy body must not rise");
    assert_eq!(w.units[0].z, 0.0);
    assert!(w.units[0].vel.x > 0.0, "a heavy body must be shoved");
}

/// Landing deals the extracted fall damage `8 * impact / 400` (`11434`).
#[test]
fn landing_applies_the_extracted_fall_damage() {
    let mut w = World::new(600.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Soldier"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    let hp0 = w.units[0].hp;
    toss(&mut w, 0, 1.0, 0.0, 170.0, 450.0);
    let dt = 1.0 / 600.0;
    let mut impact = 0.0;
    for _ in 0..2000 {
        let v = integrate(&mut w, 0, dt);
        if v > 0.0 {
            impact = v;
            break;
        }
    }
    // Impact speed is ~tossUp (450), so damage ~8*450/400 = 9.
    assert!((impact - 450.0).abs() < 5.0, "impact {impact}");
    let lost = hp0 - w.units[0].hp;
    assert!((lost - 9.0).abs() < 0.2, "fall damage {lost}");
}

/// Landing damps both horizontal components to `bt = 0.35`
/// (`c3e6031.pretty.js:11358-11359`). Fail-on-old: the old landing zeroed only
/// z/vz and kept the full 200 px/s.
#[test]
fn landing_damps_horizontal_velocity() {
    let mut w = World::new(600.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Soldier"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    toss(&mut w, 0, 1.0, 0.0, 10.0, 180.0);
    w.units[0].vel.x = 200.0;
    w.units[0].vel.y = 40.0;
    let dt = 1.0 / 600.0;
    let mut landed = false;
    for _ in 0..2000 {
        if integrate(&mut w, 0, dt) > 0.0 {
            landed = true;
            break;
        }
    }
    assert!(landed, "the body never landed");
    assert!(w.units[0].vel.x <= 70.0, "vx {}", w.units[0].vel.x);
    assert!((w.units[0].vel.x - 200.0 * LAND_DAMP).abs() < 1.0);
    assert!((w.units[0].vel.y - 40.0 * LAND_DAMP).abs() < 1.0);
}
