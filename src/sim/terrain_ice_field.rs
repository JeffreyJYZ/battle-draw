//! The ice sheet's per-cell hp, the bundle's module 1081 (`c3e6031.pretty.js:1276-1388`).
//! A painted cell starts at hp 1; `harm` (`:1348-1376`) takes reached cells down
//! by `damage * (1 - d/reach * (1 - minFactor))`, and the upload (`:24712-24723`)
//! maps hp to the crack channel and the water's deep mask to the underlay.

use super::super::terrain::{Terrain, TerrainKind};
use super::super::terrain_cells::TILE;
use super::super::terrain_consts::ICE_HP;
use super::super::terrain_mask::{FieldGrid, WaterField};
use super::ICE_CRACK_AT;
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// One ice sheet's hp grid: the same lattice as the water field, so the
/// underlay is a cell-for-cell read (`WaterField.ice`, `:11978`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IceField {
    grid: FieldGrid,
    /// Per-cell hp, 0 broken .. [`ICE_HP`] whole.
    hp: Vec<f32>,
    /// Cells still holding ice.
    cells: usize,
    version: u32,
    /// Cells that fell to a crack mark this step, and cells that broke.
    cracked: Vec<usize>,
    broken: Vec<usize>,
}

impl IceField {
    /// The whole map's sheet: every ice footprint painted into one lattice.
    pub fn over(terrains: &[Terrain], w: f32, h: f32) -> Self {
        Self::in_grid(FieldGrid::world(w, h), terrains)
    }

    pub fn in_grid(grid: FieldGrid, terrains: &[Terrain]) -> Self {
        let mut f = Self {
            grid,
            hp: vec![0.0; grid.cells()],
            cells: 0,
            version: 0,
            cracked: Vec::new(),
            broken: Vec::new(),
        };
        for t in terrains {
            f.paint(t);
        }
        f.recount();
        f
    }

    /// `paintCapsule` (`:1313-1347`): a footprint's cells take its hp.
    pub fn paint(&mut self, t: &Terrain) {
        if t.kind != TerrainKind::Ice {
            return;
        }
        let hp = t.hp.clamp(0.0, ICE_HP);
        if hp <= 0.0 {
            return;
        }
        let (c0, r0, cols, rows) = self.grid.window(t.pos, t.radius);
        for r in r0..r0 + rows {
            for c in c0..c0 + cols {
                if t.contains(self.grid.centre_at(c, r)) {
                    self.hp[r * self.grid.cols + c] = hp;
                }
            }
        }
    }

    /// `harm` (`:1348-1376`): damage every live cell within `reach` of `at`,
    /// falling to `min_factor` at the rim. Returns whether anything was hit.
    pub fn harm(&mut self, at: Vec2, reach: f32, damage: f32, min_factor: f32) -> bool {
        if self.cells == 0 || damage <= 0.0 {
            return false;
        }
        let h = reach.max(0.5 * TILE);
        let mut hit = false;
        for r in 0..self.grid.rows {
            for c in 0..self.grid.cols {
                let i = r * self.grid.cols + c;
                if self.hp[i] <= 0.0 {
                    continue;
                }
                let d = ((c as f32 + 0.5) * TILE - at.x).det_hypot((r as f32 + 0.5) * TILE - at.y);
                if d > h {
                    continue;
                }
                let before = self.hp[i];
                self.hp[i] -= damage * (1.0 - (d / h) * (1.0 - min_factor));
                let now = self.hp[i];
                if (before > ICE_CRACK_AT && now <= ICE_CRACK_AT)
                    || (before > ICE_CRACK_AT / 2.0 && now <= ICE_CRACK_AT / 2.0)
                {
                    self.cracked.push(i);
                }
                if now <= 0.0 {
                    self.hp[i] = 0.0;
                    self.cells -= 1;
                    self.broken.push(i);
                }
                hit = true;
            }
        }
        if hit {
            self.version += 1;
        }
        hit
    }

    fn recount(&mut self) {
        self.cells = self.hp.iter().filter(|&&h| h > 0.0).count();
        self.version += 1;
    }

    pub fn grid(&self) -> FieldGrid {
        self.grid
    }

    pub fn cells(&self) -> usize {
        self.cells
    }

    pub fn version(&self) -> u32 {
        self.version
    }

    pub fn broken(&self) -> &[usize] {
        &self.broken
    }

    pub fn cracked(&self) -> &[usize] {
        &self.cracked
    }

    pub fn hp_at_index(&self, i: usize) -> f32 {
        self.hp.get(i).copied().unwrap_or(0.0)
    }

    pub fn hp_at(&self, p: Vec2) -> f32 {
        self.grid.index(p).map_or(0.0, |i| self.hp[i])
    }

    /// The shader's green at cell `i`: the crack level from that cell's hp
    /// (`:24712-24719`).
    pub fn crack_at(&self, i: usize) -> f32 {
        super::crack_of(self.hp_at_index(i))
    }

    /// One footprint's summary of the live sheet: the mean crack over the cells
    /// it covers and whether deep water lies under it, the channels
    /// [`super::IceSheet`] carries.
    pub fn sheet(&self, t: &Terrain, water: &WaterField) -> super::IceSheet {
        let (mut sum, mut n) = (0.0, 0u32);
        for i in 0..self.grid.cells() {
            if t.contains(self.grid.centre(i)) && self.hp[i] > 0.0 {
                sum += self.crack_at(i);
                n += 1;
            }
        }
        super::IceSheet {
            crack: if n == 0 { 0.0 } else { sum / n as f32 },
            lake: water.deepest_under(t) >= 0.5,
        }
    }

    /// The blue underlay: the water's deep mask under every live ice cell
    /// (`:24706-24710`).
    pub fn under(&self, water: &WaterField) -> Vec<f32> {
        (0..self.grid.cells())
            .map(|i| {
                if self.hp[i] > 0.0 {
                    water.deep_at(self.grid.centre(i))
                } else {
                    0.0
                }
            })
            .collect()
    }

    /// `frozenAt` (`:12019-12027`): a live ice cell over water at least
    /// [`WET_LEVEL`] deep (`n.hp[c] > 0 && this.level[c] >= f`, `f` = module
    /// 461's wet threshold). A dry ice dab is not frozen ground.
    pub fn frozen_at(&self, p: Vec2, water: &WaterField) -> bool {
        self.hp_at(p) > 0.0 && water.depth_at(p) >= crate::sim::terrain_mask::WET_LEVEL
    }

    pub fn take_events(&mut self) -> (Vec<usize>, Vec<usize>) {
        (
            std::mem::take(&mut self.cracked),
            std::mem::take(&mut self.broken),
        )
    }
}

#[cfg(test)]
#[path = "terrain_ice_field_tests.rs"]
mod tests;

#[path = "terrain_ice_cells.rs"]
mod cells;
