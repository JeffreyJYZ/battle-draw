//! Near-miss `flinchAt` stamp and render `duck` (`c3:11228-11235`,
//! `c3:24198-24207`), 2026-12-18.

use super::super::bullet_near_miss::{DUCK_RISE, DUCK_WINDOW, duck};
use super::super::defs::{UNIT_DEFS, index_of};
use super::super::projectile::Projectile;
use super::super::projectile_step::projectile_hits;
use super::super::unit::Unit;
use super::super::world::{World, mk_unit};
use crate::types::Vec2;

const FROM: Vec2 = Vec2 { x: 300.0, y: 300.0 };
const VEL: Vec2 = Vec2 { x: 400.0, y: 0.0 };
const DT: f32 = 0.5;
const INSIDE: f32 = 5.0;

fn shot(plasma: bool) -> Projectile {
    Projectile {
        pos: FROM,
        vel: VEL,
        damage: 20.0,
        team: 0,
        alive: true,
        life: 10.0,
        max_life: 10.0,
        blast: 0.0,
        min_falloff: 0.0,
        push: 0.0,
        stun: 0.0,
        noise_radius: 0.0,
        penetration: 10.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma,
        trail: 0.0,
        owner: 1,
        alight: false,
        apex: 0.0,
        shuriken: false,
    }
}

fn resilient(mut u: Unit) -> Unit {
    u.hp = 1000.0;
    u.max_hp = 1000.0;
    u
}

#[test]
fn near_miss_stamps_flinch_at_equal_to_time() {
    let mut w = World::new(800.0, 600.0, 1);
    let r = UNIT_DEFS[index_of("Ape")].radius;
    let u = resilient(mk_unit(
        0,
        1,
        index_of("Ape"),
        Vec2 {
            x: 400.0,
            y: 300.0 + r + INSIDE,
        },
    ));
    w.units.push(u);
    w.units.push(mk_unit(
        1,
        0,
        index_of("Soldier"),
        Vec2 { x: 280.0, y: 300.0 },
    ));
    w.projectiles.push(shot(false));
    projectile_hits(&mut w, DT);
    assert_eq!(w.units[0].flinch_at, w.time);
}

#[test]
fn direct_hit_does_not_stamp_flinch_at() {
    let mut w = World::new(800.0, 600.0, 1);
    let u = resilient(mk_unit(0, 1, index_of("Ape"), Vec2 { x: 350.0, y: 300.0 }));
    w.units.push(u);
    w.units.push(mk_unit(
        1,
        0,
        index_of("Soldier"),
        Vec2 { x: 280.0, y: 300.0 },
    ));
    w.projectiles.push(shot(false));
    projectile_hits(&mut w, DT);
    assert_eq!(w.units[0].flinch_at, 0.0);
}

#[test]
fn duck_expires_at_window() {
    assert_eq!(duck(1.0, 1.0 + DUCK_WINDOW, true), 0.0);
    assert!(duck(1.0, 1.0 + DUCK_WINDOW - 0.001, true) > 0.0);
}

#[test]
fn duck_curve_values() {
    let t0 = duck(1.0, 1.0, true);
    let t1 = duck(1.0, 1.0 + DUCK_RISE, true);
    let t2 = duck(1.0, 1.0 + 0.21, true);
    let t3 = duck(1.0, 1.0 + 0.609, true);
    assert!((t0 - 0.0).abs() < 1e-6);
    assert!((t1 - 1.0).abs() < 1e-6);
    assert!((t2 - 1.0).abs() < 1e-6, "got {t2}");
    assert!(t3 > 0.0 && t3 < 0.01, "got {t3}");
}

#[test]
fn duck_controls() {
    assert_eq!(duck(1.0, 1.0, false), 0.0);
    assert_eq!(duck(0.0, 1.0, true), 0.0);
    assert_eq!(duck(1.0, 0.5, true), 0.0);
}
