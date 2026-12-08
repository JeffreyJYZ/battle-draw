//! The water field's query surface: the reference's accessors and one
//! footprint's window onto the shared arrays.
//!
//! A child module of [`super`] so it reads the field's own storage, split out
//! only to keep each file under the repo's line cap.

use super::{DEEP_LEVEL, WaterCells, WaterField};
use crate::sim::terrain::Terrain;
use crate::sim::terrain_cells::TILE;
use crate::types::Vec2;

impl WaterField {
    pub fn grid(&self) -> super::FieldGrid {
        self.grid
    }

    pub fn cells(&self) -> usize {
        self.cells
    }

    pub fn deep_cells(&self) -> usize {
        self.deep_cells
    }

    pub fn level_at_index(&self, i: usize) -> f32 {
        self.level.get(i).copied().unwrap_or(0.0)
    }

    pub fn wet_at_index(&self, i: usize) -> f32 {
        self.wet.get(i).copied().unwrap_or(0.0)
    }

    pub fn deep_at_index(&self, i: usize) -> f32 {
        self.deep.get(i).copied().unwrap_or(0.0)
    }

    /// `depthAt` (`:12002`): the level at a world point.
    pub fn depth_at(&self, p: Vec2) -> f32 {
        self.grid.index(p).map_or(0.0, |i| self.level[i])
    }

    /// `depthUnder` (`:12011`): the level ignoring anything frozen on top.
    pub fn depth_under(&self, p: Vec2) -> f32 {
        self.depth_at(p)
    }

    /// `shoreAt` (`:12191`): the chamfer shore distance at a world point.
    pub fn shore_at(&self, p: Vec2) -> u8 {
        self.grid.index(p).map_or(0, |i| self.shore[i])
    }

    /// `isDeepAt` (`:12028`): past the deep threshold.
    pub fn is_deep_at(&self, p: Vec2) -> bool {
        self.deep_cells > 0 && self.depth_at(p) >= DEEP_LEVEL
    }

    /// The softened deep channel at a world point: the ice sheet's blue.
    pub fn deep_at(&self, p: Vec2) -> f32 {
        self.grid.index(p).map_or(0.0, |i| self.deep[i])
    }

    /// The softened wet channel at a world point.
    pub fn wet_at(&self, p: Vec2) -> f32 {
        self.grid.index(p).map_or(0.0, |i| self.wet[i])
    }

    /// The highest deep reading over the cells a footprint covers: the ice
    /// sheet's lake tint, taken where it actually lies.
    pub fn deepest_under(&self, t: &Terrain) -> f32 {
        let mut hi = 0.0f32;
        for i in 0..self.grid.cells() {
            if t.contains(self.grid.centre(i)) {
                hi = hi.max(self.deep[i]);
            }
        }
        hi
    }

    /// One footprint's window onto the shared field, as the snapshot's row.
    pub fn window(&self, t: &Terrain) -> WaterCells {
        self.window_at(t, 0.0)
    }

    /// [`Self::window`] at a battle time, so the taint channel is the shader's
    /// blue at that instant rather than its value at zero.
    pub fn window_at(&self, t: &Terrain, time: f32) -> WaterCells {
        let (c0, r0, cols, rows) = self.grid.window(t.pos, t.radius);
        let channel = self.taint_channel(time);
        let mut level = Vec::with_capacity(cols * rows);
        let mut wet = Vec::with_capacity(cols * rows);
        let mut deep = Vec::with_capacity(cols * rows);
        let mut taint = Vec::with_capacity(cols * rows);
        for r in r0..r0 + rows {
            for c in c0..c0 + cols {
                let i = r * self.grid.cols + c;
                level.push(self.level[i]);
                wet.push(self.wet[i]);
                deep.push(self.deep[i]);
                taint.push(channel[i]);
            }
        }
        WaterCells {
            cols: cols as u16,
            rows: rows as u16,
            cell: TILE,
            level,
            wet,
            deep,
            taint,
            ripple: self.ripple.as_ref().map(|r| r.view_of(t)),
        }
    }
}
