//! Tests for `spawn`, split out to keep the file under 200 lines.

use super::*;

use super::*;

#[test]
fn spawn_empty() {
    let d = Drawing { strokes: vec![] };
    assert!(spawn_units(&d, 0).is_empty());
    assert!(spawn_terrain(&d).is_empty());
}

#[test]
fn spawn_one_stroke() {
    let d = Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 100.0, y: 0.0 }],
            width: 10.0,
            brush: 0,
        }],
    };
    assert!(!spawn_units(&d, 0).is_empty());
}

#[test]
fn a_wall_stroke_makes_wall_terrain_and_no_units() {
    let d = Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: 100.0, y: 300.0 }, Vec2 { x: 500.0, y: 300.0 }],
            width: 12.0,
            brush: 22,
        }],
    };
    let t = spawn_terrain(&d);
    assert!(!t.is_empty(), "a drawn wall must stamp terrain");
    assert!(t.iter().all(|x| x.kind == terrain::TerrainKind::Wall));
    assert!(spawn_units(&d, 0).is_empty(), "brush 22 is not a unit");
}

#[test]
fn terrain_uses_the_unit_area_rule() {
    // Same formula, same spacing: a longer stroke paints more cells, and
    // the count is the stroke's area over the kind's own cell. Density
    // therefore follows the extraction's per-cell rule, not the brush width
    // a player happened to draw with.
    let stroke = |len: f32| Stroke {
        points: vec![Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: len, y: 0.0 }],
        width: 8.0,
        brush: 23,
    };
    let short = spawn_terrain(&Drawing {
        strokes: vec![stroke(200.0)],
    });
    let long = spawn_terrain(&Drawing {
        strokes: vec![stroke(400.0)],
    });
    assert!(
        long.len() > short.len(),
        "{} vs {}",
        long.len(),
        short.len()
    );
    let spacing = terrain::stamp_spacing(terrain::TerrainKind::Water);
    let area = std::f32::consts::PI * 64.0 + 2.0 * 8.0 * 400.0;
    let want = (area / (spacing * spacing * UNIT_AREA_FACTOR)).floor() as usize;
    assert_eq!(long.len(), want);
}

/// The stamps keep the bundle's own spacing. A unit's is its `brushSpacing`
/// (Soldier 21.12, `unit_soldier.js:30`); the tree is a unit too
/// (`unit_tree.js:18`, 30), wider than its 5.5 footprint, so a tree stroke
/// stays a line of trees instead of merging into a hedge.
#[test]
fn stamps_keep_the_bundles_own_spacing() {
    assert_eq!(UNIT_DEFS[0].brush_spacing, 21.12);
    let tree = terrain::TerrainKind::Tree;
    assert_eq!(terrain::stamp_spacing(tree), 30.0);
    assert!(
        terrain::stamp_spacing(tree) > terrain::terrain_radius(tree) * 2.0,
        "the tree spacing is still its footprint"
    );
    let d = Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 200.0, y: 0.0 }],
            width: 12.0,
            brush: 28,
        }],
    };
    let t = spawn_terrain(&d);
    assert!(t.len() >= 3, "a tree stroke stamped {} trees", t.len());
    for pair in t.windows(2) {
        let gap = (pair[1].pos.x - pair[0].pos.x).abs();
        assert!((gap - 30.0).abs() < 1e-3, "trees stamped {gap} apart");
    }
}
