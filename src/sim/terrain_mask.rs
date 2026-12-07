//! Per-cell water depth: the ramp `water.frag` samples, generated the way the
//! bundle generates its mask.
//!
//! `WaterField.shelve` (`c3e6031.pretty.js:12101-12130`): a painted cell starts
//! at depth 1; two chamfer passes give every cell its 8-connected distance to
//! the nearest dry cell (capped at 12); that shore distance becomes the `level`
//! ramp (`:12129`). The renderer uploads `level >= 0.05` as the mask's red and
//! `level >= 0.75` as its green, each softened by two 3x3 box blurs
//! (`:24551-24559`; the thresholds are module 461's `f`, `l`, `d` at
//! `:11952-11956`).

use super::terrain::{Terrain, TerrainKind};
use super::terrain_cells::{Grid, TILE, shelve, soften, threshold};

/// The level at which a cell counts as wet (module 461 `f`, `:11956`).
pub const WET_LEVEL: f32 = 0.05;
/// The shallow band's level (module 461 `l`, `:11953`), the `u_shallow` uniform.
pub const SHALLOW_LEVEL: f32 = 0.45;
/// The level past which a cell is deep (module 461 `d`, `:11955`), `u_deep`.
pub const DEEP_LEVEL: f32 = 0.75;
/// The shore distance's own cap (`o[t] = 12`, `:12103`).
const SHORE_CAP: u8 = 12;

/// Per-cell water depth: the bundle's `level` ramp and the two channels
/// `water.frag` samples.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaterCells {
    pub cols: u16,
    pub rows: u16,
    pub cell: f32,
    /// The bundle's `WaterField.level` (`:12129`): 0 dry .. 1 deep.
    pub level: Vec<f32>,
    /// The shader's red: wet (`level >= 0.05`), softened twice.
    pub wet: Vec<f32>,
    /// The shader's green: past the shallow band (`level >= 0.75`), softened twice.
    pub deep: Vec<f32>,
}

impl WaterCells {
    /// The depth ramp at cell `i`; 0 out of range.
    pub fn level_at(&self, i: usize) -> f32 {
        self.level.get(i).copied().unwrap_or(0.0)
    }

    /// The deepest cell's level, 0 for an empty field.
    pub fn deepest(&self) -> f32 {
        self.level.iter().copied().fold(0.0, f32::max)
    }

    /// The shader's softened green channel at cell `i`.
    pub fn deep_at(&self, i: usize) -> f32 {
        self.deep.get(i).copied().unwrap_or(0.0)
    }
}

/// A water footprint's depth field; `None` for every other kind.
pub fn water_cells(t: &Terrain) -> Option<WaterCells> {
    if t.kind != TerrainKind::Water {
        return None;
    }
    let g = Grid::over(t.pos, t.radius);
    let mut shore = vec![0u8; g.cells()];
    for (i, s) in shore.iter_mut().enumerate() {
        if t.contains(g.at(i)) {
            *s = SHORE_CAP;
        }
    }
    shelve(&mut shore, g.cols, g.rows);
    let level: Vec<f32> = shore.iter().map(|&s| level_of(s)).collect();
    let wet = soften(&threshold(&level, WET_LEVEL), g.cols, g.rows);
    let deep = soften(&threshold(&level, DEEP_LEVEL), g.cols, g.rows);
    Some(WaterCells {
        cols: g.cols as u16,
        rows: g.rows as u16,
        cell: TILE,
        level,
        wet,
        deep,
    })
}

/// `level` from a shore distance (`:12129`): dry at 0, the shallow ramp over
/// the first two cells, deep from the third.
fn level_of(shore: u8) -> f32 {
    if shore == 0 {
        0.0
    } else if shore > 2 {
        1.0
    } else {
        SHALLOW_LEVEL * (0.5 + 0.5 * f32::from(shore) / 2.0)
    }
}

#[cfg(test)]
#[path = "terrain_mask_tests.rs"]
mod tests;
