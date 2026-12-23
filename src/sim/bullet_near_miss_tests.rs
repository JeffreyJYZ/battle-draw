//! Near-miss morale suppression (`c3:6335-6338`, `B.x` at `c3:11228-11235`),
//! driven through production `projectile_hits`. Every oracle is a hand
//! transcription from the bundle, so the module compiles at `f25ebd9` and is
//! red only on the two nonzero near-miss values.

use super::defs::{UNIT_DEFS, index_of};
use super::projectile::Projectile;
use super::projectile_step::projectile_hits;
use super::world::{World, mk_unit};
use crate::types::Vec2;

/// `n = M + 10` (`c3:6336`); plasma adds `D = 4` (`c3:6302`).
const EXTRA: f32 = 10.0;
const PLASMA_EXTRA: f32 = 4.0;
/// `Ape` `0.02` (`c3:17291`), `Cavalry` `0.01` (`c3:15595`).
const APE: f32 = 0.02;
const CAVALRY: f32 = 0.01;
/// Ape `hitShock` `0.03` (`c3:17284`), the direct-hit charge at `c3:11018`.
const APE_SHOCK: f32 = 0.03;
/// A sub-hit offset inside the near-miss band, outside the hit radius.
const INSIDE: f32 = 5.0;

const FROM: Vec2 = Vec2 { x: 300.0, y: 300.0 };
const VEL: Vec2 = Vec2 { x: 400.0, y: 0.0 };
const DT: f32 = 0.5;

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

fn radius(def: &str) -> f32 {
    UNIT_DEFS[index_of(def)].radius
}

fn attacker() -> super::unit::Unit {
    mk_unit(1, 0, index_of("Soldier"), Vec2 { x: 280.0, y: 300.0 })
}

fn resilient(mut u: super::unit::Unit) -> super::unit::Unit {
    u.hp = 1000.0;
    u.max_hp = 1000.0;
    u
}

/// One body at `offset` px above the path, plus an attacker behind the muzzle.
/// Returns the morale it lost to the shot.
fn near_miss(def: &str, offset: f32, plasma: bool) -> f32 {
    let mut w = World::new(800.0, 600.0, 1);
    let u = resilient(mk_unit(
        0,
        1,
        index_of(def),
        Vec2 {
            x: 400.0,
            y: 300.0 + offset,
        },
    ));
    let before = u.morale;
    w.units.push(u);
    w.units.push(attacker());
    w.projectiles.push(shot(plasma));
    projectile_hits(&mut w, DT);
    before - w.units[0].morale
}

#[test]
fn ape_and_cavalry_lose_their_exact_suppression() {
    let ape = near_miss("Ape", radius("Ape") + INSIDE, false);
    let cavalry = near_miss("Cavalry", radius("Cavalry") + INSIDE, false);
    assert!((ape - APE).abs() < 1e-6, "Ape lost {ape}, want {APE}");
    assert!(
        (cavalry - CAVALRY).abs() < 1e-6,
        "Cavalry lost {cavalry}, want {CAVALRY}"
    );
}

#[test]
fn unlisted_units_near_misses_far_misses_and_the_boundary_lose_nothing() {
    for def in ["Soldier", "Piranha"] {
        let got = near_miss(def, radius(def) + INSIDE, false);
        assert!(got.abs() < 1e-6, "{def} lost {got} on a near miss");
    }
    let r = radius("Ape");
    let far = near_miss("Ape", r + EXTRA + 1.0, false);
    assert!(far.abs() < 1e-6, "a far miss lost {far}");
    // `A == n*n` is the strict outer bound of `c3:6337`.
    let edge = near_miss("Ape", r + EXTRA, false);
    assert!(edge.abs() < 1e-6, "the exact boundary lost {edge}");
}

#[test]
fn plasma_band_runs_from_radius_plus_four_to_radius_plus_fourteen() {
    let r = radius("Ape");
    let inside = near_miss("Ape", r + PLASMA_EXTRA + INSIDE, true);
    assert!(
        (inside - APE).abs() < 1e-6,
        "plasma near miss lost {inside}, want {APE}"
    );
    let outside = near_miss("Ape", r + PLASMA_EXTRA + EXTRA + 1.0, true);
    assert!(outside.abs() < 1e-6, "outside plasma band lost {outside}");
}

/// A direct hit at x=350 and a near miss at x=450 on the same swept segment.
fn hit_then_near() -> (f32, f32) {
    let mut w = World::new(800.0, 600.0, 1);
    let hit = resilient(mk_unit(0, 1, index_of("Ape"), Vec2 { x: 350.0, y: 300.0 }));
    let near = resilient(mk_unit(
        2,
        1,
        index_of("Ape"),
        Vec2 {
            x: 450.0,
            y: 300.0 + radius("Ape") + INSIDE,
        },
    ));
    let hit_before = hit.morale;
    let near_before = near.morale;
    w.units.push(hit);
    w.units.push(near);
    w.units.push(attacker());
    w.projectiles.push(shot(false));
    projectile_hits(&mut w, DT);
    (
        hit_before - w.units[0].morale,
        near_before - w.units[1].morale,
    )
}

#[test]
fn a_direct_hit_ape_takes_only_its_shock_and_a_body_behind_still_flinches() {
    let (hit, near) = hit_then_near();
    assert!(
        (hit - APE_SHOCK).abs() < 1e-6,
        "direct hit lost {hit}, want only {APE_SHOCK}"
    );
    assert!(
        (near - APE).abs() < 1e-6,
        "body behind the hit lost {near}, want {APE}"
    );
}
