//! The shared water field: overlapping windows merge into one, and the layer paints an
//! overlap once instead of once per footprint.

use super::*;
use crate::battle::terrain_water::WATER_BAND;
use crate::sim::snapshot::{SnapTerrain, Snapshot};
use crate::sim::terrain_mask::WaterCells;
use crate::types::Vec2;
use rune::shape::Op;

fn window(cols: u16, rows: u16, deep: f32) -> WaterCells {
    let n = usize::from(cols) * usize::from(rows);
    WaterCells {
        cols,
        rows,
        cell: 8.0,
        level: vec![1.0; n],
        wet: vec![1.0; n],
        deep: vec![deep; n],
        taint: Vec::new(),
        ripple: None,
    }
}

fn pond(x: f32, y: f32, w: WaterCells) -> SnapTerrain {
    SnapTerrain {
        kind: 1,
        pos: Vec2 { x, y },
        radius: 40.0,
        water: Some(w),
        ..SnapTerrain::default()
    }
}

#[test]
fn overlapping_windows_merge_into_one_field() {
    // Two 5x5 windows two cells apart: the union is 7 cells wide, every cell covered once.
    let a = pond(100.0, 100.0, window(5, 5, 0.25));
    let b = pond(116.0, 100.0, window(5, 5, 0.75));
    let u = WaterUnion::of(&[a, b]).expect("two windows merge");
    assert_eq!(u.cells.cols, 7);
    assert_eq!(u.cells.rows, 5);
    // The overlap keeps the deeper reading, and no cell is outside both windows.
    assert_eq!(u.cells.deep[0], 0.25);
    assert_eq!(u.cells.deep[2], 0.75);
    assert_eq!(u.cells.deep[6], 0.75);
    assert!(u.cells.deep.iter().all(|&d| d > 0.0));
}

#[test]
fn two_disjoint_ponds_keep_two_outlines() {
    // Far apart on the lattice: the outline is per body, never one loop spanning the gap.
    let a = pond(100.0, 100.0, window(3, 3, 0.5));
    let b = pond(400.0, 300.0, window(3, 3, 0.5));
    let u = WaterUnion::of(&[a, b]).expect("two windows merge");
    let loops = super::super::terrain_cells::outline(&u.cells, &u.lat);
    assert_eq!(loops.len(), 2, "two ponds drew {} outlines", loops.len());
}

#[test]
fn an_overlap_does_not_double_paint() {
    let snap = Snapshot {
        terrains: vec![
            pond(100.0, 100.0, window(5, 5, 0.0)),
            pond(116.0, 100.0, window(5, 5, 0.0)),
        ],
        ..Snapshot::default()
    };
    let sh = crate::battle::field::shape(&snap, &[], 1280.0, 720.0);
    let band = sh
        .ops
        .iter()
        .filter(|op| match op {
            Op::FillCompound { color, .. } => (color.r - WATER_BAND.0).abs() < 1e-3,
            _ => false,
        })
        .count();
    // One band, so one fill for the whole union: per-footprint drawing made two that overlapped.
    assert_eq!(band, 1, "the overlap painted {band} times");
}
