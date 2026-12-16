//! Per-unit water pace: the declared table beats the retired global factor.
//!
//! Split from `battle_tests_terrain.rs` to keep each file inside the line cap.

use super::*;
use crate::sim::fmath::Det;
use crate::sim::terrain::TerrainKind;
use crate::sim::{terrain_hazards, world};

#[test]
fn the_per_unit_water_pace_beats_the_global_default() {
    // The Alligator carries its own `waterPace: 1.5` (`c3e6031:2104`), so water
    // does not slow it at all, unlike the Soldier's size-based wade.
    let mut w = world::World::new(600.0, 600.0, 1);
    w.units.push(world::mk_unit(
        0,
        0,
        defs::index_of("Alligator"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.terrains.push(world::mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 100.0, y: 100.0 },
        60.0,
    ));
    w.rebuild_water();
    terrain_hazards::apply(&mut w);
    assert_eq!(w.units[0].water_pace, 1.5);
}

#[test]
fn ice_keeps_a_unit_sliding() {
    let mut w = world::World::new(600.0, 600.0, 1);
    w.units.push(world::mk_unit(
        0,
        0,
        defs::index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units[0].vel = Vec2 { x: 100.0, y: 0.0 };
    // Ice is only frozen ground over water (`frozenAt` needs level >= 0.05,
    // `c3e6031.pretty.js:12019-12026`).
    w.terrains.push(world::mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 100.0, y: 100.0 },
        120.0,
    ));
    w.terrains.push(world::mk_terrain(
        TerrainKind::Ice,
        Vec2 { x: 100.0, y: 100.0 },
        60.0,
    ));
    w.rebuild_water();
    let wet_speed = |w: &mut world::World| {
        terrain_hazards::apply(w);
        (w.units[0].vel.x.det_powi(2) + w.units[0].vel.y.det_powi(2)).sqrt()
    };
    let before = w.units[0].vel.x;
    let after = wet_speed(&mut w);
    assert!(
        after > 0.0 && after < before,
        "ice must keep sliding: {after}"
    );
}

#[test]
fn barrel_dies_when_stepped_on() {
    let mut w = world::World::new(600.0, 600.0, 1);
    w.units.push(world::mk_unit(
        0,
        0,
        defs::index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.terrains.push(world::mk_terrain(
        TerrainKind::Barrel,
        Vec2 { x: 100.0, y: 100.0 },
        9.0,
    ));
    let before = w.units[0].hp;
    // Re-recorded 2026-12-16 for the fixed-3.5 s Barrel fuse slice: the first
    // pass arms on touch, then 211 more passes run the fuse out. Nothing was
    // relaxed; the barrel must still be consumed and still do blast damage.
    for _ in 0..212 {
        terrain_hazards::apply(&mut w);
    }
    assert!(
        !w.terrains.iter().any(|t| t.kind == TerrainKind::Barrel),
        "barrel not consumed"
    );
    assert!(w.units[0].hp < before, "barrel blast did no damage");
}

#[test]
fn banana_reverses_a_fast_unit() {
    let mut w = world::World::new(600.0, 600.0, 1);
    w.units.push(world::mk_unit(
        0,
        0,
        defs::index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units[0].vel = Vec2 { x: 120.0, y: 0.0 };
    w.terrains.push(world::mk_terrain(
        TerrainKind::Banana,
        Vec2 { x: 100.0, y: 100.0 },
        10.0,
    ));
    terrain_hazards::apply(&mut w);
    assert!(w.units[0].vel.x < 0.0, "slip did not reverse");
}

#[test]
fn wall_keeps_a_unit_out() {
    let mut w = world::World::new(600.0, 600.0, 1);
    w.units.push(world::mk_unit(
        0,
        0,
        defs::index_of("Soldier"),
        Vec2 { x: 100.5, y: 100.0 },
    ));
    w.terrains.push(world::mk_terrain(
        TerrainKind::Wall,
        Vec2 { x: 100.0, y: 100.0 },
        14.0,
    ));
    terrain_hazards::apply(&mut w);
    let d =
        ((w.units[0].pos.x - 100.0).det_powi(2) + (w.units[0].pos.y - 100.0).det_powi(2)).sqrt();
    assert!(d >= 14.0, "unit still inside the wall at {d}");
}
