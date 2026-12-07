//! All seven terrain brushes map to their kind in a real battle.

use super::*;
use crate::sim::terrain::TerrainKind;

fn terrain_stroke(brush: u32, x0: f32, x1: f32, y: f32, width: f32) -> Stroke {
    Stroke {
        points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
        width,
        brush,
    }
}

#[test]
fn every_terrain_brush_creates_its_kind() {
    for (brush, kind) in [
        (22, TerrainKind::Wall),
        (23, TerrainKind::Water),
        (24, TerrainKind::Ice),
        (25, TerrainKind::Mines),
        (26, TerrainKind::Banana),
        (27, TerrainKind::Barrel),
        (28, TerrainKind::Tree),
    ] {
        let mut d = line(0);
        d.strokes
            .push(terrain_stroke(brush, 300.0, 900.0, 300.0, 12.0));
        let b = battle::Battle::new_normal(&d, &line(0), 4);
        assert!(
            b.world.terrains.iter().any(|t| t.kind == kind),
            "brush {brush} made no {kind:?}"
        );
    }
}
