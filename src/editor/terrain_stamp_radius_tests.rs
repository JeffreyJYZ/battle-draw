//! The editor's preview stamp radius is the field's stamp radius, driven through
//! the two production paths and checked against literal expectations.

use super::{draw_stroke, snap_terrain, terrain_stamp_radius};
use crate::sim::snapshot::Snapshot;
use crate::sim::spawn::spawn_terrain;
use crate::sim::terrain::TerrainKind;
use crate::sim::terrain::brush_for_kind;
use crate::types::{Drawing, Stroke, Vec2};
use rune::Shape;

const KINDS: [TerrainKind; 7] = [
    TerrainKind::Wall,
    TerrainKind::Water,
    TerrainKind::Ice,
    TerrainKind::Mines,
    TerrainKind::Banana,
    TerrainKind::Barrel,
    TerrainKind::Tree,
];

fn stroke(kind: TerrainKind, width: f32) -> Stroke {
    Stroke {
        points: vec![Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 900.0, y: 300.0 }],
        width,
        brush: brush_for_kind(kind).0,
    }
}

/// Literal radii, independent of both production paths. Nothing here calls the
/// function under test or derives a value from it.
fn expected_radius(kind: TerrainKind, width: f32) -> f32 {
    match (kind, width) {
        (TerrainKind::Wall, 4.0) => 7.0,
        (TerrainKind::Water, 4.0) => 10.0,
        (TerrainKind::Ice, 4.0) => 10.0,
        (TerrainKind::Mines, 4.0) => 4.725,
        (TerrainKind::Banana, 4.0) => 8.0,
        (TerrainKind::Barrel, 4.0) => 4.5,
        (TerrainKind::Tree, 4.0) => 4.0,
        (_, 14.0) => 14.0,
        (_, 160.0) => 160.0,
        _ => panic!("no expected radius for {kind:?} at {width}"),
    }
}

fn art_stroke(kind: TerrainKind, width: f32) -> Stroke {
    Stroke {
        points: vec![Vec2 { x: 300.0, y: 300.0 }, Vec2 { x: 500.0, y: 300.0 }],
        width,
        brush: brush_for_kind(kind).0,
    }
}

/// Half the painted height of a shape, over every op's points.
fn extent_of(sh: &Shape) -> f32 {
    let mut far = 0.0f32;
    for op in &sh.ops {
        let mut see = |p: &[f32; 2]| far = far.max((p[1] - 300.0).abs());
        match op {
            rune::shape::Op::Stroke { points, .. } | rune::shape::Op::Fill { points, .. } => {
                for p in points {
                    see(p);
                }
            }
            rune::shape::Op::FillCompound { contours, .. }
            | rune::shape::Op::FillCompoundGradient { contours, .. } => {
                for p in contours.iter().flatten() {
                    see(p);
                }
            }
            rune::shape::Op::FillGradient { points, .. } => {
                for p in points {
                    see(p);
                }
            }
            rune::shape::Op::Tris(t) => {
                for p in &t.points {
                    see(p);
                }
            }
            _ => {}
        }
    }
    far
}

/// The preview's painted extent, driven through `draw_stroke`.
fn art_extent(kind: TerrainKind, width: f32) -> f32 {
    let mut sh = Shape::new();
    draw_stroke(&mut sh, &art_stroke(kind, width));
    extent_of(&sh)
}

/// The field's painted extent: spawn the stamps, rebuild the snapshot rows,
/// then draw them through the same `terrain_layer::draw` the field uses.
fn field_art_extent(kind: TerrainKind, width: f32) -> f32 {
    let st = art_stroke(kind, width);
    let mut snap = Snapshot::default();
    for t in spawn_terrain(&Drawing { strokes: vec![st] }) {
        snap.terrains
            .push(snap_terrain(t.kind, t.pos, t.radius, width));
    }
    let mut sh = Shape::new();
    crate::battle::terrain_layer::draw(&mut sh, &snap, 0.0);
    extent_of(&sh)
}

#[test]
fn preview_and_field_stamp_radius_agree_for_every_kind_and_width() {
    for kind in KINDS {
        for width in [4.0, 14.0, 160.0] {
            // Production preview path: draw_stroke paints through this radius.
            let st = stroke(kind, width);
            let mut sh = Shape::new();
            draw_stroke(&mut sh, &st);
            assert!(
                !sh.is_empty(),
                "{kind:?} width {width}: preview drew nothing"
            );
            let preview = terrain_stamp_radius(kind, st.width);

            // Production field path: the radius the spawner publishes for the
            // stamp that lands, compared directly, with no clamp applied to it.
            let landed = spawn_terrain(&Drawing { strokes: vec![st] })
                .remove(0)
                .radius;

            assert_eq!(preview, landed, "{kind:?} width {width}");
            let expected = expected_radius(kind, width);
            assert_eq!(
                preview, expected,
                "{kind:?} width {width}: preview {preview}"
            );
            assert_eq!(landed, expected, "{kind:?} width {width}: field {landed}");
        }
    }
}

#[test]
fn mine_and_barrel_art_caps_at_the_field_radius() {
    // The cap lives only in the field's `terrain_stamps`, which the preview now
    // calls through `terrain_layer::draw`. A width-160 art must equal the art at
    // exactly the cap; if either cap moved, these extents would separate.
    for (kind, cap) in [(TerrainKind::Mines, 9.45), (TerrainKind::Barrel, 9.0)] {
        let at_cap = art_extent(kind, cap);
        let at_max = art_extent(kind, 160.0);
        println!("{kind:?}: art at cap {at_cap}, at 160 {at_max}");
        assert!(
            (at_cap - at_max).abs() < 0.01,
            "{kind:?}: art {at_cap} at the {cap} cap vs {at_max} at width 160"
        );
    }
}

#[test]
fn field_and_preview_paint_the_same_capped_art() {
    for kind in [TerrainKind::Mines, TerrainKind::Barrel] {
        for width in [4.0, 14.0, 160.0] {
            let preview = art_extent(kind, width);
            let field = field_art_extent(kind, width);
            println!("{kind:?} width {width}: preview art {preview}, field art {field}");
            assert!(
                (preview - field).abs() < 0.01,
                "{kind:?} width {width}: preview {preview} field {field}"
            );
        }
    }
}

#[test]
fn other_kinds_are_not_capped_by_the_preview() {
    for kind in [
        TerrainKind::Wall,
        TerrainKind::Water,
        TerrainKind::Ice,
        TerrainKind::Banana,
        TerrainKind::Tree,
    ] {
        assert!(
            art_extent(kind, 160.0) > art_extent(kind, 4.0),
            "{kind:?}: the preview capped an uncapped kind"
        );
    }
}
