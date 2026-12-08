//! Water taint: the murk follows the blue channel and only tints the deep cells.
//!
//! The shader's `t.b` is zero wherever the water is shallower than its deep cut
//! (`fillTaint`, `c3e6031.pretty.js:24592`), and the murk is a 0.7 mix over the water, never a
//! replacement of it (`:22220`). The fixture puts taint on every cell and depth on one half,
//! so a tint on the shallow side would be the bug this test is for.

use super::*;
use crate::sim::snapshot::{SnapMotion, SnapTerrain, Snapshot};
use crate::sim::terrain_mask::WaterCells;
use rune::shape::Op;

/// A 16x16 window at 8 px: the left half deep, the right half at `shallow`, taint everywhere.
fn cells(shallow: f32, taint: f32) -> WaterCells {
    let n = 16u16;
    let (mut level, mut wet, mut deep, mut t) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for _r in 0..n {
        for c in 0..n {
            let deep_cell = c < n / 2;
            level.push(if deep_cell { 1.0 } else { shallow });
            wet.push(1.0);
            deep.push(if deep_cell { 1.0 } else { 0.0 });
            t.push(taint);
        }
    }
    WaterCells {
        cols: n,
        rows: n,
        cell: 8.0,
        level,
        wet,
        deep,
        taint: t,
        ripple: None,
    }
}

fn rendered(f: WaterCells) -> Shape {
    let snap = Snapshot {
        terrains: vec![SnapTerrain {
            kind: 1,
            pos: crate::types::Vec2 { x: 400.0, y: 400.0 },
            radius: 64.0,
            water: Some(f),
            ..SnapTerrain::default()
        }],
        motion: vec![SnapMotion {
            time: 0.0,
            ..SnapMotion::default()
        }],
        ..Snapshot::default()
    };
    crate::battle::field::shape(&snap, &[], 1280.0, 720.0)
}

/// Every murk-coloured fill: its leftmost x and its alpha.
fn murk_fills(sh: &Shape) -> Vec<(f32, f32)> {
    let near = |c: rune::Color, k: (f32, f32, f32)| {
        (c.r - k.0).abs() < 0.02 && (c.g - k.1).abs() < 0.02 && (c.b - k.2).abs() < 0.02
    };
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::FillCompound {
                contours, color, ..
            } if near(*color, TAINT_DEEP) || near(*color, TAINT_SHALLOW) => {
                let x = contours
                    .iter()
                    .flatten()
                    .map(|p| p[0])
                    .fold(f32::MAX, f32::min);
                Some((x, color.a))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn taint_tints_deep_cells_and_not_shallow_ones() {
    let m = murk_fills(&rendered(cells(0.2, 1.0)));
    assert!(!m.is_empty(), "a tainted pond drew no murk");
    for (x, _) in &m {
        assert!(*x < 400.0, "a murk fill at x={x} is on the shallow half");
    }
    // A mix over the water, not a replacement: the shader's 0.7 ceiling at full taint.
    for (_, a) in &m {
        assert!(
            (a - TAINT_MIX).abs() < 1e-4,
            "murk alpha {a} is not the mix"
        );
    }
}

#[test]
fn no_taint_draws_no_murk() {
    assert!(murk_fills(&rendered(cells(0.2, 0.0))).is_empty());
}

#[test]
fn the_murk_thickens_with_the_taint() {
    let thin = murk(0.2, 0.0);
    let thick = murk(1.0, 0.0);
    assert!(thin < thick, "murk {thin} at 0.2 is not under {thick} at 1");
    // The swirl only bends the edge: at full taint the cloud is solid either way.
    assert_eq!(murk(1.0, 0.14), 1.0);
    assert_eq!(murk(1.0, -0.14), 1.0);
}

/// The taint pass over a whole crowded field, every pond tainted: the share of the 16.7 ms
/// budget it spends.
#[test]
#[ignore]
fn taint_cost_at_400_ponds() {
    let f = cells(1.0, 1.0);
    let terrains: Vec<SnapTerrain> = (0..400)
        .map(|i| SnapTerrain {
            kind: 1,
            pos: crate::types::Vec2 {
                x: (i as f32 * 57.0) % 1280.0,
                y: (i as f32 * 41.0) % 720.0,
            },
            radius: 64.0,
            water: Some(f.clone()),
            ..SnapTerrain::default()
        })
        .collect();
    let snap = Snapshot {
        terrains,
        ..Snapshot::default()
    };
    for _ in 0..3 {
        let _ = crate::battle::field::shape(&snap, &[], 1280.0, 720.0);
    }
    let t = std::time::Instant::now();
    for _ in 0..50 {
        let _ = crate::battle::field::shape(&snap, &[], 1280.0, 720.0);
    }
    let per = t.elapsed().as_secs_f64() / 50.0;
    println!("TAINT 400 ponds: {:.2} ms per frame", per * 1e3);
    assert!(per < 0.0167, "{per:.4} s exceeds one 60 Hz frame");
}
