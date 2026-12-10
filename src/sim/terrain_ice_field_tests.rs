//! The ice sheet's per-cell hp: a blast cracks locally, and the underlay is the
//! water's deep mask.

use super::*;
use crate::sim::fmath::Det;
use crate::sim::terrain::{Shape, Terrain, TerrainKind};
use crate::types::Vec2;

fn ice(pos: Vec2, radius: f32) -> Terrain {
    Terrain {
        kind: TerrainKind::Ice,
        pos,
        radius,
        hp: ICE_HP,
        shape: Shape::Circle,
        afloat: false,
    }
}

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

#[test]
fn a_blast_cracks_only_the_cells_it_reached() {
    let t = ice(Vec2 { x: 100.0, y: 100.0 }, 20.0);
    let mut f = IceField::over(std::slice::from_ref(&t), 200.0, 200.0);
    let whole = f.cells();
    assert!(whole > 4, "a {whole}-cell sheet");
    let at = Vec2 { x: 100.0, y: 100.0 };
    let reach = 12.0;
    assert!(f.harm(at, reach, 0.5, 0.25));
    let (mut near, mut far) = (0, 0);
    for i in 0..f.grid().cells() {
        let p = f.grid().centre(i);
        if !t.contains(p) {
            continue;
        }
        let d = (p.x - at.x).det_hypot(p.y - at.y);
        if d <= reach {
            assert!(f.hp_at_index(i) < ICE_HP, "cell at {d:.1} px kept full hp");
            near += 1;
        } else {
            assert_eq!(f.hp_at_index(i), ICE_HP, "cell at {d:.1} px cracked");
            far += 1;
        }
    }
    assert!(near > 0, "the blast hit no cell");
    assert!(far > 0, "the sheet is too small to tell local from global");
    // Every reached cell has the same falloff formula, so the near ring is not one value.
    let values: Vec<f32> = (0..f.grid().cells())
        .filter(|&i| t.contains(f.grid().centre(i)))
        .map(|i| f.hp_at_index(i))
        .collect();
    let lo = values.iter().copied().fold(f32::MAX, f32::min);
    let hi = values.iter().copied().fold(f32::MIN, f32::max);
    assert!(
        hi - lo > 0.05,
        "damage is flat across the sheet: {lo}..{hi}"
    );
}

#[test]
fn a_hard_blast_breaks_the_hit_cells_and_leaves_the_rest() {
    let t = ice(Vec2 { x: 100.0, y: 100.0 }, 20.0);
    let mut f = IceField::over(std::slice::from_ref(&t), 200.0, 200.0);
    let whole = f.cells();
    assert!(f.harm(Vec2 { x: 100.0, y: 100.0 }, 8.0, 9.0, 0.0));
    assert!(f.cells() < whole, "nothing broke");
    assert!(!f.broken().is_empty());
    // A cell under the blast is a hole; a cell at the sheet's rim is untouched.
    assert_eq!(f.hp_at(Vec2 { x: 100.0, y: 100.0 }), 0.0);
    assert_eq!(f.hp_at(Vec2 { x: 119.0, y: 100.0 }), ICE_HP);
    assert!(!f.harm(Vec2 { x: 0.0, y: 0.0 }, 4.0, 1.0, 0.0));
}

#[test]
fn the_crack_channel_follows_each_cell_hp() {
    let t = ice(Vec2 { x: 100.0, y: 100.0 }, 20.0);
    let mut f = IceField::over(std::slice::from_ref(&t), 200.0, 200.0);
    let hit = f.grid().index(Vec2 { x: 100.0, y: 100.0 }).unwrap();
    let rim = f.grid().index(Vec2 { x: 119.0, y: 100.0 }).unwrap();
    assert_eq!(f.crack_at(hit), 0.0, "a fresh cell is uncracked");
    f.harm(Vec2 { x: 100.0, y: 100.0 }, 10.0, 0.6, 0.5);
    assert!(f.crack_at(hit) > f.crack_at(rim), "the crack is not local");
}

