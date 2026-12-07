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
    terrain_hazards::apply(&mut w);
    assert!(w.units[0].hp < hp0, "mine did no damage");
    assert!(
        !w.terrains.iter().any(|t| t.kind == TerrainKind::Mines),
        "a triggered mine must be consumed"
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
    terrain_hazards::apply(&mut w);
    assert!((w.units[0].water_pace - terrain::WATER_PACE).abs() < 1e-6);
    // Moving through it travels less than on dry ground over the same ticks.
    let pace = w.units[0].water_pace;
    w.units[0].vel = Vec2 { x: 120.0, y: 0.0 };
    let x0 = w.units[0].pos.x;
    for _ in 0..10 {
        w.units[0].pos.x += w.units[0].vel.x * (1.0 / 60.0) * pace;
    }
    let wet = w.units[0].pos.x - x0;
    let dry = 120.0 * (10.0 / 60.0);
    assert!(wet < dry * 0.9, "wet {wet} dry {dry}");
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
    w.terrains.push(world::mk_terrain(
        TerrainKind::Ice,
        Vec2 { x: 100.0, y: 100.0 },
        60.0,
    ));
    let wet_speed = |w: &mut world::World| {
        terrain_hazards::apply(w);
        (w.units[0].vel.x.powi(2) + w.units[0].vel.y.powi(2)).sqrt()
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
    terrain_hazards::apply(&mut w);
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
    let d = ((w.units[0].pos.x - 100.0).powi(2) + (w.units[0].pos.y - 100.0).powi(2)).sqrt();
    assert!(d >= 14.0, "unit still inside the wall at {d}");
}
