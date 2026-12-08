//! The ice layer's per-cell channels: a hole leaves a gap, a cracked neighbour draws lines.
//!
//! The fixture lattice is 8 px, left of the sheet's centre a hole whose cells still claim a
//! full crack, right of it live cells at a full crack. If the layer read one mean level or
//! ignored the mask, both halves would draw the same net; per cell they cannot.

use super::*;
use crate::sim::snapshot::Snapshot;
use crate::sim::terrain_ice::{IceCells, IceSheet};
use rune::shape::Op;

const X0: f32 = 256.0;
const CELL: f32 = 8.0;

/// A 64x64 lattice: mask 0 left of x=400, 1 right of it; crack 1 everywhere.
fn per_cell() -> IceCells {
    let (cols, rows) = (64usize, 64usize);
    let (mut mask, mut crack) = (Vec::new(), Vec::new());
    for _r in 0..rows {
        for c in 0..cols {
            let live = X0 + c as f32 * CELL >= 400.0;
            mask.push(if live { 1.0 } else { 0.0 });
            crack.push(1.0);
        }
    }
    IceCells {
        x0: X0,
        y0: X0,
        cell: CELL,
        cols,
        rows,
        mask,
        crack,
    }
}

fn sheet(cells: Option<IceCells>, crack: f32) -> SnapTerrain {
    SnapTerrain {
        kind: 2,
        pos: crate::types::Vec2 { x: 400.0, y: 400.0 },
        radius: 120.0,
        ice: Some(IceSheet { crack, lake: false }),
        ice_cells: cells,
        ..SnapTerrain::default()
    }
}

fn rendered(t: SnapTerrain) -> Shape {
    let snap = Snapshot {
        terrains: vec![t],
        ..Snapshot::default()
    };
    crate::battle::field::shape(&snap, &[], 1280.0, 720.0)
}

fn near(a: rune::Color, b: (f32, f32, f32)) -> bool {
    (a.r - b.0).abs() < 0.02 && (a.g - b.1).abs() < 0.02 && (a.b - b.2).abs() < 0.02
}

/// The base sheet fill's contours.
fn sheet_contours(sh: &Shape) -> Vec<Vec<[f32; 2]>> {
    sh.ops
        .iter()
        .find_map(|op| match op {
            Op::FillCompound {
                contours, color, ..
            } if near(*color, ICE_LAND) => Some(contours.clone()),
            _ => None,
        })
        .expect("no ice sheet fill")
}

fn crack_strokes(sh: &Shape) -> Vec<Vec<[f32; 2]>> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::Stroke { points, color, .. } if near(*color, CRACK_INK) => Some(points.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn an_ice_hole_leaves_a_gap() {
    let plain = sheet_contours(&rendered(sheet(None, 0.0))).len();
    let cs = sheet_contours(&rendered(sheet(Some(per_cell()), 0.0)));
    assert!(
        cs.len() > plain,
        "the per-cell mask cut no holes: {} contours, {plain} without it",
        cs.len()
    );
    // Every extra contour is a cell rectangle on the holed half.
    assert!(
        cs.iter().any(|c| {
            c.len() == 4 && c.iter().all(|p| p[0] <= 400.0) && (c[1][0] - c[0][0]) >= CELL - 1e-3
        }),
        "no cell-sized hole contour left of the sheet"
    );
}

#[test]
fn a_cracked_neighbour_draws_lines_while_a_hole_draws_none() {
    // The mean level is 0, so only the per-cell channel can draw anything.
    let st = crack_strokes(&rendered(sheet(Some(per_cell()), 0.0)));
    assert!(!st.is_empty(), "a cracked sheet drew no crack lines");
    for s in &st {
        let mid = s[s.len() / 2];
        assert!(
            mid[0] > 400.0,
            "a crack line at x={} is inside the hole",
            mid[0]
        );
    }
    // The same sheet with no per-cell channel and the same mean draws nothing.
    assert!(crack_strokes(&rendered(sheet(None, 0.0))).is_empty());
}

/// The per-cell path over 400 ice sheets against the same field with only the mean channel:
/// the delta is what the mask and per-cell crack add, and the whole must stay in one frame.
#[test]
#[ignore]
fn ice_cells_cost_over_the_mean_path() {
    let base = per_cell();
    let field = |with: bool| {
        let terrains: Vec<SnapTerrain> = (0..400)
            .map(|i| {
                let pos = crate::types::Vec2 {
                    x: (i as f32 * 57.0) % 1280.0,
                    y: (i as f32 * 41.0) % 720.0,
                };
                SnapTerrain {
                    kind: 2,
                    pos,
                    radius: 16.0,
                    ice: Some(IceSheet {
                        crack: 0.4,
                        lake: false,
                    }),
                    ice_cells: with.then(|| IceCells {
                        x0: pos.x - 32.0,
                        y0: pos.y - 32.0,
                        ..base.clone()
                    }),
                    ..SnapTerrain::default()
                }
            })
            .collect();
        Snapshot {
            terrains,
            ..Snapshot::default()
        }
    };
    let cost = |snap: &Snapshot| {
        for _ in 0..3 {
            let _ = crate::battle::field::shape(snap, &[], 1280.0, 720.0);
        }
        let t = std::time::Instant::now();
        for _ in 0..50 {
            let _ = crate::battle::field::shape(snap, &[], 1280.0, 720.0);
        }
        t.elapsed().as_secs_f64() / 50.0
    };
    let plain = cost(&field(false));
    let per = cost(&field(true));
    println!(
        "ICE CELLS 400 sheets: {:.2} ms with, {:.2} ms without, delta {:.2} ms",
        per * 1e3,
        plain * 1e3,
        (per - plain) * 1e3
    );
    assert!(
        per - plain < 0.005,
        "the per-cell channels add {:.4} s",
        per - plain
    );
    assert!(per < 0.0167, "{per:.4} s exceeds one 60 Hz frame");
}
