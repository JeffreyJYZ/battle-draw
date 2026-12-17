//! Per-cell water depth: the ramp `water.frag` samples, generated the way the
//! bundle generates its mask.
//!
//! `WaterField` (`c3e6031.pretty.js:11965-12209`) is one grid over the whole
//! battle: painted cells start at depth 1, two chamfer passes give every cell its
//! 8-connected distance to the nearest dry cell (capped at 12), and that shore
//! distance becomes the `level` ramp (`:12129`). Two overlapping water dabs share
//! one shore distance because they share one grid. The renderer uploads
//! `level >= 0.05` as the mask's red and `level >= 0.75` as its green, each
//! softened by two 3x3 box blurs (`:24551-24559`; the thresholds are module 461's
//! `f`, `l`, `d` at `:11952-11956`).
//!
//! [`WaterCells`] is one footprint's window onto that field, so a snapshot row
//! stays a small self-contained view.

use super::terrain::{Terrain, TerrainKind};
use super::terrain_cells::{shelve, soften, threshold};

pub use super::grid::FieldGrid;

#[path = "terrain_mask_field.rs"]
mod field;
pub use field::{LOCAL_MARGIN, WaterField};

#[path = "terrain_mask_ripple.rs"]
mod ripple;
pub use ripple::{RippleField, RippleView, Splat};

/// The level at which a cell counts as wet (module 461 `f`, `:11956`).
pub const WET_LEVEL: f32 = 0.05;
/// The shallow band's level (module 461 `l`, `:11953`), the `u_shallow` uniform.
pub const SHALLOW_LEVEL: f32 = 0.45;
/// The level past which a cell is deep (module 461 `d`, `:11955`), `u_deep`.
pub const DEEP_LEVEL: f32 = 0.75;
/// The upper end of the bundle's `x` depth ramp (module 461 `h`, `:11954`),
/// distinct from `d = 0.75` above. Used by the arrow's submerged predicate.
pub const SUBMERGE_DEPTH_MAX: f32 = 1.0;
/// The shore distance's own cap (`o[t] = 12`, `:12103`).
pub(crate) const SHORE_CAP: u8 = 12;

/// Per-cell water depth: one footprint's window onto the field's `level` ramp
/// and the two channels `water.frag` samples.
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
    /// The shader's blue: taint (`fillTaint`, `:24577-24626`), softened twice.
    pub taint: Vec<f32>,
    /// The ripple height window over the same footprint, when the field carries
    /// one; the surface samples it instead of drawing fixed crest arcs.
    pub ripple: Option<RippleView>,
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

    /// The shader's softened blue channel at cell `i`.
    pub fn taint_at(&self, i: usize) -> f32 {
        self.taint.get(i).copied().unwrap_or(0.0)
    }

    /// True when no cell carries a level, e.g. a defaulted row.
    pub fn is_empty(&self) -> bool {
        self.level.is_empty()
    }
}

/// A water footprint's depth field, as a window onto a field built over just
/// that footprint; `None` for every other kind. A caller holding the whole
/// terrain list builds [`WaterField::over`] once instead, so overlapping bodies
/// share depth.
pub fn water_cells(t: &Terrain) -> Option<WaterCells> {
    if t.kind != TerrainKind::Water {
        return None;
    }
    Some(WaterField::local(t, std::slice::from_ref(t)).window(t))
}

/// `level` from a shore distance (`:12129`): dry at 0, the shallow ramp over
/// the first two cells, deep from the third.
pub(crate) fn level_of(shore: u8) -> f32 {
    if shore == 0 {
        0.0
    } else if shore > 2 {
        1.0
    } else {
        SHALLOW_LEVEL * (0.5 + 0.5 * f32::from(shore) / 2.0)
    }
}

/// The bundle's shore pass over a painted lattice, in place: distance to the
/// nearest dry cell, then the level ramp.
pub(crate) fn shelve_level(depth: &[f32], cols: usize, rows: usize) -> (Vec<u8>, Vec<f32>) {
    let mut shore: Vec<u8> = depth
        .iter()
        .map(|&d| if d >= WET_LEVEL { SHORE_CAP } else { 0 })
        .collect();
    shelve(&mut shore, cols, rows);
    let level = shore.iter().map(|&s| level_of(s)).collect();
    (shore, level)
}

/// The two uploaded colour channels: wet and deep, each cut then softened twice.
pub(crate) fn channels(level: &[f32], cols: usize, rows: usize) -> (Vec<f32>, Vec<f32>) {
    (
        soften(&threshold(level, WET_LEVEL), cols, rows),
        soften(&threshold(level, DEEP_LEVEL), cols, rows),
    )
}

#[cfg(test)]
#[path = "terrain_mask_tests.rs"]
mod tests;
