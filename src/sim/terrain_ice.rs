//! The ice sheet's shader channels: the crack level `ice.frag` reads as its
//! green and the water underlay it reads as its blue.
//!
//! The bundle keeps an hp per ice cell (`c3e6031.pretty.js:1276-1388`, module
//! 1081): painting a cell sets it to 1, a blast's `harm` (`:1348-1376`) takes it
//! down, and the layer upload (`:24712-24723`) turns hp into the crack channel
//! `(0.8 - hp) / 0.8` plus 0.05 while hp is below full, and the water field's
//! wet mask into the underlay. The port keeps one hp for the whole sheet.

use super::terrain::{Terrain, TerrainKind};
use super::terrain_consts::ICE_HP;
use crate::types::Vec2;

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
    /// Water lies under the sheet (`:24708`).
    pub lake: bool,
}

/// An ice footprint's sheet; `None` for every other kind. `around` is the full
/// terrain list, because the lake tint is whether a water footprint lies under
/// this one (`:24708` reads the water field's wet mask under each ice cell).
pub fn ice_sheet(t: &Terrain, around: &[Terrain]) -> Option<IceSheet> {
    if t.kind != TerrainKind::Ice {
        return None;
    }
    let hp = t.hp.clamp(0.0, ICE_HP);
    let crack = if hp <= 0.0 {
        0.0
    } else {
        let nudge = if hp < ICE_HP { ICE_CRACK_NUDGE } else { 0.0 };
        ((ICE_CRACK_AT - hp) / ICE_CRACK_AT + nudge).clamp(0.0, 1.0)
    };
    let lake = around
        .iter()
        .any(|o| o.kind == TerrainKind::Water && overlaps(o, t));
    Some(IceSheet { crack, lake })
}

/// Extracted ice harm (`:1348-1376`): damage over `reach` takes a cell's hp
/// down, falling to `min_factor` at the rim. The port keeps one hp for the
/// whole sheet, so the nearest edge of its footprint stands for its cells.
pub fn harm_ice(t: &mut Terrain, at: Vec2, reach: f32, damage: f32, min_factor: f32) -> bool {
    if t.kind != TerrainKind::Ice || t.hp <= 0.0 || reach <= 0.0 {
        return false;
    }
    let d = ((at.x - t.pos.x).powi(2) + (at.y - t.pos.y).powi(2)).sqrt() - t.radius;
    let d = d.max(0.0);
    if d > reach {
        return false;
    }
    let fall = 1.0 - (d / reach) * (1.0 - min_factor);
    t.hp = (t.hp - damage * fall).max(0.0);
    true
}

/// True when two disc footprints share ground.
fn overlaps(a: &Terrain, b: &Terrain) -> bool {
    let dx = a.pos.x - b.pos.x;
    let dy = a.pos.y - b.pos.y;
    dx * dx + dy * dy <= (a.radius + b.radius) * (a.radius + b.radius)
}
