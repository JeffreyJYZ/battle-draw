//! The one water field for a battle: the bundle's `WaterField` over a shared
//! lattice (`c3e6031.pretty.js:11965-12209`).
//!
//! Every water footprint is painted into the same grid before the shore pass,
//! so two overlapping dabs are one pond with one depth ramp, and the accessors
//! are the reference's own (`depthAt`, `depthUnder`, `shoreAt`, `isDeepAt`).
//! A footprint's [`WaterCells`] is a window copy of the arrays, which keeps the
//! snapshot row small while its values come from the shared field.

use super::super::terrain::{Terrain, TerrainKind};
use super::super::terrain_cells::TILE;
use super::ripple::RippleField;
use super::{DEEP_LEVEL, WET_LEVEL, WaterCells, channels, shelve_level};
use crate::sim::grid::FieldGrid;
use crate::types::Vec2;

/// How far past a footprint [`WaterField::local`] widens its lattice: the shore
/// distance saturates at three cells and the channel soften reaches two more,
/// so a five-tile margin makes the window's values exact for its interior.
pub const LOCAL_MARGIN: f32 = 5.0 * TILE;

/// One `WaterField`: the union of every water footprint, its shore distance and
/// the level/wet/deep channels the water and ice shaders sample.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaterField {
    grid: FieldGrid,
    /// Painted cells, 1 inside any water footprint (`depth`).
    depth: Vec<f32>,
    /// Chamfer distance to the nearest dry cell (`shore`, `:12103-12127`).
    shore: Vec<u8>,
    /// The depth ramp (`level`, `:12129`).
    level: Vec<f32>,
    /// The shader's red channel: wet, softened twice.
    wet: Vec<f32>,
    /// The shader's green channel: deep, softened twice.
    deep: Vec<f32>,
    /// Connected wet bodies (`pond`, `:12218-12249`): each cell's pond id, -1
    /// dry. The Piranha's frozen-prey arm compares two points' ids.
    pond: Vec<i32>,
    /// Cells whose level counts as wet (`level >= 0.05`).
    cells: usize,
    /// Cells past the deep threshold.
    deep_cells: usize,
    /// The surface's ripple height field, when the battle runs one.
    ripple: Option<RippleField>,
    /// Per-cell taint expiry (`taint`, `:11968`), seconds; 0 never.
    taint: Vec<f32>,
    /// When each cell first caught (`taintSince`, `:11969`).
    taint_since: Vec<f32>,
    /// The latest expiry anywhere (`taintEnds`, `:11971`).
    taint_ends: f32,
    /// Bumped on a visible change (`taintVersion`, `:11970`).
    taint_version: u32,
    /// Spread passes run (`spreadSteps`, `:11980`).
    spread_steps: u32,
}

impl WaterField {
    /// The whole map's field: the reference's one grid over the battle.
    pub fn over(terrains: &[Terrain], w: f32, h: f32) -> Self {
        Self::in_grid(FieldGrid::world(w, h), terrains)
    }

    /// The field around one footprint, wide enough that the footprint's own
    /// values match a world-sized field. Used when only one row is published.
    pub fn local(t: &Terrain, terrains: &[Terrain]) -> Self {
        Self::in_grid(FieldGrid::around(t.pos, t.radius, LOCAL_MARGIN), terrains)
    }

    /// Paint every water footprint into `grid`, then shelve once.
    pub fn in_grid(grid: FieldGrid, terrains: &[Terrain]) -> Self {
        let n = grid.cells();
        let mut f = Self {
            grid,
            depth: vec![0.0; n],
            shore: vec![0; n],
            level: vec![0.0; n],
            wet: vec![0.0; n],
            deep: vec![0.0; n],
            pond: Vec::new(),
            cells: 0,
            deep_cells: 0,
            ripple: None,
            taint: vec![0.0; n],
            taint_since: vec![0.0; n],
            taint_ends: 0.0,
            taint_version: 0,
            spread_steps: 0,
        };
        for t in terrains {
            f.paint(t);
        }
        f.recount();
        f
    }

    /// Attach the surface's ripple height field, sized to the map.
    pub fn with_ripple(mut self, w: f32, h: f32) -> Self {
        self.ripple = Some(RippleField::over(w, h));
        self
    }

    /// Reattach an already-running ripple, e.g. after [`Self::over`] rebuilt
    /// the field around it: the ripple keeps its heights and pending splats.
    pub fn with_ripple_field(mut self, ripple: RippleField) -> Self {
        self.ripple = Some(ripple);
        self
    }

    pub fn ripple(&self) -> Option<&RippleField> {
        self.ripple.as_ref()
    }

    /// Queue a ripple bump at a world point.
    pub fn splat(&mut self, pos: Vec2, radius: f32, strength: f32) {
        if let Some(r) = &mut self.ripple {
            r.splat(pos, radius, strength);
        }
    }

    /// Advance the ripple by `dt`, held flat off this field's water.
    pub fn step_ripple(&mut self, dt: f32) {
        // The step reads the wet channel while writing the ripple, so the ripple is
        // moved out for the call and put back: two disjoint fields, one borrow.
        let Some(mut r) = self.ripple.take() else {
            return;
        };
        r.step(dt, Some(self));
        self.ripple = Some(r);
    }

    /// `paintCapsule` (`:12050-12087`): every cell whose centre the footprint
    /// covers becomes depth 1. Only the footprint's window is visited.
    fn paint(&mut self, t: &Terrain) {
        if t.kind != TerrainKind::Water {
            return;
        }
        let (c0, r0, cols, rows) = self.grid.window(t.pos, t.radius);
        for r in r0..r0 + rows {
            for c in c0..c0 + cols {
                if t.contains(self.grid.centre_at(c, r)) {
                    self.depth[r * self.grid.cols + c] = 1.0;
                }
            }
        }
    }

    /// `recount` (`:12091-12100`): shelve, build both channels, count.
    fn recount(&mut self) {
        let (cols, rows) = (self.grid.cols, self.grid.rows);
        let (shore, level) = shelve_level(&self.depth, cols, rows);
        let (wet, deep) = channels(&level, cols, rows);
        self.cells = level.iter().filter(|&&l| l >= WET_LEVEL).count();
        self.deep_cells = level.iter().filter(|&&l| l >= DEEP_LEVEL).count();
        self.shore = shore;
        self.level = level;
        self.wet = wet;
        self.deep = deep;
        self.label_ponds();
    }
}

#[path = "terrain_mask_field_query.rs"]
mod query;

#[path = "terrain_mask_taint.rs"]
mod taint;

#[cfg(test)]
#[path = "terrain_mask_field_tests.rs"]
mod tests;