#[test]
fn the_lake_underlay_is_the_deep_mask_of_the_water_field() {
    let sheet = ice(Vec2 { x: 100.0, y: 100.0 }, 20.0);
    let pond = water(Vec2 { x: 100.0, y: 100.0 }, 60.0);
    let w = WaterField::over(std::slice::from_ref(&pond), 256.0, 256.0);
    let f = IceField::over(std::slice::from_ref(&sheet), 256.0, 256.0);
    let under = f.under(&w);
    let mid = f.grid().index(Vec2 { x: 100.0, y: 100.0 }).unwrap();
    assert!(
        under[mid] > 0.5,
        "deep water under the sheet reads {}",
        under[mid]
    );
    // A shallow pond is not deep: its underlay stays below half.
    let shallow = water(Vec2 { x: 100.0, y: 100.0 }, 12.0);
    let w2 = WaterField::over(std::slice::from_ref(&shallow), 256.0, 256.0);
    assert!(
        w2.deepest_under(&sheet) < 0.5,
        "a 12 px pond counts as deep"
    );
}

#[test]
fn the_cell_view_is_the_grids_own_channels() {
    let t = ice(Vec2 { x: 100.0, y: 100.0 }, 60.0);
    let f = IceField::over(std::slice::from_ref(&t), 200.0, 200.0);
    let v = f.cells_view();
    assert_eq!((v.x0, v.y0, v.cell), (0.0, 0.0, TILE));
    assert_eq!((v.cols, v.rows), (f.grid().cols, f.grid().rows));
    assert_eq!(v.mask.len(), f.grid().cells());
    assert_eq!(v.crack.len(), f.grid().cells());
    let mid = f.grid().index(Vec2 { x: 100.0, y: 100.0 }).unwrap();
    assert_eq!(v.mask[mid], 1.0, "a whole sheet is fully covered");
    assert_eq!(v.crack[mid], 0.0, "a whole sheet is uncracked");
}

#[test]
fn a_broken_hole_reads_false_in_the_mask() {
    let sheet = ice(Vec2 { x: 100.0, y: 100.0 }, 100.0);
    let mut f = IceField::over(std::slice::from_ref(&sheet), 400.0, 400.0);
    let mid = Vec2 { x: 100.0, y: 100.0 };
    let hit = f.grid().index(mid).unwrap();
    let rim = f.grid().index(Vec2 { x: 164.0, y: 100.0 }).unwrap();
    let before = f.cells_view();
    assert_eq!((before.mask[hit], before.mask[rim]), (1.0, 1.0));
    assert!(f.harm(mid, 32.0, 9.0, 0.0));
    assert_eq!(f.hp_at_index(hit), 0.0, "the centre survived");
    let after = f.cells_view();
    assert_eq!(after.mask[hit], 0.0, "a hole still reads covered");
    assert_eq!(
        after.mask[rim], 1.0,
        "a live cell away from the hole lost coverage"
    );
    assert_eq!(after.crack[hit], 0.0, "a broken cell is not cracked");
}

#[test]
fn a_cracked_neighbour_reads_above_a_fresh_cell() {
    let t = ice(Vec2 { x: 100.0, y: 100.0 }, 20.0);
    let mut f = IceField::over(std::slice::from_ref(&t), 200.0, 200.0);
    let hit = f.grid().index(Vec2 { x: 100.0, y: 100.0 }).unwrap();
    let rim = f.grid().index(Vec2 { x: 119.0, y: 100.0 }).unwrap();
    let fresh = f.cells_view();
    assert_eq!((fresh.crack[hit], fresh.crack[rim]), (0.0, 0.0));
    f.harm(Vec2 { x: 100.0, y: 100.0 }, 10.0, 0.5, 0.5);
    assert!(
        f.hp_at_index(hit) < ICE_HP,
        "the blast left the centre whole"
    );
    let v = f.cells_view();
    assert!(
        v.crack[hit] > v.crack[rim],
        "the cracked cell ({}) is not above the fresh one ({})",
        v.crack[hit],
        v.crack[rim]
    );
    assert!(
        v.mask[hit] > 0.9,
        "a cracked cell lost its coverage: {}",
        v.mask[hit]
    );
}
