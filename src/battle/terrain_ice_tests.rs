//! Ice: the Voronoi crack net and the glossy sheen over the frost sheet.

use super::*;
use crate::sim::snapshot::Snapshot;
use rune::shape::Op;

fn rendered() -> Shape {
    let snap = Snapshot {
        terrains: vec![SnapTerrain {
            kind: 2,
            pos: crate::types::Vec2 { x: 400.0, y: 400.0 },
            radius: 120.0,
            ..SnapTerrain::default()
        }],
        ..Snapshot::default()
    };
    crate::battle::field::shape(&snap, &[], 1280.0, 720.0)
}

fn strokes(sh: &Shape) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::Stroke { points, color, .. } => Some((*color, points.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn ice_draws_cracks_and_a_sheen() {
    let st = strokes(&rendered());
    let crack = (CRACK_INK.0, CRACK_INK.1, CRACK_INK.2);
    let cracks = st
        .iter()
        .filter(|(c, p)| {
            p.len() >= 2
                && (c.r - crack.0).abs() < 0.02
                && (c.g - crack.1).abs() < 0.02
                && (c.b - crack.2).abs() < 0.02
        })
        .count();
    assert!(cracks >= 1, "ice drew no crack lines");
    let sheen = st
        .iter()
        .filter(|(c, p)| p.len() >= 2 && c.r > 0.99 && c.g > 0.99 && c.a > 0.0 && c.a < 0.6)
        .count();
    assert!(sheen >= 1, "ice drew no sheen streaks");
}

#[test]
fn the_crack_net_is_the_shaders_cell_size() {
    // A Voronoi edge exists only between two sites a cell apart, so every edge of the net lies
    // inside the bounding box of the sheet and spans less than a diagonal cell.
    let loops = mask(BrushId(24), crate::types::Vec2 { x: 400.0, y: 400.0 }, 80.0);
    let edges = super::voronoi_edges(&loops, ICE_CELL);
    assert!(!edges.is_empty(), "the ice sheet has no cells");
    for (_, e) in &edges {
        let len = (e[e.len() - 1][0] - e[0][0]).hypot(e[e.len() - 1][1] - e[0][1]);
        assert!(
            len <= ICE_CELL * 2.0,
            "an edge {len:.1} px long is not between neighbouring cells"
        );
    }
}
