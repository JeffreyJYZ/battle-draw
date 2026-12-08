//! The per-cell water under an ice sheet: the blue channel `ice.frag` tints the lake with.
//!
//! The bundle softens the water field's deep mask under each ice cell (`c3e6031.pretty.js:
//! 24706-24710`). A snapshot row carries that mask only for a water footprint, so an ice row
//! reads the water rows covering it instead: the water, ice and ripple fields share one 8 px
//! lattice (`:11982-11985`, `src/sim/grid.rs`), and every water row is a window onto it.
//! [`deep_grid`] merges those windows once a frame, so many ice sheets over one lake cost one
//! pass each, not one pass per water row.

use crate::sim::snapshot::{SnapTerrain, Snapshot};
use crate::sim::terrain_mask::WaterCells;

/// A footprint's window on the fluid lattice: the first cell's left/top edge and the cell
/// count, the anchor `FieldGrid::around` uses (`src/sim/grid.rs`).
fn span(pos: f32, radius: f32, cell: f32) -> (f32, usize) {
    let a = ((pos - radius) / cell).floor();
    let b = ((pos + radius) / cell).floor();
    (a * cell, (b - a + 1.0) as usize)
}

/// Every water row's deep channel merged onto one lattice: the water field the ice tints by.
pub struct DeepGrid {
    x0: f32,
    y0: f32,
    cell: f32,
    cols: usize,
    rows: usize,
    deep: Vec<f32>,
}

impl DeepGrid {
    /// The softened deep mask at a world point, 0 off the grid.
    fn at(&self, x: f32, y: f32) -> f32 {
        let c = ((x - self.x0) / self.cell).floor();
        let r = ((y - self.y0) / self.cell).floor();
        if c < 0.0 || r < 0.0 || c >= self.cols as f32 || r >= self.rows as f32 {
            return 0.0;
        }
        self.deep[r as usize * self.cols + c as usize]
    }
}

/// Merge the deep channel of every water row in `snap`, or `None` when it has none.
pub fn deep_grid(snap: &Snapshot) -> Option<DeepGrid> {
    let u = crate::battle::terrain_water_union::WaterUnion::of(&snap.terrains)?;
    Some(DeepGrid {
        x0: u.lat.x0,
        y0: u.lat.y0,
        cell: u.lat.cell,
        cols: u.lat.cols,
        rows: u.lat.rows,
        deep: u.cells.deep,
    })
}

/// The per-cell water under an ice sheet whose own row carries no water window: the merged deep
/// mask read on the sheet's own lattice. `None` when nothing deep lies under it.
pub fn underlay(grid: Option<&DeepGrid>, t: &SnapTerrain) -> Option<WaterCells> {
    // The row's own window is already the exact field, and a land sheet has nothing to tint.
    if t.water.is_some() || !t.ice.as_ref()?.lake {
        return None;
    }
    let grid = grid?;
    let (x0, cols) = span(t.pos.x, t.radius, grid.cell);
    let (y0, rws) = span(t.pos.y, t.radius, grid.cell);
    let mut deep = Vec::with_capacity(cols * rws);
    for r in 0..rws {
        for c in 0..cols {
            let x = x0 + (c as f32 + 0.5) * grid.cell;
            let y = y0 + (r as f32 + 0.5) * grid.cell;
            deep.push(grid.at(x, y));
        }
    }
    if deep.iter().all(|&d| d <= 0.0) {
        return None;
    }
    let wet = deep
        .iter()
        .map(|&d| if d > 0.0 { 1.0 } else { 0.0 })
        .collect();
    Some(WaterCells {
        cols: cols as u16,
        rows: rws as u16,
        cell: grid.cell,
        level: deep.clone(),
        wet,
        deep,
        taint: Vec::new(),
        ripple: None,
    })
}
