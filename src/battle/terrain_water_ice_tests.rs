//! A drawn water stroke reads as one surface: no seam between close dabs, and an edge
//! still drawn around a lone dab.

use super::*;
use crate::battle::field;
use crate::sim::snapshot::Snapshot;
use crate::sim::terrain_mask::WaterCells;
use crate::types::Vec2;
use rune::shape::Op;

const RIM_WATER: (f32, f32, f32) = (0.16, 0.42, 0.55);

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

/// Whether any compound fill covers `p` (point in any contour, ray cast).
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

/// A water dab as the sim publishes it: a 5x5 window whose wet cells are those whose centres
/// fall inside the dab's own radius, the rest dry.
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
fn a_water_stroke_is_one_surface_without_seams() {
    // Three dabs at the sim's 40 px stamp spacing, radius 12: discs that never touch.
    let sh = rendered(vec![dab(200.0), dab(240.0), dab(280.0)]);
    for mid in [[220.0, 200.0], [260.0, 200.0]] {
        assert!(
            fill_covers(&sh, mid),
            "no water fill over the seam point {mid:?}"
        );
        // No shore-rim ink crosses the join either: the rim runs round the whole run only.
        for (c, _, pts) in strokes(&sh).iter().filter(|(c, _, _)| near(*c, RIM_WATER)) {
            for p in pts {
                assert!(
                    (p[0] - mid[0]).hypot(p[1] - mid[1]) > 3.0,
                    "rim ink at {p:?} crosses the seam at {mid:?} ({c:?})"
                );
            }
        }
    }
    // One body: a single rim loop's worth of ink, not three octagons. The rim is now four
    // smoothstep bands, so one loop draws four strokes where the old flat stroke drew one.
    let rims = strokes(&sh)
        .iter()
        .filter(|(c, _, p)| near(*c, RIM_WATER) && p.len() >= 8)
        .count();
    assert_eq!(
        rims, 4,
        "the run drew {rims} rim strokes, not the four of one outline"
    );
}

#[test]
fn a_single_water_cell_still_has_an_edge() {
    let mut t = dab(400.0);
    t.pos.y = 400.0;
    let w = t.water.as_mut().expect("dab window");
    w.cols = 1;
    w.rows = 1;
    w.level = vec![1.0];
    w.wet = vec![1.0];
    w.deep = vec![0.0];
    let sh = rendered(vec![t]);
    assert!(
        strokes(&sh)
            .iter()
            .any(|(c, _, p)| near(*c, RIM_WATER) && p.len() >= 3),
        "a lone water cell drew no rim"
    );
}
