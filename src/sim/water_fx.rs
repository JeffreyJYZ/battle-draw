//! Ripple splats raised by things landing in or bursting over the water.
//!
//! The bundle's `makeRipples` (`c3e6031.pretty.js:28009-28049`) walks its blast
//! and puff rings once a frame and gives each event that happened since the
//! last frame a gaussian bump on the water's height field, but only where the
//! water is deep. This port records no visual blast ring and its puffs are
//! requests, so the same bumps are queued at each emitter point instead:
//!
//! - a blast: `splat(x, y, 0.3 * radius, kind === 3 ? -5 : -3)` (`:28016-28026`);
//! - a splash puff: `splat(x, y, 4 * (0.6 + size), -1.2 * size)` (`:28028-28035`).
//!
//! A fast body's wake is separate, in [`super::terrain_hazards`] (`:28037-28048`).

use super::terrain_mask::DEEP_LEVEL;
use super::world::World;
use crate::types::Vec2;

/// One blast's bump (`:28021-28026`): `0.3 * radius`, `-5` for a kind-3 blast
/// (a stomp or a leap landing) and `-3` for every other.
pub fn blast(w: &mut World, at: Vec2, radius: f32, kind3: bool) {
    if w.depth_at(at) < DEEP_LEVEL {
        return;
    }
    w.water
        .splat(at, 0.3 * radius, if kind3 { -5.0 } else { -3.0 });
}

/// One splash puff's bump (`:28035`): `4 * (0.6 + size)`, `-1.2 * size`.
pub fn splash(w: &mut World, at: Vec2, size: f32) {
    if w.depth_at(at) < DEEP_LEVEL {
        return;
    }
    w.water.splat(at, 4.0 * (0.6 + size), -1.2 * size);
}

#[cfg(test)]
#[path = "water_fx_tests.rs"]
mod tests;
