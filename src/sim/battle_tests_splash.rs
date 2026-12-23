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
        alight: false,
        apex: 0.0,
        shuriken: false,
    });
    assert!(b.world.projectiles.len() == 1);
    assert!(
        peak_after(&mut b, 3) > 0.0,
        "the bolt burst left the surface flat"
    );
    assert!(b.world.projectiles.is_empty(), "the bolt never burst");
}

#[test]
fn a_peel_drifting_onto_water_splashes_once() {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = started(13);
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Water, at, 120.0));
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Banana, at, 16.0));
    b.world.rebuild_water();
    let cursor = b.world.dust.written();
    b.tick(1.0 / 60.0);
    let puff = b.world.dust.get(cursor).expect("the peel raised no splash");
    assert_eq!(puff.kind, DustKind::Splash, "a floating peel is a splash");
    assert!(
        b.world.water.ripple().expect("no ripple").peak() > 0.0,
        "the splash left the surface flat"
    );
    // The bundle only splashes on the frame it starts floating (`:61-64`).
    let after = b.world.dust.written();
    b.tick(1.0 / 60.0);
    assert_eq!(b.world.dust.written(), after, "the peel splashed twice");
}

#[test]
fn a_piranha_bite_splashes_between_the_bodies() {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = started(17);
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Water, at, 120.0));
    b.world.rebuild_water();
    let mut p = mk_unit(0, 0, defs::index_of("Piranha"), at);
    p.state = state::ENGAGE;
    p.state_time = 1.0;
    p.next_think = u64::MAX;
    p.target = Some(1);
    p.react_target = Some(1);
    p.react = 0.0;
    b.world.units.push(p);
    let mut v = mk_unit(
        1,
        1,
        defs::index_of("Soldier"),
        Vec2 {
            x: at.x + 12.0,
            y: at.y,
        },
    );
    v.hp = 1e6;
    v.max_hp = 1e6;
    v.stun = 1e3;
    b.world.units.push(v);
    let cursor = b.world.dust.written();
    let mut bit = false;
    for _ in 0..120 {
        b.tick(1.0 / 60.0);
        if b.world.dust.written() > cursor {
            bit = true;
            break;
        }
    }
    assert!(bit, "the Piranha never splashed a bite");
    let puff = b.world.dust.get(cursor).expect("no bite puff");
    assert_eq!(puff.kind, DustKind::Splash);
    assert!(
        b.world.water.ripple().expect("no ripple").peak() > 0.0,
        "the bite left the surface flat"
    );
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
        alight: false,
        apex: 0.0,
        shuriken: false,
    });
    assert_eq!(peak_after(&mut b, 3), 0.0);
}
