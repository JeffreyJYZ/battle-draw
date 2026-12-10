//! Ripple splats raised by things landing in or bursting over the water.
//!
//! The bundle's `makeRipples` (`c3e6031.pretty.js:28009-28049`) walks its blast,
//! puff and unit rings once a frame and gives each event that happened since the
//! last frame a gaussian bump on the water's height field, but only where the
//! water is deep. This port records no visual blast ring and its puffs are
//! requests, so the same bumps are queued at each emitter point instead:
//!
//! - a blast: `splat(x, y, 0.3 * radius, kind === 3 ? -5 : -3)` (`:28016-28026`);
//! - a splash puff: `splat(x, y, 4 * (0.6 + size), -1.2 * size)` (`:28028-28035`);
//! - a fast body's wake (`:28037-28048`, in [`super::terrain_hazards`]).
//!
//! The blast kind is the bundle's own, never a guess: kind 3 is a stomp, a leap
//! landing or a Giant's club, and every other kind (0 a grenade, 1 a plasma
//! bolt, 2 a Necromancer's hop) takes the soft `-3`.

use super::dust::DustKind;
use super::terrain_mask::DEEP_LEVEL;
use super::world::World;
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// `U` (`:11099`): splash puffs round a water explosion.
pub const EXPLOSION_PUFFS: usize = 8;
/// Each of those puffs is size `1.6` (`:11192`).
pub const EXPLOSION_PUFF_SIZE: f32 = 1.6;
/// A water explosion's blast is `0.8 * radius` (`:11198`).
pub const EXPLOSION_WATER_BLAST: f32 = 0.8;

/// One blast's bump (`:28021-28026`): `0.3 * radius`, `-5` for a kind-3 blast
/// and `-3` for every other kind.
pub fn blast(w: &mut World, at: Vec2, radius: f32, kind: u8) {
    if w.depth_at(at) < DEEP_LEVEL {
        return;
    }
    let strength = if kind == 3 { -5.0 } else { -3.0 };
    w.water.splat(at, 0.3 * radius, strength);
}

/// One splash puff's bump (`:28035`): `4 * (0.6 + size)`, `-1.2 * size`.
pub fn splash(w: &mut World, at: Vec2, size: f32) {
    if w.depth_at(at) < DEEP_LEVEL {
        return;
    }
    w.water.splat(at, 4.0 * (0.6 + size), -1.2 * size);
}

/// Record one Splash puff request and splat the surface under it: the one way
/// the sim emits a Splash, so a source cannot puff without a ripple.
pub fn splash_puff(w: &mut World, at: Vec2, angle: f32, size: f32) {
    w.dust.add(at.x, at.y, angle, size, DustKind::Splash);
    splash(w, at, size);
}

/// One explosion's ripple (`:11180-11204`). A plasma bolt or a blast off the
/// water raises one blast of its own radius, kind 1 for plasma and 0 otherwise.
/// A non-plasma blast over deep water raises eight Splash puffs round it
/// (`:11186-11195`) and a kind-3 blast at 0.8 radius (`:11198`) instead.
pub fn explosion(w: &mut World, at: Vec2, radius: f32, plasma: bool) {
    if !plasma && w.depth_at(at) >= DEEP_LEVEL {
        for k in 0..EXPLOSION_PUFFS {
            let a = k as f32 / EXPLOSION_PUFFS as f32 * std::f32::consts::TAU;
            let p = Vec2 {
                x: at.x + a.det_cos() * radius * 0.3,
                y: at.y + a.det_sin() * radius * 0.2,
            };
            splash(w, p, EXPLOSION_PUFF_SIZE);
        }
        blast(w, at, EXPLOSION_WATER_BLAST * radius, 3);
        // The same kind-3 blast is a ring request too (`:11198`), which the
        // effects pass draws as the Shockwave ellipse (`:27872-27887`).
        w.blasts
            .add(at.x, at.y, EXPLOSION_WATER_BLAST * radius, w.time, 3);
    } else {
        blast(w, at, radius, if plasma { 1 } else { 0 });
    }
}

#[cfg(test)]
#[path = "water_fx_tests.rs"]
mod tests;
