//! Tests for `spawn`, split out to keep the file under 200 lines.

use super::*;

use crate::sim::spawn_place::FieldPlacement;
use crate::sim::terrain::TerrainKind;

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
    // Terrain keeps the spacing walk (bundle terrain is a capsule field,
    // module doc in spawn.rs): count is the walk slots, capped by the
    // clamped-radius area budget (`c3e6031.pretty.js:8810`).
    let d = 8.0f32.max(spacing * 0.5);
    let area = std::f32::consts::PI * d * d + 2.0 * d * 400.0;
    let budget = (area / (spacing * spacing * UNIT_AREA_FACTOR)).floor() as usize;
    let mut slots = 0usize;
    let mut at = spacing * 0.5;
    while at < 400.0 {
        slots += 1;
        at += spacing;
    }
    assert_eq!(long.len(), budget.min(slots));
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

/// Bundle count from literals only (`:8810-8815`): `d=max(width, spacing/2)`,
/// with stored width already the brush radius (`:9566` passes `this.radius`).
/// area `PI*d*d + 2*d*len`, cell `spacing^2*sqrt(3)/2`, floor via carry.
fn bundle_count(width: f32, len: f32) -> usize {
    let spacing = 21.12f32;
    let d = width.max(spacing * 0.5);
    ((std::f32::consts::PI * d * d + 2.0 * d * len) / (spacing * spacing * 0.866_025_4)).floor()
        as usize
}

fn soldier_stroke(pts: &[(f32, f32)], width: f32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: pts.iter().map(|&(x, y)| Vec2 { x, y }).collect(),
            width,
            brush: 0,
        }],
    }
}

#[test]
fn carry_count_pins_bundle_area_and_radius_clamp() {
    // Thin strokes clamp to spacing/2 (`:8810`): radii 2 and 10 stamp alike.
    // Stored width is the brush radius (`:9566` passes `this.radius`).
    assert_eq!(bundle_count(2.0, 400.0), bundle_count(10.0, 400.0));
    for width in [2.0f32, 20.0, 100.0] {
        let n = spawn_units(&soldier_stroke(&[(0.0, 0.0), (400.0, 0.0)], width), 0).len();
        assert_eq!(n, bundle_count(width, 400.0), "width {width}");
    }
    // Wide brush: bundle stamps 100+ inside the disc jitter, far past the old
    // spacing walk's ~19 slots along 400px. Count is the carry floor, not slots.
    assert!(bundle_count(100.0, 400.0) > 100);
}

#[test]
fn jitter_table_first_segment_stamps_stay_in_disc() {
    // Printed index table (visible evidence): fixed stroke, stamp index, x, y,
    // perpendicular offset from the stroke line. Bundle (`:8824-8834`): base
    // fraction `(r+rng)/m` along the segment, then disc offset `d*sqrt(rng)`.
    let units = spawn_units(&soldier_stroke(&[(100.0, 100.0), (500.0, 100.0)], 20.0), 0);
    let d = 20.0f32;
    let mut max_off = 0.0f32;
    for (i, u) in units.iter().enumerate() {
        let off = (u.pos.y - 100.0).abs();
        max_off = max_off.max(off);
        eprintln!(
            "stamp {i}: x={:.2} y={:.2} off_line={off:.2}",
            u.pos.x, u.pos.y
        );
        assert!(off <= d + 1e-3, "stamp {i} off {off} > disc radius {d}");
        assert!(
            u.pos.x >= 100.0 - d - 1e-3 && u.pos.x <= 500.0 + d + 1e-3,
            "stamp {i} x {}",
            u.pos.x
        );
    }
    assert!(max_off > 0.5, "no jitter applied, max offset {max_off}");
    assert_eq!(units.len(), bundle_count(20.0, 400.0));
}

#[test]
fn reverse_stroke_stamps_in_draw_order() {
    let fwd = spawn_units(&soldier_stroke(&[(100.0, 100.0), (500.0, 100.0)], 20.0), 0);
    let rev = spawn_units(&soldier_stroke(&[(500.0, 100.0), (100.0, 100.0)], 20.0), 0);
    assert_eq!(fwd.len(), rev.len());
    assert!(
        rev.first().unwrap().pos.x > 400.0,
        "reverse first x {}",
        rev.first().unwrap().pos.x
    );
    assert!(
        rev.last().unwrap().pos.x < 200.0,
        "reverse last x {}",
        rev.last().unwrap().pos.x
    );
}

