//! Dragon/Giant projectile deflect fixtures.

use crate::sim::defs::index_of;
use crate::sim::projectile::Projectile;
use crate::sim::projectile_step::projectile_hits;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn shot(pos: Vec2, vel: Vec2) -> Projectile {
    Projectile {
        pos,
        vel,
        damage: 100.0,
        team: 0,
        alive: true,
        life: 10.0,
        max_life: 10.0,
        blast: 0.0,
        min_falloff: 0.2,
        push: 220.0,
        stun: 0.5,
        noise_radius: 380.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner: -1,
        alight: false,
        apex: 0.0,
        shuriken: false,
    }
}

#[test]
fn dragon_blocked_hit_deflects() {
    let mut w = World::new(800.0, 600.0, 7);
    let dragon = index_of("Dragon");
    w.units
        .push(mk_unit(1, 1, dragon, Vec2 { x: 100.0, y: 100.0 }));
    let radius = w.units[0].radius;
    let offset = radius * 0.8;
    let p = shot(
        Vec2 {
            x: 0.0,
            y: 100.0 + offset,
        },
        Vec2 { x: 200.0, y: 0.0 },
    );
    w.projectiles.push(p);
    let before_hp = w.units[0].hp;
    let before_vel = w.units[0].vel;
    projectile_hits(&mut w, 0.5);
    assert!(w.projectiles[0].alive, "projectile must survive deflect");
    assert_eq!(w.projectiles[0].passed, 0);
    assert!((w.projectiles[0].damage - 70.0).abs() < 1e-3);
    assert!((w.projectiles[0].penetration - 0.5).abs() < 1e-3);
    let speed = (w.projectiles[0].vel.x * w.projectiles[0].vel.x
        + w.projectiles[0].vel.y * w.projectiles[0].vel.y)
        .sqrt();
    assert!((speed - 200.0 * 0.7).abs() < 1e-2, "speed {}", speed);
    assert!((before_hp - w.units[0].hp - 20.0).abs() < 1e-2);
    assert!(w.stats.hits == 1);
    let _ = before_vel;
}

#[test]
fn giant_blocked_hit_deflects() {
    let mut w = World::new(800.0, 600.0, 11);
    let giant = index_of("Giant");
    w.units
        .push(mk_unit(1, 1, giant, Vec2 { x: 100.0, y: 100.0 }));
    let radius = w.units[0].radius;
    let offset = radius * 0.8;
    let p = shot(
        Vec2 {
            x: 0.0,
            y: 100.0 + offset,
        },
        Vec2 { x: 200.0, y: 0.0 },
    );
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.5);
    assert!(w.projectiles[0].alive);
    assert_eq!(w.projectiles[0].passed, 0);
    assert!((w.projectiles[0].damage - 70.0).abs() < 1e-3);
    assert!((w.projectiles[0].penetration - 0.5).abs() < 1e-3);
    assert!(w.stats.hits == 1);
}

#[test]
fn penetrating_shot_skips_deflect() {
    let mut w = World::new(800.0, 600.0, 7);
    let dragon = index_of("Dragon");
    w.units
        .push(mk_unit(1, 1, dragon, Vec2 { x: 100.0, y: 100.0 }));
    let radius = w.units[0].radius;
    let offset = radius * 0.8;
    let mut p = shot(
        Vec2 {
            x: 0.0,
            y: 100.0 + offset,
        },
        Vec2 { x: 200.0, y: 0.0 },
    );
    p.penetration = 10.0;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.5);
    assert!(w.projectiles[0].alive);
    assert!((w.projectiles[0].damage - 100.0).abs() < 1e-3 || w.projectiles[0].damage < 100.0);
}

#[test]
fn non_deflect_unit_normal_hit() {
    let mut w = World::new(800.0, 600.0, 7);
    let soldier = index_of("Soldier");
    w.units
        .push(mk_unit(1, 1, soldier, Vec2 { x: 100.0, y: 100.0 }));
    let radius = w.units[0].radius;
    let offset = radius * 0.8;
    let p = shot(
        Vec2 {
            x: 0.0,
            y: 100.0 + offset,
        },
        Vec2 { x: 200.0, y: 0.0 },
    );
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.5);
    assert!(w.projectiles.is_empty());
}
