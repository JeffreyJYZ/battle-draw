//! The peel's float transition (`c3e6031.pretty.js:52-65`): a peel over deep,
//! unfrozen water floats, splashing once as it enters; a peel that leaves the
//! water stops floating.
//!
//! The peel's own drift is not modelled - a Banana terrain body stays where it
//! was painted - but the entry it would splash on is the same read.

use super::super::terrain::TerrainKind;
use super::super::terrain_consts::PEEL_SPLASH_SIZE;
use super::super::terrain_mask::DEEP_LEVEL;
use super::super::water_fx::splash_puff;
use super::super::world::World;
use crate::audio::Sfx;
use std::f32::consts::FRAC_PI_2;

pub fn apply(w: &mut World) {
    for ti in 0..w.terrains.len() {
        if w.terrains[ti].kind != TerrainKind::Banana {
            continue;
        }
        let p = w.terrains[ti].pos;
        // `w = depthAt >= m.d && !frozenAt` (`:54-59`); `depth_at` is already
        // zero under a live ice cell.
        let floating = w.depth_at(p) >= DEEP_LEVEL;
        if floating && !w.terrains[ti].afloat {
            w.terrains[ti].afloat = true;
            splash_puff(w, p, -FRAC_PI_2, PEEL_SPLASH_SIZE);
            w.sounds.emit_at(Sfx::Splash, PEEL_SPLASH_SIZE, p.x, w.w);
        } else if !floating {
            w.terrains[ti].afloat = false;
        }
    }
}
