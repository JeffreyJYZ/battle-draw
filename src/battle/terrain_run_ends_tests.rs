//! A run terminates with its own edge: no background-coloured point inside the painted
//! extent along the run's axis, at either end, for two-cell and three-cell runs.

use super::*;
use crate::battle::field;
use crate::battle::terrain_detail::{bbox, mask};
use crate::sim::snapshot::Snapshot;
use crate::sim::terrain_ice::IceSheet;
use crate::sim::terrain_mask::WaterCells;
use crate::types::Vec2;
use rune::shape::Op;

fn rendered(terrains: Vec<SnapTerrain>) -> Shape {
    let snap = Snapshot {
        terrains,
        ..Snapshot::default()
    };
    field::shape(&snap, &[], 1280.0, 720.0)
}

fn fill_covers(sh: &Shape, p: [f32; 2]) -> bool {
    sh.ops.iter().any(|op| {
        let Op::FillCompound { contours, .. } = op else {
            return false;
        };
        contours.iter().any(|poly| {
            let mut inside = false;
            for w in poly.windows(2) {
                let (a, b) = (w[0], w[1]);
                if (a[1] > p[1]) != (b[1] > p[1])
                    && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
                {
                    inside = !inside;
                }
            }
            inside
        })
    })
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

/// Painted at `p`: any fill covers it, or any stroke's width reaches it.
fn painted(sh: &Shape, p: [f32; 2]) -> bool {
    fill_covers(sh, p)
        || sh.ops.iter().any(|op| match op {
            Op::Stroke { points, width, .. } => points
                .windows(2)
                .any(|s| seg_dist(p, s[0], s[1]) <= width * 0.5),
            _ => false,
        })
}

/// Every unpainted sample on the axis segment `x0..x1` at height `y`.
fn gaps(sh: &Shape, x0: f32, x1: f32, y: f32) -> Vec<f32> {
    let mut out = Vec::new();
    let mut x = x0;
    while x <= x1 {
        if !painted(sh, [x, y]) {
            out.push(x);
        }
        x += 2.0;
    }
    out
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

fn dab(x: f32) -> SnapTerrain {
    let (cols, rows) = (5u16, 5u16);
    let x0 = ((x - 12.0) / 8.0).floor() * 8.0;
    let y0 = ((200.0f32 - 12.0) / 8.0).floor() * 8.0;
    let mut wet = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let (px, py) = (x0 + c as f32 * 8.0 + 4.0, y0 + r as f32 * 8.0 + 4.0);
            wet.push(if (px - x).hypot(py - 200.0) <= 12.0 {
                1.0
            } else {
                0.0
            });
        }
    }
    let n = wet.len();
    SnapTerrain {
        kind: KIND_WATER,
        pos: Vec2 { x, y: 200.0 },
        radius: 12.0,
        water: Some(WaterCells {
            cols,
            rows,
            cell: 8.0,
            level: vec![1.0; n],
            wet,
            deep: vec![0.3; n],
            taint: Vec::new(),
            ripple: None,
        }),
        ..SnapTerrain::default()
    }
}

#[test]
fn ice_runs_of_two_and_three_close_their_ends() {
    for centres in [&[200.0, 240.0][..], &[200.0, 240.0, 280.0][..]] {
        let sh = rendered(centres.iter().map(|&x| ice_dab(x)).collect());
        // The painted extent along the axis: first dab's mask left edge to last dab's right.
        let quad = |x: f32| prop_scale(KIND_ICE, ice_dab(x).radius);
        let first = mask(
            brush_of(&ice_dab(centres[0])),
            ice_dab(centres[0]).pos,
            quad(centres[0]),
        );
        let last_t = ice_dab(*centres.last().expect("run"));
        let last = mask(brush_of(&last_t), last_t.pos, quad(last_t.pos.x));
        let (x0, _, _, _) = bbox(&first);
        let (_, _, x1, _) = bbox(&last);
        let bad = gaps(&sh, x0 + 1.0, x1 - 1.0, 200.0);
        assert!(
            bad.is_empty(),
            "{}-dab ice run leaves background at {bad:?} on its axis",
            centres.len()
        );
    }
}

#[test]
fn water_runs_of_two_and_three_close_their_ends() {
    for centres in [&[200.0, 240.0][..], &[200.0, 240.0, 280.0][..]] {
        let sh = rendered(centres.iter().map(|&x| dab(x)).collect());
        let bad = gaps(
            &sh,
            centres[0] - 11.0,
            centres.last().expect("run") + 11.0,
            200.0,
        );
        assert!(
            bad.is_empty(),
            "{}-dab water run leaves background at {bad:?} on its axis",
            centres.len()
        );
    }
}
