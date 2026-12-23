//! The projectile step's wall fixtures: a lobbed grenade bounces, a bullet
//! stops. Penetration, density, plasma and grenade-expiry fixtures live in
//! `projectile_penetration_tests.rs` so each module stays under the repo's
//! 200-line cap. Every test and assertion is kept intact, including the
//! 2026-12-16 density attribution.

use super::{WALL_RESTITUTION, projectile_hits};
use crate::sim::projectile::Projectile;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain};
use crate::types::Vec2;

pub(super) fn shot(pos: Vec2, vel: Vec2) -> Projectile {
    Projectile {
        pos,
        vel,
        damage: 100.0,
        team: 0,
        alive: true,
        life: 10.0,
        max_life: 10.0,
        blast: 50.0,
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

/// Extracted grenade wall bounce (`c3:3721-3722`): both velocity components
/// reverse and keep half their speed, and the body stays where it was.
#[test]
fn a_lobbed_projectile_bounces_off_a_wall_at_half_speed() {
    let mut w = World::new(800.0, 600.0, 7);
    w.terrains.push(mk_terrain(
        TerrainKind::Wall,
        Vec2 { x: 300.0, y: 300.0 },
        14.0,
    ));
    w.projectiles
        .push(shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 190.0, y: 0.0 }));
    // 0.55 s at 190 px/s puts the next point at x = 304.5, inside the wall box.
    projectile_hits(&mut w, 0.55);
    let p = &w.projectiles[0];
    assert!(p.alive, "a bouncing grenade must survive");
    assert_eq!(p.pos.x, 200.0, "it moved into the wall");
    assert!(
        (p.vel.x + 190.0 * WALL_RESTITUTION).abs() < 1e-4,
        "{}",
        p.vel.x
    );
}

/// A bullet has no wall bounce: the wall stops it (`c3:3663`).
#[test]
fn a_bullet_stops_at_a_wall() {
    let mut w = World::new(800.0, 600.0, 7);
    w.terrains.push(mk_terrain(
        TerrainKind::Wall,
        Vec2 { x: 300.0, y: 300.0 },
        14.0,
    ));
    let mut p = shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 600.0, y: 0.0 });
    p.blast = 0.0;
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.17);
    assert!(w.projectiles.is_empty(), "bullet survived the wall");
}
