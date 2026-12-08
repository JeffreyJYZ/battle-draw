//! Terrain tests: the kind table, footprints, and the retired global pace.

use super::*;

#[test]
fn wall_blocks() {
    assert!(blocks(TerrainKind::Wall));
    assert!(!blocks(TerrainKind::Water));
}

#[test]
fn the_global_water_pace_is_retired() {
    // The sim reads the per-unit `waterPace`; the global 0.6 is not applied
    // anywhere (see `terrain_hazards::wade_pace`).
    let d = &super::super::defs::UNIT_DEFS[super::super::defs::index_of("Alligator")];
    assert_eq!(
        d.water_pace(),
        Some(1.5),
        "the Alligator keeps its own pace"
    );
}

#[test]
fn the_seven_terrain_brushes_map_to_kinds() {
    for (brush, kind) in [
        (22, TerrainKind::Wall),
        (23, TerrainKind::Water),
        (24, TerrainKind::Ice),
        (25, TerrainKind::Mines),
        (26, TerrainKind::Banana),
        (27, TerrainKind::Barrel),
        (28, TerrainKind::Tree),
    ] {
        assert_eq!(kind_for_brush(brush), Some(kind));
        assert_eq!(brush_for_kind(kind).0, brush);
    }
    // A unit brush is not terrain.
    assert_eq!(kind_for_brush(0), None);
    assert_eq!(kind_for_brush(28), Some(TerrainKind::Tree));
    assert_eq!(kind_for_brush(29), None);
}

#[test]
fn a_wall_is_a_wide_box_not_a_circle() {
    use crate::types::Vec2;
    let t = Terrain {
        kind: TerrainKind::Wall,
        pos: Vec2 { x: 0.0, y: 0.0 },
        radius: 14.0,
        hp: 0.0,
        shape: shape_for(TerrainKind::Wall, 14.0),

        afloat: false,
    };
    // 12 px across is inside (half-width 14), but 8 px along y is outside
    // because half-depth is 14/2.5 = 5.6.
    assert!(t.contains(Vec2 { x: 12.0, y: 0.0 }));
    assert!(!t.contains(Vec2 { x: 0.0, y: 8.0 }));
    // A circle of the same radius would have contained the y point.
    let c = Terrain {
        shape: Shape::Circle,
        ..t.clone()
    };
    assert!(c.contains(Vec2 { x: 0.0, y: 8.0 }));
}

#[test]
fn a_tree_has_a_wide_canopy_over_a_narrow_trunk() {
    use crate::types::Vec2;
    let trunk_r = 5.5;
    let t = Terrain {
        kind: TerrainKind::Tree,
        pos: Vec2 { x: 0.0, y: 0.0 },
        radius: trunk_r,
        hp: 700.0,
        shape: shape_for(TerrainKind::Tree, trunk_r),

        afloat: false,
    };
    assert_eq!(t.canopy_radius(), Some(trunk_r * TREE_CANOPY));
    // The trunk collision is still the narrow circle.
    assert!(!t.contains(Vec2 {
        x: trunk_r + 1.0,
        y: 0.0
    }));
    // Only a tree has a canopy.
    let w = Terrain {
        kind: TerrainKind::Water,
        ..t
    };
    assert_eq!(w.canopy_radius(), None);
}
