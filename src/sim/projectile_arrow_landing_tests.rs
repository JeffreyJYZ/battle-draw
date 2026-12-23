//! Landing arm of the arrow's `ft` path (`c3:3907-3910`), driven through the
//! production `step`: over deep water a Splash sound and one Splash puff with
//! a ripple; on dry ground the old ArrowHit at 0.5 and no puff. The magnitudes
//! below are local oracles, not the production constants, so a size regression
//! is caught instead of mirrored.

use super::*;
use crate::sim::dust::DustKind;
use crate::sim::projectile::Projectile;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::mk_terrain;
use crate::types::Vec2;

/// `c3:3908` and `:3910`.
const SPLASH_SIZE: f32 = 0.6;
/// `c3:3908`.
const HIT_SIZE: f32 = 0.5;

fn at() -> Vec2 {
    Vec2 { x: 400.0, y: 300.0 }
}

fn field(water: bool) -> World {
    let mut w = World::new(800.0, 600.0, 3);
    if water {
        w.terrains.push(mk_terrain(TerrainKind::Water, at(), 120.0));
        w.rebuild_water();
        w.attach_ripple();
    }
    w
}

fn spent_arrow(pos: Vec2) -> Projectile {
    Projectile {
        pos,
        vel: Vec2 { x: 0.0, y: 0.0 },
        damage: 2.0,
        team: 0,
        alive: true,
        life: 0.01,
        max_life: 0.01,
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
        owner: -1,
        alight: false,
        apex: 0.0,
        shuriken: false,
    }
}

#[test]
fn a_deep_water_landing_splashes_with_a_puff_and_ripple() {
    let landing = at();
    let mut w = field(true);
    let sound = w.sounds.written();
    let puff = w.dust.written();
    w.projectiles.push(spent_arrow(landing));

    step(&mut w, 0, 0.02);

    assert!(!w.projectiles[0].alive, "the arrow never landed");
    assert_eq!(w.sounds.written() - sound, 1, "landing raised no sound");
    assert_eq!(
        w.sounds.kind_name(sound).as_deref(),
        Some("Splash"),
        "deep landing did not splash"
    );
    assert_eq!(w.sounds.size(sound), Some(SPLASH_SIZE), "splash size");
    assert_eq!(w.dust.written() - puff, 1, "landing raised no puff");
    let request = w.dust.get(puff).expect("no puff recorded");
    assert_eq!(request.kind, DustKind::Splash, "puff is not a splash");
    assert!(
        (request.size - SPLASH_SIZE).abs() < 1e-6,
        "puff size {}",
        request.size
    );
    assert!(
        (request.angle + std::f32::consts::FRAC_PI_2).abs() < 1e-6,
        "puff angle {}",
        request.angle
    );
    assert!(
        (request.x - landing.x).abs() < 1e-3 && (request.y - landing.y).abs() < 1e-3,
        "puff not at the landing point"
    );
    w.water.step_ripple(1.0 / 30.0);
    assert!(
        w.water.ripple().expect("no ripple").peak() > 0.0,
        "the splash left the surface flat"
    );
}

#[test]
fn a_dry_landing_keeps_arrow_hit_and_raises_no_puff() {
    let landing = at();
    let mut w = field(false);
    let sound = w.sounds.written();
    let puff = w.dust.written();
    w.projectiles.push(spent_arrow(landing));

    step(&mut w, 0, 0.02);

    assert!(!w.projectiles[0].alive, "the arrow never landed");
    assert_eq!(w.sounds.written() - sound, 1, "landing raised no sound");
    assert_eq!(
        w.sounds.kind_name(sound).as_deref(),
        Some("ArrowHit"),
        "dry landing lost its ArrowHit"
    );
    assert_eq!(w.sounds.size(sound), Some(HIT_SIZE), "ArrowHit size");
    assert_eq!(w.dust.written(), puff, "dry landing raised a puff");
}
