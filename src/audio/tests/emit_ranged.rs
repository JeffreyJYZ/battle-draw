//! Emitter-driven tests for the ranged impacts: `projectile_hits` must start the
//! hit, the arrow and the ricochet voice with the reference's own magnitudes.

use super::emit::{arena, drain, fat_rat, gain, in_level, unit};
use crate::audio::presets::Preset;
use crate::sim::projectile_step;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{self, Projectile};
use crate::types::Vec2;

/// A shot crossing the arena centre left to right in one 1/60 s tick.
fn shot(owner: i32, damage: f32) -> Projectile {
    Projectile {
        pos: Vec2 { x: 80.0, y: 300.0 },
        vel: Vec2 { x: 6_000.0, y: 0.0 },
        damage,
        team: 0,
        alive: true,
        life: 1.0,
        max_life: 1.0,
        penetration: 1.0,
        passed: -1,
        owner,
        ..Projectile::default()
    }
}

/// A body hit emits `BulletHit` sized `damage / 30` (`c3:6400-6406`), and an
/// arrow hit emits `ArrowHit`, which is the Arrow preset.
#[test]
fn ranged_impacts_sound_as_the_hit_and_an_arrow_as_the_arrow() {
    let mut w = arena(vec![unit("Soldier", 0, 30.0), fat_rat()]);
    w.projectiles.push(shot(0, 30.0));
    projectile_step::projectile_hits(&mut w, 1.0 / 60.0);
    let m = drain(&mut w);
    assert_eq!(m.started_voices().last().unwrap().preset, Preset::Hit);
    assert!(in_level(gain(&m), 0.25, 1.0), "impact {}", gain(&m));

    // 2026-12-16 stats/projectile/density/plague/morale fix: an arrow now
    // follows `ft` and resolves only when its life expires, at the endpoint
    // (`c3:3822-3854`), not on the segment it crosses. Aim this shot at the
    // rat's own x with a life that ends on this tick; the voice assertion is
    // unchanged.
    let mut w = arena(vec![unit("Archer", 0, 30.0), fat_rat()]);
    let mut arrow = shot(0, 30.0);
    arrow.vel.x = 3_600.0;
    arrow.life = 1.0 / 60.0;
    arrow.max_life = 1.0 / 60.0;
    w.projectiles.push(arrow);
    projectile_step::projectile_hits(&mut w, 1.0 / 60.0);
    let m = drain(&mut w);
    assert_eq!(m.started_voices().last().unwrap().preset, Preset::Arrow);
    // `c3:7213` gives `arrow-hit` its own `v(0.16,2,2,0.12)` row (`c3:7528`).
    assert!(in_level(gain(&m), 0.16, 1.0), "arrow {}", gain(&m));
}

/// A shot stopped by a wall ricochets at size 0.6 (`c3:6411`); the bundle folds
/// that size into the arm's `l(...)` gain (`min(1, n + 0.2)`), so our direct Hit
/// route carries it in gain (`c3:7459-7462`), not in a rate.
#[test]
fn a_wall_stop_ricochets() {
    let mut w = arena(vec![unit("Soldier", 0, 30.0)]);
    w.terrains.push(world::mk_terrain(
        TerrainKind::Wall,
        Vec2 { x: 180.0, y: 300.0 },
        20.0,
    ));
    w.projectiles.push(shot(0, 30.0));
    projectile_step::projectile_hits(&mut w, 1.0 / 60.0);
    let m = drain(&mut w);
    assert_eq!(m.started_voices().last().unwrap().preset, Preset::Hit);
    // `c3:7210` gives hit-solid `v(0.15,2,2,0.12)` on the `e < 0` arm (`:7461`).
    assert!(in_level(gain(&m), 0.15, 0.8), "ricochet {}", gain(&m));
}
