//! Ripple sources other than a fast body, driven through a real `Battle::tick`:
//! a splash puff and a bursting bolt each bump the water's height field
//! (`makeRipples`, `c3e6031.pretty.js:28015-28035`).

use super::*;
use crate::sim::dust::DustKind;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{Projectile, mk_terrain, mk_unit};

fn started(seed: u64) -> battle::Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, seed);
    b.started = true;
    b
}

/// The peak the surface reaches in `ticks` ticks.
fn peak_after(b: &mut battle::Battle, ticks: usize) -> f32 {
    for _ in 0..ticks {
        b.tick(1.0 / 60.0);
    }
    b.world
        .water
        .ripple()
        .expect("the battle runs no ripple")
        .peak()
}

#[test]
fn a_landing_splash_ripples_the_surface() {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = started(5);
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Water, at, 120.0));
    b.world.rebuild_water();
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), at);
    u.z = 10.0;
    // Stunned: it falls straight down instead of walking out of the pool.
    u.stun = 10.0;
    b.world.units.push(u);
    for _ in 0..30 {
        b.tick(1.0 / 60.0);
        if b.world.units[0].z <= 0.0 {
            break;
        }
    }
    let puff = b.world.dust.get(0).expect("the landing raised no puff");
    assert_eq!(puff.kind, DustKind::Splash, "deep water must splash");
    assert!(
        peak_after(&mut b, 2) > 0.0,
        "the splash left the surface flat"
    );
}

#[test]
fn a_bursting_bolt_ripples_the_surface() {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = started(7);
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Water, at, 120.0));
    b.world.rebuild_water();
    // A plasma bolt (the Mage's) expiring over the middle of the pond.
    b.world.projectiles.push(Projectile {
        pos: at,
        vel: Vec2 { x: 0.0, y: 0.0 },
        damage: 20.0,
        team: 0,
        alive: true,
        life: 0.01,
        max_life: 0.01,
        blast: 30.0,
        min_falloff: 0.2,
        push: 170.0,
        stun: 0.3,
        noise_radius: 0.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: true,
        trail: 0.0,
        owner: -1,
    });
    assert!(b.world.projectiles.len() == 1);
    assert!(
        peak_after(&mut b, 3) > 0.0,
        "the bolt burst left the surface flat"
    );
    assert!(b.world.projectiles.is_empty(), "the bolt never burst");
}

#[test]
fn a_dry_burst_raises_no_ripple() {
    let mut b = started(9);
    b.world.attach_ripple();
    b.world.projectiles.push(Projectile {
        pos: Vec2 { x: 400.0, y: 360.0 },
        vel: Vec2 { x: 0.0, y: 0.0 },
        damage: 20.0,
        team: 0,
        alive: true,
        life: 0.01,
        max_life: 0.01,
        blast: 30.0,
        min_falloff: 0.2,
        push: 170.0,
        stun: 0.3,
        noise_radius: 0.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: true,
        trail: 0.0,
        owner: -1,
    });
    assert_eq!(peak_after(&mut b, 3), 0.0);
}
