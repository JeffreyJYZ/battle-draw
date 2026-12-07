//! Terrain-driven puffs: water splash, ice frost, and the dirt under a spawn.
//!
//! Only terrains the sim actually models (Water, Ice) produce a puff, so a terrain the sim
//! never creates makes no effect either. Frost is approximated: the reference's ice feedback
//! is a sound (`c3e6031.pretty.js:7304`) and its ground puffs are dust, so its shape and
//! colour are invented.

use super::{Effects, Puff};
use crate::types::Vec2;

/// Frames between water/ice puffs sampled from one unit.
const TERRAIN_CADENCE: u64 = 12;
/// Units sampled for terrain puffs per frame.
const TERRAIN_UNITS: usize = 6;

/// Water splashes and ice frost, only where those terrains exist under a unit.
pub(super) fn puffs(e: &mut Effects, w: &crate::sim::world::World, emit: bool) {
    if !emit || !w.tick.is_multiple_of(TERRAIN_CADENCE) {
        return;
    }
    for u in w.units.iter().filter(|u| u.alive).take(TERRAIN_UNITS) {
        match under(w, u.pos, u.radius) {
            Some(1) => splash(e, u.pos),
            Some(2) => frost(e, u.pos),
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
            TerrainKind::Ice => Some(2),
            _ => None,
        }
    })
}

/// Spawn dust: the reference's placement puff (`c3e6031.pretty.js:6235`).
pub(crate) fn dust(e: &mut Effects, p: Vec2) {
    for k in 0..3 {
        let a = k as f32 * 2.094 + 0.6;
        e.particles.spawn(
            p.x,
            p.y,
            a.cos() * 26.0,
            -18.0 - k as f32 * 6.0,
            4.0,
            0.42,
            Puff::Dust,
        );
    }
}

/// A water splash: the reference's `Splash` puffs (`:63`, `:922`).
pub(crate) fn splash(e: &mut Effects, p: Vec2) {
    for k in 0..3 {
        let a = -2.2 + k as f32 * 0.45;
        e.particles.spawn(
            p.x,
            p.y - 4.0,
            a.cos() * 34.0,
            a.sin() * 60.0 - 70.0,
            3.5,
            0.36,
            Puff::Splash,
        );
    }
}

/// A frost puff. Approximated; see the module header.
pub(crate) fn frost(e: &mut Effects, p: Vec2) {
    for k in 0..2 {
        e.particles.spawn(
            p.x + k as f32 * 3.0 - 1.5,
            p.y - 2.0,
            0.0,
            -12.0,
            4.0,
            0.5,
            Puff::Frost,
        );
    }
}

fn dist(a: Vec2, b: Vec2) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}
