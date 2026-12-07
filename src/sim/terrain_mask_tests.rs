//! The fluid masks: the water depth ramp, the ice crack level, the lake tint,
//! their determinism, and a bench.

use super::*;
use crate::sim::snapshot::Snapshot;
use crate::sim::terrain::{Shape, Terrain, TerrainKind};
use crate::sim::terrain_consts::ICE_HP;
use crate::sim::terrain_ice::{ICE_BLAST_DAMAGE, ICE_BLAST_MIN, harm_ice, ice_sheet};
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
    }
}

fn ice(pos: Vec2, hp: f32) -> Terrain {
    Terrain {
        kind: TerrainKind::Ice,
        pos,
        radius: 20.0,
        hp,
        shape: Shape::Circle,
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
fn a_disturbed_ice_sheet_reports_a_higher_crack_level_than_a_fresh_one() {
    let mut sheet = ice(Vec2 { x: 200.0, y: 200.0 }, ICE_HP);
    let fresh = sheet.ice_sheet(&[]).expect("ice must expose a sheet");
    assert_eq!(fresh.crack, 0.0, "a fresh sheet is uncracked");
    // A blast reaching the sheet's edge, off centre so it survives with damage.
    let at = Vec2 {
        x: 200.0 + 20.0 + 40.0,
        y: 200.0,
    };
    assert!(harm_ice(
        &mut sheet,
        at,
        44.0,
        ICE_BLAST_DAMAGE,
        ICE_BLAST_MIN
    ));
    assert!(sheet.hp > 0.0 && sheet.hp < ICE_HP, "hp {}", sheet.hp);
    let hurt = sheet.ice_sheet(&[]).expect("ice must expose a sheet");
    assert!(
        hurt.crack > fresh.crack + 0.1,
        "crack {} is not above {}",
        hurt.crack,
        fresh.crack
    );
}

#[test]
fn the_underlay_flag_follows_the_terrain_composition() {
    let sheet = ice(Vec2 { x: 200.0, y: 200.0 }, ICE_HP);
    let dry = ice_sheet(&sheet, &[sheet.clone()]).expect("ice must expose a sheet");
    assert!(!dry.lake, "ice alone is not a lake");
    let under = water(Vec2 { x: 215.0, y: 200.0 }, 20.0);
    assert!(
        ice_sheet(&sheet, &[sheet.clone(), under])
            .expect("ice must expose a sheet")
            .lake,
        "an overlapping water footprint is under the sheet"
    );
    let away = water(Vec2 { x: 900.0, y: 200.0 }, 20.0);
    assert!(
        !ice_sheet(&sheet, &[sheet.clone(), away])
            .expect("ice must expose a sheet")
            .lake,
        "distant water is not under the sheet"
    );
}

#[test]
fn the_snapshot_publishes_the_ice_crack_and_lake() {
    let mut w = World::new(400.0, 400.0, 7);
    w.terrains
        .push(ice(Vec2 { x: 200.0, y: 200.0 }, ICE_HP * 0.5));
    w.terrains.push(water(Vec2 { x: 210.0, y: 200.0 }, 20.0));
    let mut s = Snapshot::default();
    s.rebuild(&w);
    let sheet = s.terrains[0].ice.expect("the snapshot dropped the ice");
    assert!(sheet.crack > 0.0, "a half-hp sheet is uncracked");
    assert!(sheet.lake, "the water under it was dropped");
    assert!(
        s.terrains[1].water.is_some(),
        "the water row lost its depth"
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
