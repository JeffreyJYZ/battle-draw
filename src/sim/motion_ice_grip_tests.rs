//! Per-definition ice grip driven through the production `motion::apply`.
//!
//! Every expectation is an independent bundle oracle: the five `iceGrip`
//! literals (`c3:1446`, `:15614`, `:17248`, `:21359`, `:23146`), `S = 0.2`
//! (`:16688`) and the live-ice law `(max(g, M), g)` at `:17005-17010`. The file
//! reads no new production field or helper, so it also compiles on unmodified
//! HEAD and fails there, where old `grip_for` returns 0.35/0.2 for every body.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{mk_terrain, mk_unit};

const DT: f32 = 1.0 / 60.0;
const AT: Vec2 = Vec2 { x: 400.0, y: 360.0 };

const FULL_GRIP: f32 = 1.0; // Dragon, Ape, Giant
const CHEETAH_GRIP: f32 = 0.6;
const CAVALRY_GRIP: f32 = 0.05;
const DEFAULT_GRIP: f32 = 0.2; // bundle S
const GRIP_FLOOR: f32 = 0.35; // bundle M

const CASES: &[(&str, f32)] = &[
    ("Dragon", FULL_GRIP),
    ("Ape", FULL_GRIP),
    ("Giant", FULL_GRIP),
    ("Cheetah", CHEETAH_GRIP),
    ("Cavalry", CAVALRY_GRIP),
    ("Soldier", DEFAULT_GRIP), // undeclared fallback
];

fn expected(g: f32) -> (f32, f32) {
    (g.max(GRIP_FLOOR), g)
}

fn on_ice(def: usize, vel: Vec2) -> World {
    let mut w = World::new(1280.0, 720.0, 17);
    w.terrains.push(mk_terrain(TerrainKind::Water, AT, 120.0));
    w.terrains.push(mk_terrain(TerrainKind::Ice, AT, 60.0));
    w.rebuild_water();
    assert!(w.ice.frozen_at(AT, &w.water), "no live ice sheet");
    let mut u = mk_unit(0, 0, def, AT);
    u.vel = vel;
    w.units.push(u);
    w
}

#[test]
fn per_def_accel_grip_on_live_ice() {
    // One tick from rest: `tt`/`et` spend `accel * accelGrip * dt` on the goal.
    for (name, declared) in CASES {
        let def = index_of(name);
        let (accel_grip, _) = expected(*declared);
        let accel = motion_for(def).accel;
        let mut w = on_ice(def, Vec2 { x: 0.0, y: 0.0 });
        apply(&mut w, 0, Vec2 { x: 600.0, y: 0.0 }, DT);
        let want = accel * accel_grip * DT;
        assert!(
            (w.units[0].vel.x - want).abs() < 1e-4,
            "{name}: accel velocity {:.4}, want {want:.4}",
            w.units[0].vel.x
        );
    }
}

#[test]
fn per_def_decel_grip_on_live_ice() {
    // Braking from 100 px/s toward rest spends `accel * decelGrip * dt`.
    for (name, declared) in CASES {
        let def = index_of(name);
        let (_, decel_grip) = expected(*declared);
        let accel = motion_for(def).accel;
        let mut w = on_ice(def, Vec2 { x: 100.0, y: 0.0 });
        apply(&mut w, 0, Vec2 { x: 0.0, y: 0.0 }, DT);
        let want = 100.0 - accel * decel_grip * DT;
        assert!(
            (w.units[0].vel.x - want).abs() < 1e-4,
            "{name}: braked velocity {:.4}, want {want:.4}",
            w.units[0].vel.x
        );
    }
}

#[test]
fn ice_law_floors_accel_but_not_decel() {
    // `c3:17010`: `de = he*g`, `he *= max(g, M)`. Cavalry's g=0.05 shows the
    // split: 0.35 forward, 0.05 braking. A Cheetah at 0.6 is above the floor.
    let def = index_of("Cavalry");
    let accel = motion_for(def).accel;
    let mut forward = on_ice(def, Vec2 { x: 0.0, y: 0.0 });
    apply(&mut forward, 0, Vec2 { x: 600.0, y: 0.0 }, DT);
    let mut braking = on_ice(def, Vec2 { x: 100.0, y: 0.0 });
    apply(&mut braking, 0, Vec2 { x: 0.0, y: 0.0 }, DT);
    assert!(
        (forward.units[0].vel.x - accel * GRIP_FLOOR * DT).abs() < 1e-4,
        "Cavalry accel grip was not floored: {}",
        forward.units[0].vel.x
    );
    assert!(
        (braking.units[0].vel.x - (100.0 - accel * CAVALRY_GRIP * DT)).abs() < 1e-4,
        "Cavalry decel grip was floored: {}",
        braking.units[0].vel.x
    );
}

#[test]
fn off_ice_props_and_aquatic_keep_full_grip() {
    // No ice: every def keeps 1/1 whatever its declared grip.
    for (name, _) in CASES {
        let def = index_of(name);
        let mut w = World::new(1280.0, 720.0, 17);
        w.units.push(mk_unit(0, 0, def, AT));
        apply(&mut w, 0, Vec2 { x: 600.0, y: 0.0 }, DT);
        let want = motion_for(def).accel * DT;
        assert!(
            (w.units[0].vel.x - want).abs() < 1e-4,
            "{name} off ice: {} vs {want}",
            w.units[0].vel.x
        );
    }
    // The prop and aquatic gates stay full grip even on a live sheet.
    for name in ["Piranha", "AntHill"] {
        let def = index_of(name);
        let mut w = on_ice(def, Vec2 { x: 0.0, y: 0.0 });
        apply(&mut w, 0, Vec2 { x: 600.0, y: 0.0 }, DT);
        let want = motion_for(def).accel * DT;
        assert!(
            (w.units[0].vel.x - want).abs() < 1e-4,
            "{name} on ice: {} vs {want}",
            w.units[0].vel.x
        );
    }
}
