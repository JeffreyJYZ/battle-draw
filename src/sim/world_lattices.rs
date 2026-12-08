//! The world's lattices, rebuilt from its own state: the unit spatial grid and
//! the water/ice fluid fields.
//!
//! Split from [`super`] so the world entity stays one readable file under the
//! repo's line cap.

use super::super::terrain_ice::IceField;
use super::super::terrain_mask::WaterField;
use super::World;

impl World {
    /// Bucket every live unit into the spatial grid by cell.
    pub fn rebuild_grid(&mut self) {
        let cols = (self.w / self.grid_cell).ceil() as usize + 1;
        let rows = (self.h / self.grid_cell).ceil() as usize + 1;
        let n = cols * rows;
        if self.grid.len() != n {
            self.grid = vec![Vec::new(); n];
        }
        for b in &mut self.grid {
            b.clear();
        }
        for (i, u) in self.units.iter().enumerate() {
            if !u.alive {
                continue;
            }
            let cx = (u.pos.x / self.grid_cell) as usize;
            let cy = (u.pos.y / self.grid_cell) as usize;
            let idx = cy.min(rows - 1) * cols + cx.min(cols - 1);
            self.grid[idx].push(i);
        }
    }

    /// Rebuild the fluid fields from `terrains`: one water field over the whole
    /// map and the ice sheet on the same lattice. A ripple already running on
    /// the water field is carried across, so a rebuild never stills it.
    pub fn rebuild_water(&mut self) {
        let ripple = self.water.ripple().cloned();
        let mut water = WaterField::over(&self.terrains, self.w, self.h);
        if let Some(r) = ripple {
            water = water.with_ripple_field(r);
        }
        self.water = water;
        self.ice = IceField::over(&self.terrains, self.w, self.h);
    }

    /// Start the water surface's ripple, sized to the map, unless one already
    /// runs. From then on [`Self::rebuild_water`] preserves it.
    pub fn attach_ripple(&mut self) {
        if self.water.ripple().is_none() {
            let water = std::mem::take(&mut self.water);
            self.water = water.with_ripple(self.w, self.h);
        }
    }

    /// The bundle's `depthAt` (`c3e6031.pretty.js:12002-12009`): the water's
    /// level at a point, zero where a live ice cell covers it. The ice field is
    /// the live per-cell one, so a cell a blast has broken reads as water again.
    pub fn depth_at(&self, p: crate::types::Vec2) -> f32 {
        if self.ice.frozen_at(p, &self.water) {
            0.0
        } else {
            self.water.depth_at(p)
        }
    }

    /// The bundle's `depthUnder` (`c3e6031.pretty.js:12011-12017`): the water's
    /// own level at a point, whether or not a live ice sheet covers it. The
    /// water pass's wake reads this (`e.wetAt`, `:12250-12256`), so a body on a
    /// frozen pond still has water under it.
    pub fn depth_under(&self, p: crate::types::Vec2) -> f32 {
        self.water.depth_under(p)
    }
}
