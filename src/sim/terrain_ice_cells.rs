//! The ice sheet's uploaded channels, per cell (`c3e6031.pretty.js:24695-24727`).
//!
//! The layer upload keeps four things per cell: the mask `hp > 0` softened
//! twice, the crack level from hp, the water's deep underlay and an opaque
//! alpha. [`IceField::cells_view`] is the first two over the field's own
//! lattice, so a renderer can index a cell by its world position; the underlay
//! stays [`IceField::under`] and the mean crack stays [`super::super::IceSheet`].

use super::super::IceCells;
use super::IceField;
use crate::sim::terrain_cells::{TILE, soften};

impl IceField {
    /// The uploaded channels over the field's lattice (`:24695-24727`): the
    /// mask is `hp > 0` through `soften` (the bundle's two `bt` passes), and
    /// the crack is [`Self::crack_at`] per cell.
    pub fn cells_view(&self) -> IceCells {
        let grid = self.grid;
        let live: Vec<f32> = (0..grid.cells())
            .map(|i| if self.hp_at_index(i) > 0.0 { 1.0 } else { 0.0 })
            .collect();
        IceCells {
            x0: grid.x0 as f32 * TILE,
            y0: grid.y0 as f32 * TILE,
            cell: TILE,
            cols: grid.cols,
            rows: grid.rows,
            mask: soften(&live, grid.cols, grid.rows),
            crack: (0..grid.cells()).map(|i| self.crack_at(i)).collect(),
        }
    }
}
