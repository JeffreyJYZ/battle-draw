//! Penetration, density, plasma and grenade-expiry fixtures, split from
//! `projectile_step_tests.rs` so each test module stays under the repo's
//! 200-line cap. Every test and assertion is kept intact, including the
//! 2026-12-16 density attribution.

use super::tests::shot;
use super::{DEFAULT_DENSITY, projectile_hits};
use crate::sim::defs::index_of;
use crate::sim::explosion::{self, Blast};
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// Extracted penetration (`c3:3542-3543`, `:6362`): a pen-3 shot passes two
/// density-1 bodies (damage 100 then 50) and stops on the third for 50.
#[test]
fn penetration_passes_two_bodies_and_stops_on_the_third() {
    let mut w = World::new(800.0, 600.0, 7);
    // 2026-12-16 density fix: the fixture used Giant bodies, but a Giant now
    // carries density 5 and a pen-3 round stops on the first one. Use Soldier
    // bodies (density 1) to keep the arithmetic test about penetration itself.
    let soldier = index_of("Soldier");
    for (id, x) in [100.0, 140.0, 180.0].into_iter().enumerate() {
        w.units
            .push(mk_unit(id as u32, 1, soldier, Vec2 { x, y: 100.0 }));
    }
    let mut p = shot(Vec2 { x: 50.0, y: 100.0 }, Vec2 { x: 600.0, y: 0.0 });
    p.blast = 0.0;
    p.penetration = 3.0;
    w.projectiles.push(p);
    // 2026-12-16 density fix: Soldier radius 8.63 means the first step must
    // reach the first body at x=100 (50 px), then 40 px to each of the rest.
    for step in [50.0, 40.0, 40.0] {
        projectile_hits(&mut w, step / 600.0);
    }
    let hp = |w: &World, i: usize| w.units[i].max_hp - w.units[i].hp;
    assert!((hp(&w, 0) - 100.0).abs() < 1e-3, "first {}", hp(&w, 0));
    // Each pass scales what is left by (pen-density)/pen: 2/3 then 1/2.
    assert!(
        (hp(&w, 1) - 200.0 / 3.0).abs() < 1e-3,
        "second {}",
        hp(&w, 1)
    );
    assert!(
        (hp(&w, 2) - 100.0 / 3.0).abs() < 1e-3,
        "third {}",
        hp(&w, 2)
    );
    assert!(
        w.projectiles.is_empty(),
        "pen 3 must stop on the third body"
    );
}

/// Extracted per-unit density (`c3:21360`, `:6358`): a pen-3 round stops on a
/// Giant (3 > 5 is false) instead of passing through as it did with the
/// hardcoded density 1. Note the audit's pen-1 example was already consumed
/// by the `>` comparison; a round that *would* penetrate needs pen > 1.
/// Shield still adds 2 (`:6360`).
#[test]
fn a_pen_three_round_is_consumed_by_a_dense_body() {
    let mut w = World::new(800.0, 600.0, 7);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Giant"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    let mut p = shot(Vec2 { x: 40.0, y: 100.0 }, Vec2 { x: 600.0, y: 0.0 });
    p.blast = 0.0;
    p.penetration = 3.0;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.1);
    assert!(
        w.projectiles.is_empty(),
        "a pen-3 round penetrated a density-5 Giant"
    );
    assert!(w.units[0].hp < w.units[0].max_hp, "no hit landed");
}

/// A body's density fallback is still the bundle's `density ?? 1` (`c3:6358`);
/// a shield facing the shot adds 2 (`:6360`).
#[test]
fn density_default_and_shield_terms_are_the_bundle_constants() {
    assert_eq!(DEFAULT_DENSITY, 1.0);
    assert_eq!(super::super::projectile_hit::SHIELD_DENSITY, 2.0);
}

/// Extracted blast push/stun (`c3:11159`, `:11236-11243`): both scale with the
/// falloff and the shield multiplier, and push divides by mass.
#[test]
fn push_and_stun_apply_the_extracted_amounts() {
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 120.0, y: 100.0 },
    ));
    w.units[0].hp = 1000.0;
    let b = Blast {
        radius: 50.0,
        min_falloff: 0.2,
        damage: 125.0,
        push: 220.0,
        stun: 0.5,
        noise_radius: 380.0,
        toss_up: 0.0,
        toss_speed: 0.0,
        toss_from: 0.0,
        hat_chance: 0.0,
        plasma: false,
        owner: 0,
    };
    explosion::explode(&mut w, Vec2 { x: 100.0, y: 100.0 }, &b);
    let reach = b.radius + w.units[0].radius;
    let fall = 1.0 - 20.0 / reach;
    let mass = crate::sim::motion::motion_for(w.units[0].def).mass;
    assert!((w.units[0].vel.x - b.push * fall / mass).abs() < 1e-3);
    assert!(w.units[0].vel.y.abs() < 1e-6);
    assert!((w.units[0].stun - b.stun * fall).abs() < 1e-5);
}

/// A plasma bolt bursts on contact instead of passing: the target takes the
/// blast and the bolt is gone (`c3:6341-6354`).
#[test]
fn a_plasma_bolt_bursts_on_contact() {
    let mut w = World::new(800.0, 600.0, 7);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Giant"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    let mut p = shot(Vec2 { x: 40.0, y: 100.0 }, Vec2 { x: 600.0, y: 0.0 });
    p.blast = 30.0;
    p.plasma = true;
    p.penetration = 9.0;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.1);
    assert!(w.projectiles.is_empty(), "plasma kept flying");
    assert!(w.units[0].hp < w.units[0].max_hp, "no burst damage");
}

/// A grenade with relights left scatters and flies again; with none it bursts.
#[test]
fn a_grenade_relights_then_bursts() {
    let mut w = World::new(800.0, 600.0, 7);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Giant"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    let mut p = shot(Vec2 { x: 260.0, y: 300.0 }, Vec2 { x: 100.0, y: 0.0 });
    p.life = 0.01;
    p.max_life = 1.0;
    p.bounces = 1;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.02);
    assert_eq!(w.projectiles[0].bounces, 0);
    assert!(w.projectiles[0].alive, "a relight must keep it alive");
    assert!((w.projectiles[0].max_life - 0.4).abs() < 1e-5);
    // Second expiry: no relights left, so it bursts.
    w.projectiles[0].life = 0.01;
    projectile_hits(&mut w, 0.02);
    assert!(w.projectiles.is_empty(), "spent grenade not gone");
    assert!(
        w.units[0].hp < w.units[0].max_hp,
        "no burst on the last expiry"
    );
}
