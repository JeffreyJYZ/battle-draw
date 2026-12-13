//! The water layer's shared field: every water row merged once onto one lattice.
//! `water.frag` samples ONE mask over the battle (`c3e6031.pretty.js:24503-24516`), so
//! overlapping dabs are one pond painted once; merging the per-footprint windows recovers it.

use super::terrain_cells::{Lattice, cover};
use crate::sim::snapshot::SnapTerrain;
use crate::sim::terrain_cells::TILE;
use crate::sim::terrain_mask::{RippleView, WaterCells};

/// How close two dab centres may sit, in radii sum, for the painted field to bridge them:
/// dabs stamp at fixed 40 px spacing whatever the radius, so narrow dabs never touch; the
/// bundle paints a capsule between pointer points (`paintWater`, `:9619`), reproduced here.
pub const BRIDGE_DIST: f32 = 1.75;

/// Every water row's window merged into one field on the shared lattice.
#[derive(Clone, Debug)]
pub struct WaterUnion {
    pub cells: WaterCells,
    pub lat: Lattice,
}
fn cell_at(x0: f32, y0: f32, cell: f32, cols: usize, rows: usize, p: [f32; 2]) -> usize {
    let c = (((p[0] - x0) / cell).floor() as isize).clamp(0, cols as isize - 1) as usize;
    let r = (((p[1] - y0) / cell).floor() as isize).clamp(0, rows as isize - 1) as usize;
    r * cols + c
}

impl WaterUnion {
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
        bridge(
            &windows, &mut level, &mut wet, &mut deep, x0, y0, cell, cols, rws,
        );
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

/// Paint the capsule between consecutive close dabs into the merged mask (`paintCapsule`):
/// a cell within the smaller dab's radius of the segment takes a floor from the centres'
/// values, scaled by its distance inside the capsule edge (edge cells are shore cells:
/// thin wet, not deep); flooding at centre values painted a solid bar at every joint.
fn bridge(
    windows: &[(&SnapTerrain, &WaterCells)],
    level: &mut [f32],
    wet: &mut [f32],
    deep: &mut [f32],
    x0: f32,
    y0: f32,
    cell: f32,
    cols: usize,
    rows: usize,
) {
    let centre =
        |t: &SnapTerrain, ch: &[f32]| ch[cell_at(x0, y0, cell, cols, rows, [t.pos.x, t.pos.y])];
    for pair in windows.windows(2) {
        let (a, b) = (pair[0].0, pair[1].0);
        let (dx, dy) = (b.pos.x - a.pos.x, b.pos.y - a.pos.y);
        let dist = dx.hypot(dy);
        if dist == 0.0 || dist > BRIDGE_DIST * (a.radius + b.radius) {
            continue;
        }
        // Past the dab radius by half a cell, to cover corner cells a strict radius misses.
        let capsule = a.radius.min(b.radius) + cell * 0.5;
        let (dl, ll) = (
            0.5 * (centre(a, deep) + centre(b, deep)),
            0.5 * (centre(a, level) + centre(b, level)),
        );
        for r in 0..rows {
            for c in 0..cols {
                let j = r * cols + c;
                let (px, py) = (
                    x0 + (c as f32 + 0.5) * cell - a.pos.x,
                    y0 + (r as f32 + 0.5) * cell - a.pos.y,
                );
                let s = ((px * dx + py * dy) / (dist * dist)).clamp(0.0, 1.0);
                let d = (px - dx * s).hypot(py - dy * s);
                if d <= capsule {
                    // Shore distance inside the capsule, in cells: wet softens in over the
                    // first cell or two, deep only past a cell and a half.
                    let shore = (capsule - d) / cell;
                    wet[j] = wet[j].max((0.25 + 0.375 * shore).clamp(0.0, 1.0));
                    deep[j] = deep[j].max(dl * ((shore - 1.0) / 2.0).clamp(0.0, 1.0));
                    level[j] = level[j].max(ll * (shore / 2.5).clamp(0.0, 1.0));
                }
            }
        }
    }
}

/// Every row's ripple window merged into one (all read the same height field).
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

#[cfg(test)]
#[path = "terrain_water_union_long_tests.rs"]
mod long_tests;
