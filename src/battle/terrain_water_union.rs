//! The water layer's shared field: every water row's window merged once onto one lattice.
//!
//! `water.frag` samples ONE mask texture over the whole battle and draws it on one quad
//! (`c3e6031.pretty.js:24503-24516`), so two overlapping dabs are one pond painted once. The
//! snapshot publishes a window per footprint (`WaterCells`), and every window is cut from the
//! same `WaterField` (`src/sim/terrain_mask_field.rs`), so merging the windows recovers that
//! field: a cell covered twice carries the same value twice and is drawn once.

use super::terrain_cells::{Lattice, cover};
use crate::sim::snapshot::SnapTerrain;
use crate::sim::terrain_cells::TILE;
use crate::sim::terrain_mask::{RippleView, WaterCells};

/// Every water row's window merged into one field on the shared lattice.
#[derive(Clone, Debug)]
pub struct WaterUnion {
    /// The merged channels, its ripple window merged from every row's.
    pub cells: WaterCells,
    /// The lattice the merged cells sit on, anchored like the sim's own grid.
    pub lat: Lattice,
}

/// The cell of `lat` holding the world point `p`, clamped onto the grid.
fn cell_at(x0: f32, y0: f32, cell: f32, cols: usize, rows: usize, p: [f32; 2]) -> usize {
    let c = (((p[0] - x0) / cell).floor() as isize).clamp(0, cols as isize - 1) as usize;
    let r = (((p[1] - y0) / cell).floor() as isize).clamp(0, rows as isize - 1) as usize;
    r * cols + c
}

impl WaterUnion {
    /// Merge every published water window in `rows`; `None` when none carries cells.
    pub fn of(rows: &[SnapTerrain]) -> Option<Self> {
        let windows: Vec<(&SnapTerrain, &WaterCells)> = rows
            .iter()
            .filter(|t| t.kind == super::terrain_layer::KIND_WATER)
            .filter_map(|t| Some((t, t.water.as_ref()?)))
            .filter(|(_, w)| w.cols > 0 && w.rows > 0)
            .collect();
        let cell = windows
            .iter()
            .map(|(_, w)| w.cell)
            .find(|&c| c > 0.0)
            .unwrap_or(TILE);
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for (t, w) in &windows {
            let l = Lattice::of(w, t.pos, t.radius);
            x0 = x0.min(l.x0);
            y0 = y0.min(l.y0);
            x1 = x1.max(l.left(l.cols));
            y1 = y1.max(l.top(l.rows));
        }
        if x0 >= x1 || y0 >= y1 {
            return None;
        }
        let (cols, rws) = (
            ((x1 - x0) / cell).round() as usize,
            ((y1 - y0) / cell).round() as usize,
        );
        let n = cols * rws;
        let (mut level, mut wet, mut deep) = (vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]);
        let mut taint = vec![0.0f32; n];
        for (t, w) in &windows {
            let l = Lattice::of(w, t.pos, t.radius);
            for r in 0..l.rows {
                for c in 0..l.cols {
                    let i = r * l.cols + c;
                    let p = [l.left(c) + l.cell * 0.5, l.top(r) + l.cell * 0.5];
                    let j = cell_at(x0, y0, cell, cols, rws, p);
                    level[j] = level[j].max(w.level_at(i));
                    wet[j] = wet[j].max(cover(w, i));
                    deep[j] = deep[j].max(w.deep_at(i));
                    taint[j] = taint[j].max(w.taint_at(i));
                }
            }
        }
        Some(Self {
            cells: WaterCells {
                cols: cols as u16,
                rows: rws as u16,
                cell,
                level,
                wet,
                deep,
                taint,
                ripple: merge_ripple(&windows),
            },
            lat: Lattice {
                x0,
                y0,
                cell,
                cols,
                rows: rws,
            },
        })
    }
}

/// Every row's ripple window merged into one: all of them read the same height field, so a
/// cell two windows share carries one height, and the union covers the whole water body.
fn merge_ripple(rows: &[(&SnapTerrain, &WaterCells)]) -> Option<RippleView> {
    let first = rows.iter().find_map(|(_, w)| w.ripple.as_ref())?;
    let cell = first.cell;
    let views: Vec<&RippleView> = rows
        .iter()
        .filter_map(|(_, w)| w.ripple.as_ref())
        .filter(|v| v.cell == cell && v.cols > 0 && v.rows > 0)
        .collect();
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for v in &views {
        x0 = x0.min(v.x0);
        y0 = y0.min(v.y0);
        x1 = x1.max(v.x0 + v.cols as f32 * cell);
        y1 = y1.max(v.y0 + v.rows as f32 * cell);
    }
    if x0 >= x1 || y0 >= y1 {
        return None;
    }
    let (cols, rws) = (
        ((x1 - x0) / cell).round() as usize,
        ((y1 - y0) / cell).round() as usize,
    );
    let mut height = vec![0.0; cols * rws];
    for v in &views {
        for r in 0..v.rows {
            for c in 0..v.cols {
                let p = [
                    v.x0 + (c as f32 + 0.5) * cell,
                    v.y0 + (r as f32 + 0.5) * cell,
                ];
                height[cell_at(x0, y0, cell, cols, rws, p)] = v.height[r * v.cols + c];
            }
        }
    }
    Some(RippleView {
        x0,
        y0,
        cols,
        rows: rws,
        cell,
        height,
    })
}

#[cfg(test)]
#[path = "terrain_water_union_tests.rs"]
mod tests;
