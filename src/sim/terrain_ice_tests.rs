//! The ice sheet's summary channels: the crack level from hp and the lake flag
//! from the water's deep mask.

use super::*;
use crate::sim::snapshot::Snapshot;
use crate::sim::terrain::{Shape, Terrain, TerrainKind};
use crate::sim::terrain_consts::ICE_HP;
use crate::sim::world::World;
use crate::types::Vec2;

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
fn the_lake_flag_follows_the_deep_water_mask() {
    let sheet = ice(Vec2 { x: 200.0, y: 200.0 }, ICE_HP);
    assert!(
        !ice_sheet(&sheet, std::slice::from_ref(&sheet))
            .expect("ice must expose a sheet")
            .lake,
        "ice alone is not a lake"
    );
    // Water overlapping but too shallow to be deep: the blue channel stays dark.
    let shallow = water(Vec2 { x: 214.0, y: 200.0 }, 11.0);
    assert!(
        !ice_sheet(&sheet, &[sheet.clone(), shallow])
            .expect("ice must expose a sheet")
            .lake,
        "shallow water tinted the sheet as a lake"
    );
    // Deep water under it: a lake.
    let deep = water(Vec2 { x: 200.0, y: 200.0 }, 60.0);
    assert!(
        ice_sheet(&sheet, &[sheet.clone(), deep])
            .expect("ice must expose a sheet")
            .lake,
        "deep water under the sheet was not a lake"
    );
    // Distant water is not under it.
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
    w.terrains.push(water(Vec2 { x: 200.0, y: 200.0 }, 50.0));
    w.rebuild_water();
    let mut s = Snapshot::default();
    s.rebuild(&w);
    let sheet = s.terrains[0].ice.expect("the snapshot dropped the ice");
    assert!(sheet.crack > 0.0, "a half-hp sheet is uncracked");
    assert!(sheet.lake, "the deep water under it was dropped");
    assert!(
        s.terrains[1].water.is_some(),
        "the water row lost its depth"
    );
    let cells = s.terrains[0]
        .ice_cells
        .as_ref()
        .expect("the snapshot dropped the ice cells");
    assert_eq!(cells.mask.len(), cells.cols * cells.rows);
    assert!(
        cells.crack.iter().any(|&c| c > 0.0),
        "the half-hp sheet has no cracked cell"
    );
}
