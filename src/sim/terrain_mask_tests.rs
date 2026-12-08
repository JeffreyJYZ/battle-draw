//! The water mask: the depth ramp, its determinism, and a bench.

use super::*;
use crate::sim::snapshot::Snapshot;
use crate::sim::terrain::{Shape, Terrain, TerrainKind};
use crate::sim::terrain_consts::ICE_HP;
use crate::sim::terrain_ice::{ICE_BLAST_DAMAGE, ICE_BLAST_MIN, harm_ice};
use crate::sim::world::World;
use crate::types::Vec2;
use std::time::Instant;

fn water(pos: Vec2, radius: f32) -> Terrain {
    Terrain {
        kind: TerrainKind::Water,
        pos,
        radius,
        hp: 0.0,
        shape: Shape::Circle,
        afloat: false,
    }
}

fn ice(pos: Vec2, hp: f32) -> Terrain {
    Terrain {
        kind: TerrainKind::Ice,
        pos,
        radius: 20.0,
        hp,
        shape: Shape::Circle,
        afloat: false,
    }
}

#[test]
fn a_water_terrain_exposes_a_depth_field_that_varies_across_the_mask() {
    let t = water(Vec2 { x: 64.0, y: 64.0 }, 60.0);
    let c = t.water_cells().expect("water must expose a depth field");
    assert!(c.cols > 2 && c.rows > 2, "a {}x{} field", c.cols, c.rows);
    assert_eq!(c.level.len(), c.cols as usize * c.rows as usize);
    assert_eq!(c.wet.len(), c.level.len());
    assert_eq!(c.deep.len(), c.level.len());
    // The rim is a shore and the middle the deep: the ramp is not one value.
    let mid = (c.rows as usize / 2) * c.cols as usize + c.cols as usize / 2;
    assert!(
        c.level_at(mid) >= 0.99,
        "centre {} is not deep",
        c.level_at(mid)
    );
    assert!(c.level[0] < 0.5, "corner {} is not a shore", c.level[0]);
    let lo = c.level.iter().copied().fold(f32::MAX, f32::min);
    let hi = c.deepest();
    assert!(hi - lo > 0.5, "ramp spread {}", hi - lo);
    // And the green channel the shader mixes band to deep by is not flat.
    let dlo = c.deep.iter().copied().fold(f32::MAX, f32::min);
    let dhi = c.deep.iter().copied().fold(f32::MIN, f32::max);
    assert!(dhi > dlo, "deep channel flat at {dhi}");
}

#[test]
fn the_depth_ramp_is_the_bundles_level_formula() {
    // `o[t] > 2 ? h : l * (0.5 + 0.5 * o[t] / 2)` (`c3e6031.pretty.js:12129`).
    assert_eq!(level_of(0), 0.0);
    assert_eq!(level_of(3), 1.0);
    assert!((level_of(1) - 0.3375).abs() < 1e-6);
    assert!((level_of(2) - SHALLOW_LEVEL).abs() < 1e-6);
}

#[test]
fn the_depth_field_is_deterministic_from_the_seed() {
    let run = || {
        let mut w = World::new(1280.0, 720.0, 42);
        w.terrains.push(water(Vec2 { x: 300.0, y: 260.0 }, 60.0));
        w.rebuild_water();
        let mut s = Snapshot::default();
        s.rebuild(&w);
        s.terrains[0].water.clone()
    };
    let first = run();
    let cells = first.as_ref().expect("the snapshot dropped the depth");
    assert!(cells.deepest() > 0.0);
    assert_eq!(first, run(), "the same seed gave a different field");
}

#[test]
fn only_the_fluid_kinds_carry_a_mask() {
    let w = water(Vec2 { x: 10.0, y: 10.0 }, 20.0);
    let i = ice(Vec2 { x: 10.0, y: 10.0 }, ICE_HP);
    assert!(w.ice_sheet(&[]).is_none());
    assert!(i.water_cells().is_none());
    assert!(w.water_cells().is_some());
    assert!(i.ice_sheet(&[]).is_some());
}

#[test]
fn an_ice_blast_still_reaches_through_the_aggregate_harm() {
    let mut sheet = ice(Vec2 { x: 200.0, y: 200.0 }, ICE_HP);
    let at = Vec2 { x: 230.0, y: 200.0 };
    assert!(harm_ice(
        &mut sheet,
        at,
        40.0,
        ICE_BLAST_DAMAGE,
        ICE_BLAST_MIN
    ));
    assert!(sheet.hp < ICE_HP);
    assert!(!harm_ice(
        &mut sheet,
        Vec2 { x: 0.0, y: 0.0 },
        4.0,
        1.0,
        0.0
    ));
}

#[test]
fn a_rebuild_keeps_the_water_ripple_running() {
    let mut w = World::new(256.0, 256.0, 1);
    w.terrains.push(water(Vec2 { x: 100.0, y: 100.0 }, 24.0));
    w.rebuild_water();
    w.water = std::mem::take(&mut w.water).with_ripple(256.0, 256.0);
    w.water.splat(Vec2 { x: 100.0, y: 100.0 }, 8.0, 1.0);
    w.water.step_ripple(0.0);
    let peak = w
        .water
        .ripple()
        .expect("the ripple was not attached")
        .peak();
    assert!(peak > 0.0, "the splat did not land");
    w.rebuild_water();
    assert_eq!(
        w.water
            .ripple()
            .expect("the rebuild dropped the ripple")
            .peak(),
        peak,
        "the rebuild reset the ripple"
    );
}

#[test]
#[ignore]
fn bench_terrain_masks() {
    let fields: Vec<Terrain> = (0..400)
        .map(|k| {
            let p = Vec2 {
                x: (k as f32 * 37.0) % 1280.0,
                y: (k as f32 * 23.0) % 720.0,
            };
            water(p, 20.0)
        })
        .collect();
    let sheets: Vec<Terrain> = (0..400)
        .map(|k| {
            let p = Vec2 {
                x: (k as f32 * 53.0) % 1280.0,
                y: (k as f32 * 29.0) % 720.0,
            };
            ice(p, ICE_HP * 0.5)
        })
        .collect();
    let t0 = Instant::now();
    for _ in 0..50 {
        for t in &fields {
            let _ = t.water_cells();
        }
        for t in &sheets {
            let _ = t.ice_sheet(&fields);
        }
    }
    let took = t0.elapsed();
    println!("BENCH TERRAIN MASKS 50x(400 water + 400 ice): {took:?}");
    assert!(took.as_secs_f64() < 6.0, "{took:?} over the 6 s bench");
}