#[test]
fn double_back_counts_both_legs_and_turns_facing() {
    let units = spawn_units(
        &soldier_stroke(&[(100.0, 100.0), (500.0, 100.0), (100.0, 100.0)], 20.0),
        0,
    );
    assert_eq!(units.len(), bundle_count(20.0, 800.0));
    let tail = units.last().unwrap();
    let diff = (tail.facing - std::f32::consts::PI).abs();
    assert!(diff < 0.35, "return-leg facing {}", tail.facing);
}

#[test]
fn team_split_assigns_by_stamp_x_without_mirroring() {
    // Bundle groupAt (`:8901-8910`) + teamAt (`:6884-6886`): x<width/2 left.
    let units = spawn_units_team_split(
        &soldier_stroke(&[(500.0, 100.0), (780.0, 100.0)], 20.0),
        1280.0,
    );
    assert!(units.iter().all(|u| (u.team == 0) == (u.pos.x < 640.0)));
    assert!(units.iter().any(|u| u.team == 0) && units.iter().any(|u| u.team == 1));
    assert_eq!(units.first().unwrap().team, 0);
    assert_eq!(units.last().unwrap().team, 1);
}

/// A wall across a unit stroke: the field search moves every stamp off the
/// wall, and the stamps it cannot save are dropped rather than laid inside it.
#[test]
fn a_wall_across_a_stroke_leaves_no_body_in_it() {
    let army = soldier_stroke(&[(80.0, 360.0), (620.0, 360.0)], 20.0);
    let mut walled = army.clone();
    walled.strokes.push(Stroke {
        points: vec![Vec2 { x: 350.0, y: 200.0 }, Vec2 { x: 350.0, y: 520.0 }],
        width: 60.0,
        brush: 22,
    });
    let terrains = spawn_terrain(&walled);
    let mut place = FieldPlacement::new(1280.0, 720.0, &terrains);
    let walls: Vec<&Terrain> = terrains
        .iter()
        .filter(|t| t.kind == TerrainKind::Wall)
        .collect();
    assert!(!walls.is_empty(), "the wall stroke must stamp terrain");
    let open = spawn_units(&army, 0).len();
    let placed = spawn_units_placed(&walled, 0, &mut place);
    assert!(
        placed.len() < open,
        "a stroke through a wall still placed every stamp: {} vs {open}",
        placed.len()
    );
    assert_eq!(place.dropped(), open - placed.len());
    for u in &placed {
        assert!(
            !walls.iter().any(|t| t.contains(u.pos)),
            "a body stands inside the wall at {:?}",
            u.pos
        );
    }
    eprintln!(
        "wall across a stroke: {} bodies (open {}), {} stamps dropped",
        placed.len(),
        open,
        place.dropped()
    );
}

/// A crowded drawing still places every stamp: a shortage of clearance moves a
/// body, it never drops one. Only a wall drops.
#[test]
fn a_crowded_drawing_places_every_stamp() {
    let strokes = (0..8)
        .map(|k| Stroke {
            points: vec![
                Vec2 {
                    x: 120.0,
                    y: 120.0 + k as f32 * 10.0,
                },
                Vec2 {
                    x: 1100.0,
                    y: 120.0 + k as f32 * 10.0,
                },
            ],
            width: 24.0,
            brush: 0,
        })
        .collect();
    let d = Drawing { strokes };
    let terrains = spawn_terrain(&d);
    let mut place = FieldPlacement::new(1280.0, 720.0, &terrains);
    let placed = spawn_units_placed(&d, 0, &mut place);
    assert_eq!(placed.len(), spawn_units(&d, 0).len());
    assert_eq!(place.dropped(), 0);
    eprintln!(
        "crowded drawing: {} bodies, {} dropped",
        placed.len(),
        place.dropped()
    );
}
