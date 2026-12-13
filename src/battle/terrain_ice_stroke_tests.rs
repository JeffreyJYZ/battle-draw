//! A drawn ice stroke reads as one surface: no seam between close dabs, an edge still drawn
//! around a lone dab, and ice ink that survives the white field.

use super::*;
use crate::battle::field;
use crate::battle::terrain_ice::ICE_LAND;
use crate::sim::snapshot::Snapshot;
use crate::sim::terrain_ice::IceSheet;
use crate::types::Vec2;
use rune::shape::Op;

const RIM_ICE: (f32, f32, f32) = (0.5, 0.7, 0.84);

fn near(a: rune::Color, b: (f32, f32, f32)) -> bool {
    (a.r - b.0).abs() < 0.02 && (a.g - b.1).abs() < 0.02 && (a.b - b.2).abs() < 0.02
}

fn rendered(terrains: Vec<SnapTerrain>) -> Shape {
    let snap = Snapshot {
        terrains,
        ..Snapshot::default()
    };
    field::shape(&snap, &[], 1280.0, 720.0)
}

fn strokes(sh: &Shape) -> Vec<(rune::Color, f32, Vec<[f32; 2]>)> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::Stroke {
                points,
                color,
                width,
                ..
            } => Some((*color, *width, points.clone())),
            _ => None,
        })
        .collect()
}

fn seg_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = dx * dx + dy * dy;
    let s = if len2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - dx * s).hypot(p[1] - a[1] - dy * s)
}

fn ice_dab(x: f32) -> SnapTerrain {
    SnapTerrain {
        kind: KIND_ICE,
        pos: Vec2 { x, y: 200.0 },
        radius: 12.0,
        ice: Some(IceSheet {
            crack: 0.0,
            lake: false,
        }),
        ..SnapTerrain::default()
    }
}

#[test]
fn ice_ink_differs_from_the_white_field() {
    // The stated minimum: land frost sits at least 0.14 of luma under the white canvas, so
    // a fresh sheet cannot vanish the way (0.87, 0.94, 0.98) did.
    let luma = |c: (f32, f32, f32)| 0.299 * c.0 + 0.587 * c.1 + 0.114 * c.2;
    let diff = 1.0 - luma(ICE_LAND);
    assert!(diff >= 0.14, "ice land is only {diff:.3} under white");
    let sh = rendered(vec![ice_dab(400.0)]);
    let drawn = sh.ops.iter().any(|op| match op {
        Op::FillCompound { color, .. } => near(*color, ICE_LAND),
        _ => false,
    });
    assert!(drawn, "no fill in the land frost ink");
    // And a lone sheet still carries its edge line.
    assert!(
        strokes(&sh)
            .iter()
            .any(|(c, _, p)| near(*c, RIM_ICE) && p.len() >= 3),
        "a lone ice sheet drew no rim"
    );
}

#[test]
fn an_ice_stroke_bridges_without_inner_seams() {
    let sh = rendered(vec![ice_dab(200.0), ice_dab(240.0), ice_dab(600.0)]);
    let mid = [220.0, 200.0];
    let bridged = strokes(&sh).iter().any(|(c, w, pts)| {
        near(*c, ICE_LAND) && pts.windows(2).any(|s| seg_dist(mid, s[0], s[1]) <= w * 0.5)
    });
    assert!(bridged, "no ice ribbon covers the join at {mid:?}");
    for (c, _, pts) in strokes(&sh).iter().filter(|(c, _, _)| near(*c, RIM_ICE)) {
        for p in pts {
            assert!(
                (p[0] - mid[0]).hypot(p[1] - mid[1]) > 3.0,
                "ice rim ink at {p:?} crosses the bridged join"
            );
        }
    }
}
