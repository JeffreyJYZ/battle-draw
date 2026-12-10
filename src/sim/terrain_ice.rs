//! The ice sheet's shader channels: the crack level `ice.frag` reads as its
//! green and the water underlay it reads as its blue.
//!
//! The bundle keeps an hp per ice cell (`c3e6031.pretty.js:1276-1388`, module
//! 1081, ported in [`IceField`]): painting a cell sets it to 1, a blast's `harm`
//! (`:1348-1376`) takes it down, and the layer upload (`:24712-24723`) turns hp
//! into the crack channel `(0.8 - hp) / 0.8` plus 0.05 while hp is below full,
//! and the water field's deep mask into the underlay. [`IceSheet`] is one
//! footprint's summary of those channels for the snapshot row.

use super::terrain::{Terrain, TerrainKind};
use super::terrain_consts::ICE_HP;
use super::terrain_mask::WaterField;
use crate::sim::fmath::Det;
use crate::types::Vec2;

#[path = "terrain_ice_field.rs"]
mod field;
pub use field::IceField;

/// One sheet's per-cell channels on the ice field's lattice: the
/// `{x0, y0, cell, cols, rows, mask, crack}` the ice texture holds
/// (`c3e6031.pretty.js:24695-24727`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IceCells {
    /// World x of the first cell's corner.
    pub x0: f32,
    /// World y of the first cell's corner.
    pub y0: f32,
    /// Cell size, the bundle's 8 px tile.
    pub cell: f32,
    pub cols: usize,
    pub rows: usize,
    /// The shader's red: a live cell (`hp > 0`), softened twice (`:24707-24710`).
    pub mask: Vec<f32>,
    /// The shader's green: each cell's crack level (`:24712-24719`).
    pub crack: Vec<f32>,
}

/// The hp at which a sheet starts showing cracks (module 1081 `a = 0.8`,
/// `:1278`), and the extra crack a damaged sheet gets (`mt.b` test, `:24718`).
pub const ICE_CRACK_AT: f32 = 0.8;
pub const ICE_CRACK_NUDGE: f32 = 0.05;
/// A blast's ice reach over its own radius, its damage and its rim factor
/// (`c3e6031.pretty.js:11100-11102`, applied at `:11122`).
pub const ICE_BLAST_REACH: f32 = 1.1;
pub const ICE_BLAST_DAMAGE: f32 = 1.6;
pub const ICE_BLAST_MIN: f32 = 0.25;

/// The ice sheet's shader channels: the crack level (green) and the water
/// under it (blue).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IceSheet {
    /// 0 an intact sheet .. 1 fully cracked (`:24712-24719`).
    pub crack: f32,
    /// Deep water lies under the sheet (`:24708`, the blue channel's summary).
    pub lake: bool,
}

/// The shader's green from a cell's hp (`:24712-24719`): 0 for a whole or a
/// broken cell, rising as hp falls, with the extra nudge below full.
pub fn crack_of(hp: f32) -> f32 {
    let hp = hp.clamp(0.0, ICE_HP);
    if hp <= 0.0 {
        return 0.0;
    }
    let nudge = if hp < ICE_HP { ICE_CRACK_NUDGE } else { 0.0 };
    ((ICE_CRACK_AT - hp) / ICE_CRACK_AT + nudge).clamp(0.0, 1.0)
}

/// An ice footprint's sheet; `None` for every other kind. `around` is the full
/// terrain list, because the lake tint is the water field's deep mask under
/// this sheet (`:24708` reads `level >= d` under each ice cell, then softens).
pub fn ice_sheet(t: &Terrain, around: &[Terrain]) -> Option<IceSheet> {
    if t.kind != TerrainKind::Ice {
        return None;
    }
    let lake = WaterField::local(t, around).deepest_under(t) >= 0.5;
    Some(IceSheet {
        crack: crack_of(t.hp),
        lake,
    })
}

/// Extracted ice harm (`:1348-1376`): damage over `reach` takes a cell's hp
/// down, falling to `min_factor` at the rim. Kept as the aggregate entry point;
/// [`IceField::harm`] is the per-cell model.
pub fn harm_ice(t: &mut Terrain, at: Vec2, reach: f32, damage: f32, min_factor: f32) -> bool {
    if t.kind != TerrainKind::Ice || t.hp <= 0.0 || reach <= 0.0 {
        return false;
    }
    let d = ((at.x - t.pos.x).det_powi(2) + (at.y - t.pos.y).det_powi(2)).sqrt() - t.radius;
    let d = d.max(0.0);
    if d > reach {
        return false;
    }
    let fall = 1.0 - (d / reach) * (1.0 - min_factor);
    t.hp = (t.hp - damage * fall).max(0.0);
    true
}

#[cfg(test)]
#[path = "terrain_ice_tests.rs"]
mod tests;
