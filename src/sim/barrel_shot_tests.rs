//! A shot can set off a barrel: the reference treats a Barrel as a prop unit
//! (`c3e6031.pretty.js:18098-18145`), so a projectile that reaches one runs its
//! `onDeath` blast. The port keeps barrels as terrain, so `projectile_step`
//! arms the barrel it crosses, with the same radius, damage and 0.2 falloff.
//!
//! Re-recorded 2026-12-16 for the fixed-3.5 s Barrel fuse slice and its
//! shot-puncture arm (`docs/reports/2026-12-16-barrel-shot-puncture-fuse.md`):
//! the shot arms the 9 s fuse on impact, a body on the barrel shortens it to
//! the fixed 3.5 s on the first pass, and the blast lands 212 passes later,
//! never on impact. Nothing was relaxed: radius, damage and falloff assertions
//! are unchanged.
//!
//! A mine is a painted terrain prop in the bundle (no `onDeath` unit), so a
//! projectile does not set one off; mines stay contact-only.

use crate::sim::blasts::apply_barrels;
use crate::sim::defs::index_of;
use crate::sim::projectile::Projectile;
use crate::sim::projectile_step::projectile_hits;
use crate::sim::terrain::{MINE_RADIUS, TerrainKind};
use crate::sim::terrain_consts::BARREL_RADIUS;
use crate::sim::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

fn shot(pos: Vec2, vel: Vec2) -> Projectile {
    Projectile {
        pos,
        vel,
        damage: 0.0,
        team: 0,
        alive: true,
        life: 10.0,
        max_life: 10.0,
        blast: 0.0,
        min_falloff: 0.2,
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
fn a_shot_that_reaches_a_barrel_detonates_it() {
    let mut w = World::new(800.0, 600.0, 7);
    let centre = Vec2 { x: 300.0, y: 300.0 };
    w.terrains
        .push(mk_terrain(TerrainKind::Barrel, centre, 9.0));
    // A body on the barrel, one 55 px out, one outside the radius.
    let near = w.units.len();
    w.units
        .push(mk_unit(near as u32, 1, index_of("Soldier"), centre));
    w.units[near].hp = 1e6;
    w.units[near].max_hp = 1e6;
    let mid = w.units.len();
    w.units.push(mk_unit(
        mid as u32,
        1,
        index_of("Soldier"),
        Vec2 {
            x: centre.x + 55.0,
            y: centre.y,
        },
    ));
    w.units[mid].hp = 1e6;
    w.units[mid].max_hp = 1e6;
    let far = w.units.len();
    w.units.push(mk_unit(
        far as u32,
        1,
        index_of("Soldier"),
        Vec2 {
            x: centre.x + BARREL_RADIUS + 50.0,
            y: centre.y,
        },
    ));
    w.units[far].hp = 1e6;
    w.units[far].max_hp = 1e6;

    w.projectiles
        .push(shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 600.0, y: 0.0 }));
    projectile_hits(&mut w, 0.3); // reaches x ~380, crosses the barrel at 300
    // 2026-12-16 fuse re-record: the shot arms the 9 s fuse (`c3:18241`); the
    // first pass decrements it and touch shortens it to the fixed 3.5 s, so
    // 212 passes run it out. Radius/damage/falloff are unchanged.
    for _ in 0..212 {
        apply_barrels(&mut w);
    }

    assert!(
        !w.terrains.iter().any(|t| t.kind == TerrainKind::Barrel),
        "the shot barrel stayed in the world"
    );
    let near_lost = 1e6 - w.units[near].hp;
    let mid_lost = 1e6 - w.units[mid].hp;
    let far_lost = 1e6 - w.units[far].hp;
    assert!(near_lost > 0.0, "the body on the barrel took nothing");
    assert!(
        mid_lost > 0.0 && mid_lost < near_lost,
        "falloff wrong: mid {mid_lost} vs near {near_lost}"
    );
    assert_eq!(far_lost, 0.0, "the blast reached outside its radius");
    assert!(w.projectiles.is_empty(), "projectile survived the barrel");
}

#[test]
fn a_second_shot_finds_the_barrel_gone() {
    let mut w = World::new(800.0, 600.0, 7);
    let centre = Vec2 { x: 300.0, y: 300.0 };
    w.terrains
        .push(mk_terrain(TerrainKind::Barrel, centre, 9.0));
    let body = w.units.len();
    w.units
        .push(mk_unit(body as u32, 1, index_of("Soldier"), centre));
    w.units[body].hp = 1e6;
    w.units[body].max_hp = 1e6;

    // First shot arms the 9 s fuse; the first pass shortens it to fixed 3.5 s,
    // so 212 passes run it out.
    w.projectiles
        .push(shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 600.0, y: 0.0 }));
    projectile_hits(&mut w, 0.3);
    for _ in 0..212 {
        apply_barrels(&mut w);
    }
    assert!(!w.terrains.iter().any(|t| t.kind == TerrainKind::Barrel));

    let hp_after_first = w.units[body].hp;
    // Second shot: no barrel, so the body keeps its HP.
    w.projectiles
        .push(shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 600.0, y: 0.0 }));
    projectile_hits(&mut w, 0.3);
    assert_eq!(
        w.units[body].hp, hp_after_first,
        "a second shot blasted with no barrel"
    );
}

#[test]
fn a_shot_outside_the_barrel_radius_does_nothing() {
    let mut w = World::new(800.0, 600.0, 7);
    let centre = Vec2 { x: 300.0, y: 300.0 };
    w.terrains
        .push(mk_terrain(TerrainKind::Barrel, centre, 9.0));
    // Shot passes 100 px above the barrel.
    w.projectiles
        .push(shot(Vec2 { x: 200.0, y: 400.0 }, Vec2 { x: 600.0, y: 0.0 }));
    projectile_hits(&mut w, 0.3);
    assert!(
        w.terrains.iter().any(|t| t.kind == TerrainKind::Barrel),
        "a distant shot detonated the barrel"
    );
    assert!(!w.projectiles.is_empty(), "projectile should keep flying");
}

#[test]
fn a_shot_does_not_set_off_a_mine() {
    let mut w = World::new(800.0, 600.0, 7);
    let centre = Vec2 { x: 300.0, y: 300.0 };
    w.terrains
        .push(mk_terrain(TerrainKind::Mines, centre, MINE_RADIUS));
    let body = w.units.len();
    w.units
        .push(mk_unit(body as u32, 1, index_of("Soldier"), centre));
    w.units[body].hp = 1e6;
    w.units[body].max_hp = 1e6;

    w.projectiles
        .push(shot(Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 600.0, y: 0.0 }));
    projectile_hits(&mut w, 0.3);
    assert!(
        w.terrains.iter().any(|t| t.kind == TerrainKind::Mines),
        "a shot set off a mine"
    );
}
