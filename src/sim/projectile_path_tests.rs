//! Production tests for the bundle's two dedicated projectile paths.
//!
//! Every assertion would fail against the old single swept hit: a flame used
//! to damage the Dragon, and an arrow used to hit the bystander it crossed.

use super::defs::index_of;
use super::projectile::Projectile;
use super::projectile_flame;
use super::projectile_step::projectile_hits;
use super::world::{World, mk_terrain, mk_unit};
use crate::sim::terrain::TerrainKind;
use crate::types::Vec2;

fn shot(pos: Vec2, vel: Vec2, owner: i32) -> Projectile {
    Projectile {
        pos,
        vel,
        damage: 2.0,
        team: 0,
        alive: true,
        life: 0.5,
        max_life: 0.5,
        blast: 0.0,
        min_falloff: 0.0,
        push: 0.0,
        stun: 0.0,
        noise_radius: 0.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner,
        alight: false,
        apex: 0.0,
        shuriken: false,
    }
}

fn field() -> World {
    World::new(800.0, 600.0, 3)
}

#[test]
fn flame_leaves_a_zero_flammability_dragon_untouched() {
    let mut w = field();
    w.units.push(mk_unit(
        0,
        0,
        index_of("Flamethrower"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Dragon"),
        Vec2 { x: 160.0, y: 100.0 },
    ));
    let before = w.units[1].hp;
    w.projectiles.push(shot(
        Vec2 { x: 100.0, y: 100.0 },
        Vec2 { x: 300.0, y: 0.0 },
        0,
    ));
    projectile_hits(&mut w, 0.2);
    assert_eq!(
        w.units[1].hp, before,
        "a non-flammable body took flame damage"
    );
}

#[test]
fn flame_damps_velocity_and_hits_a_flammable_body() {
    let mut w = field();
    w.units.push(mk_unit(
        0,
        0,
        index_of("Flamethrower"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    // The Ant's near edge must lie inside `radius + j` (c3:3642-3643), which
    // for this j=0 flame ends 5.2 px past the damped endpoint at x=130.
    w.units
        .push(mk_unit(1, 1, index_of("Ant"), Vec2 { x: 134.0, y: 100.0 }));
    let hp = w.units[1].hp;
    w.projectiles.push(shot(
        Vec2 { x: 100.0, y: 100.0 },
        Vec2 { x: 300.0, y: 0.0 },
        0,
    ));
    projectile_hits(&mut w, 0.2);
    assert!(w.units[1].hp < hp, "a flammable body took no flame damage");
    let p = &w.projectiles[0];
    assert!((p.vel.x - 150.0).abs() < 1e-3, "damping: {}", p.vel.x);
}

#[test]
fn a_flame_stops_at_a_wall() {
    let mut w = field();
    w.units.push(mk_unit(
        0,
        0,
        index_of("Flamethrower"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.terrains.push(mk_terrain(
        TerrainKind::Wall,
        Vec2 { x: 140.0, y: 100.0 },
        14.0,
    ));
    w.projectiles.push(shot(
        Vec2 { x: 100.0, y: 100.0 },
        Vec2 { x: 300.0, y: 0.0 },
        0,
    ));
    projectile_hits(&mut w, 0.2);
    assert!(w.projectiles.is_empty(), "flame crossed a wall");
}

#[test]
fn an_arrow_ignores_a_bystander_and_hits_at_its_endpoint() {
    let mut w = field();
    w.units.push(mk_unit(
        0,
        0,
        index_of("Archer"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 150.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        2,
        1,
        index_of("Soldier"),
        Vec2 { x: 250.0, y: 100.0 },
    ));
    let (bystander, target) = (w.units[1].hp, w.units[2].hp);
    let mut p = shot(Vec2 { x: 100.0, y: 100.0 }, Vec2 { x: 600.0, y: 0.0 }, 0);
    p.damage = 45.0;
    p.life = 0.25;
    p.max_life = 0.25;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.25);
    assert_eq!(w.units[1].hp, bystander, "crossed bystander was hit");
    assert!(w.units[2].hp < target, "body at the final point was missed");
}

#[test]
fn an_arrow_still_flying_resolves_nothing() {
    let mut w = field();
    w.units.push(mk_unit(
        0,
        0,
        index_of("Archer"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 340.0, y: 100.0 },
    ));
    let hp = w.units[1].hp;
    let mut p = shot(Vec2 { x: 100.0, y: 100.0 }, Vec2 { x: 600.0, y: 0.0 }, 0);
    p.damage = 45.0;
    p.life = 1.0;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.25);
    assert_eq!(w.units[1].hp, hp, "arrow resolved before its life ended");
    assert!(w.projectiles[0].alive, "a live arrow was removed");
}

#[test]
fn flame_damping_constant_matches_the_bundle() {
    assert!((projectile_flame::VELOCITY_DAMP - 2.5).abs() < 1e-6); // c3:3570
}
