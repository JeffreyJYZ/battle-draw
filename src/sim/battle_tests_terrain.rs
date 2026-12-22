//! Terrain creation from a drawing, and a unit interacting with each hazard.

use super::*;
use crate::sim::terrain::{self, TerrainKind};
use crate::sim::{terrain_hazards, world};

/// One horizontal terrain stroke across `y`, drawn in the middle of the field.
fn terrain_stroke(brush: u32, x0: f32, x1: f32, y: f32, width: f32) -> Stroke {
    Stroke {
        points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
        width,
        brush,
    }
}

#[test]
fn a_terrain_brush_in_the_drawing_creates_terrain() {
    let mut left = line(defs::index_of("Soldier") as u32);
    left.strokes
        .push(terrain_stroke(22, 400.0, 900.0, 200.0, 14.0)); // Wall
    left.strokes
        .push(terrain_stroke(25, 500.0, 800.0, 500.0, 8.0)); // Mines
    let right = line(defs::index_of("Soldier") as u32);
    let b = battle::Battle::new_normal(&left, &right, 3);
    assert!(!b.world.terrains.is_empty(), "w.terrains stayed empty");
    let walls = b
        .world
        .terrains
        .iter()
        .filter(|t| t.kind == TerrainKind::Wall)
        .count();
    let mines = b
        .world
        .terrains
        .iter()
        .filter(|t| t.kind == TerrainKind::Mines)
        .count();
    assert!(walls > 0 && mines > 0, "walls {walls} mines {mines}");
}

#[test]
fn a_unit_walks_onto_mines_and_takes_damage() {
    let mut w = world::World::new(600.0, 600.0, 1);
    w.units.push(world::mk_unit(
        0,
        0,
        defs::index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    // The trigger radius is MINE_R (9.45), so the mine has to sit under the
    // body, not beside it, to arm.
    w.terrains.push(world::mk_terrain(
        TerrainKind::Mines,
        Vec2 { x: 101.0, y: 100.0 },
        terrain::MINE_RADIUS,
    ));
    let hp0 = w.units[0].hp;
    // Re-recorded 2026-12-16 for the Mine arm fuse
    // (`docs/reports/2026-12-16-mine-fuse-fixes.md`): the first pass arms with
    // `m = 0.4` (`c3:20037`) and the 24 fuse ticks finish on pass 25. The
    // damage and consumption assertions are unchanged.
    for _ in 0..25 {
        terrain_hazards::apply(&mut w);
    }
    assert!(w.units[0].hp < hp0, "mine did no damage");
    assert!(
        !w.terrains.iter().any(|t| t.kind == TerrainKind::Mines),
        "a triggered mine must be consumed"
    );
}

/// The mine body gate is `z <= 0 && vz <= 0` (`c3:20071-20072`), so a body at
/// z = 0 with vz > 0 (the first tick of a hop) does not press the plate at all:
/// no arm, no fuse, no explosion. Re-recorded 2026-12-16 for the Mine arm fuse
/// (`docs/reports/2026-12-16-mine-fuse-fixes.md`): the old pin cited the stale
/// `c3:1679` guard and expected an explosion on contact, which is neither the
/// bundle's gate nor the 0.4 s fuse. This is a correction to the bundle, not a
/// relaxation: the assertion is stronger (the mine must still be there after
/// 25 passes). The 25 ticks also prove the fuse never started.
#[test]
fn a_body_starting_a_hop_does_not_arm_a_mine() {
    let mut w = world::World::new(600.0, 600.0, 1);
    w.units.push(world::mk_unit(
        0,
        0,
        defs::index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units[0].z = 0.0;
    w.units[0].vz = 100.0;
    w.terrains.push(world::mk_terrain(
        TerrainKind::Mines,
        Vec2 { x: 101.0, y: 100.0 },
        terrain::MINE_RADIUS,
    ));
    let hp0 = w.units[0].hp;
    for _ in 0..25 {
        crate::sim::blasts::apply_mines(&mut w);
    }
    assert_eq!(
        w.units[0].hp, hp0,
        "the rising body armed and blasted the mine"
    );
    assert!(
        w.terrains.iter().any(|t| t.kind == TerrainKind::Mines),
        "the rising body consumed the mine"
    );
    assert_eq!(
        (0..w.sounds.written())
            .filter(|&s| w.sounds.kind_name(s).as_deref() == Some("MineArm"))
            .count(),
        0,
        "the rising body emitted MineArm"
    );
}

#[test]
fn water_slows_a_unit_over_a_tick() {
    let mut w = world::World::new(600.0, 600.0, 1);
    w.units.push(world::mk_unit(
        0,
        0,
        defs::index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.terrains.push(world::mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 100.0, y: 100.0 },
        40.0,
    ));
    w.rebuild_water();
    terrain_hazards::apply(&mut w);
    // A Soldier declares no `waterPace`, so it takes the extracted size-based
    // wade (`c3e6031:12135-12141`), not a global 0.6.
    let pace = w.units[0].water_pace;
    assert!((0.35..1.0).contains(&pace), "wade pace {pace}");
    let depth = w.depth_at(Vec2 { x: 100.0, y: 100.0 });
    assert!(
        (pace - terrain_hazards::wade_pace(defs::index_of("Soldier"), 8.63, depth)).abs() < 1e-6,
        "the wade is the extracted size formula"
    );
    assert!(
        (pace - terrain::WATER_PACE).abs() > 1e-6,
        "the retired global 0.6 must not be what a unit gets"
    );
    // Moving through it travels less than on dry ground over the same ticks.
    w.units[0].vel = Vec2 { x: 120.0, y: 0.0 };
    let x0 = w.units[0].pos.x;
    for _ in 0..10 {
        w.units[0].pos.x += w.units[0].vel.x * (1.0 / 60.0) * pace;
    }
    let wet = w.units[0].pos.x - x0;
    let dry = 120.0 * (10.0 / 60.0);
    assert!(wet < dry * 0.9, "wet {wet} dry {dry}");
}
