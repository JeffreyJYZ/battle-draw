//! Terrain-driven puffs: water splash, steam and the dirt under a spawn.
//!
//! Only terrains the sim actually models produce a puff, so a terrain the sim never creates
//! makes no effect either. Ice has **no puff**: the bundle's ice feedback is a sound
//! (`c3e6031.pretty.js:7485-7488` emits `ice-crack`/`ice-break`), and the steam an ice-melt
//! leaks is its own `Steam` (`:3595`), never a frost puff.

use super::{Effects, Puff};
use crate::types::Vec2;
use std::f32::consts::FRAC_PI_2;

/// Frames between water puffs sampled from one unit.
const TERRAIN_CADENCE: u64 = 12;
/// Units sampled for terrain puffs per frame.
const TERRAIN_UNITS: usize = 6;

/// Water splashes and steam, only where those terrains exist under a unit.
pub(super) fn puffs(e: &mut Effects, w: &crate::sim::world::World, emit: bool) {
    if !emit || !w.tick.is_multiple_of(TERRAIN_CADENCE) {
        return;
    }
    for u in w.units.iter().filter(|u| u.alive).take(TERRAIN_UNITS) {
        match under(w, u.pos, u.radius) {
            Some(1) => splash(e, u.pos),
            Some(2) => steam(e, u.pos),
            _ => {}
        }
    }
}

fn under(w: &crate::sim::world::World, p: Vec2, br: f32) -> Option<u8> {
    use crate::sim::terrain::TerrainKind;
    w.terrains.iter().find_map(|t| {
        if dist(p, t.pos) > t.radius + br {
            return None;
        }
        match t.kind {
            TerrainKind::Water => Some(1),
            // Ice: no puff of its own; the bundle's thaw leaks `Steam` (`:3595`).
            TerrainKind::Ice => Some(2),
            _ => None,
        }
    })
}

/// Spawn dust: the bundle's placement `Dust` (`:15091-15098`), one entry of size `0.9` and a
/// random angle (unused by the dust formula). The size is `radius / 8.63` for a skeleton
/// (`:6642-6649`, `Et = 8.63` at `:4070`).
pub(crate) fn dust(e: &mut Effects, p: Vec2, radius: f32) {
    e.particles
        .spawn(p.x, p.y, 0.0, (radius / 8.63).max(0.35), Puff::Dust);
}

/// A water splash: the bundle's `Splash` at the point, angle `-PI/2`, size `0.8`
/// (`:3774`; `0.6` at `:3910`).
pub(crate) fn splash(e: &mut Effects, p: Vec2) {
    e.particles.spawn(p.x, p.y, -FRAC_PI_2, 0.8, Puff::Splash);
}

/// Steam off a unit on ice: the bundle's thaw `Steam` at the point, angle `-PI/2`, size `0.8`
/// (`:3595`; `0.5` at `:3601`, `0.7` at `:6501`).
pub(crate) fn steam(e: &mut Effects, p: Vec2) {
    e.particles.spawn(p.x, p.y, -FRAC_PI_2, 0.8, Puff::Steam);
}

fn dist(a: Vec2, b: Vec2) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}
