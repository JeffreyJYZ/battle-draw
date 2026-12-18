//! The water pass's live-body half: steam, a drowning hill and the wake
//! (`c3e6031.pretty.js:849-923`, module 1079 `H`).
//!
//! The taint half lives in [`super::water_taint`] and the Boar's shallow-water
//! heal in [`super::specials_apply`]. What is left here is the part that reads
//! each body's own state: a burning body hisses out, a kindled AntHill takes
//! water damage and splashes, and a fast body drags a Splash puff and sound.
//!
//! Every body is gated by the reference's `wetAt` (`:12250-12256`): no water
//! cells, a body above ground, a climber, or a frozen surface all skip the
//! pass. Its level is `depthUnder` for an aquatic body and `depthAt` for the
//! rest, exactly as that accessor chooses (`:12253-12255`).

use super::damage;
use super::defs::UNIT_DEFS;
use super::defs_table::swims_for;
use super::dust::DustKind;
use super::terrain_mask::{DEEP_LEVEL, WET_LEVEL};
use super::voices;
use super::water_fx;
use super::world::{UnitKind, World};
use crate::audio::Sfx;
use crate::sim::fmath::Det;
use crate::types::Vec2;
use std::f32::consts::FRAC_PI_2;

/// Extracted `P = 30` (`c3e6031.pretty.js:812`): a drowned hill loses this much
/// HP a second, scaled by the water it stands in (`:883`).
pub const HILL_DROWN_PER_SEC: f32 = 30.0;
/// Extracted cadence for the hill's splash, `(t.tick + i) % 20 == 0` (`:884`).
pub const HILL_SPLASH_TICKS: u64 = 20;
/// Extracted hill splash size `0.7` (`:891`).
pub const HILL_SPLASH_SIZE: f32 = 0.7;

/// Extracted `x = 26`, `k = 3.5` (`:799-800`) and `w.c = 60` (`:11646`) give the
/// steam sound's magnitude `(x + radius) / 26` (`:868`).
const STEAM_SPEED: f32 = 26.0;
/// Extracted burn-hiss puff size `1 + radius / 12` (`:863`).
const BURN_PUFF_BASE: f32 = 1.0;
const BURN_PUFF_DIV: f32 = 12.0;
/// Extracted kindled-hiss puff size `0.8` and its offset `1.5 * radius` (`:876`).
const KINDLED_PUFF_SIZE: f32 = 0.8;
const KINDLED_PUFF_OFFSET: f32 = 1.5;

/// Extracted `L = 25`, `N = 14` (`:810-811`): a body moving faster than this
/// wakes once every fourteen ticks, offset by its index (`:912-922`).
pub const WAKE_SPEED: f32 = 25.0;
pub const WAKE_TICKS: u64 = 14;
/// Extracted wake puff `0.35 + radius / 30` and sound `0.25 + radius / 40`
/// (`:918`, `:922`).
const WAKE_PUFF_BASE: f32 = 0.35;
const WAKE_PUFF_DIV: f32 = 30.0;
const WAKE_SOUND_BASE: f32 = 0.25;
const WAKE_SOUND_DIV: f32 = 40.0;

/// One water-pass tick, after the fluid pass has moved bodies and before the
/// surface's height field steps.
pub fn tick(w: &mut World, dt: f32) {
    for i in 0..w.units.len() {
        // `Unit` is Copy: the pass mutates the world mid-body, so every read
        // below comes from this snapshot of the one unit being handled.
        let u = w.units[i];
        if !u.alive || u.z > 0.0 || u.stance.climb > 0.0 {
            continue;
        }
        let p = u.pos;
        let depth = if swims_for(&UNIT_DEFS[u.def].name) {
            w.depth_under(p)
        } else {
            w.depth_at(p)
        };
        if depth < WET_LEVEL || w.ice.frozen_at(p, &w.water) {
            continue;
        }
        let radius = u.radius;
        let burning = u.burning > 0.0;
        if burning {
            // `:856-868`: the burn is quenched, one Steam puff over the body
            // and one Steam sound from its own brush.
            w.units[i].burning = 0.0;
            w.dust.add(
                p.x,
                p.y - radius,
                -FRAC_PI_2,
                BURN_PUFF_BASE + radius / BURN_PUFF_DIV,
                DustKind::Steam,
            );
            let who = voices::who(&u);
            w.sounds.emit_source(
                Sfx::Steam,
                (STEAM_SPEED + radius) / STEAM_SPEED,
                p.x,
                w.w,
                who,
            );
        }
        let giant = matches!(u.kind, UnitKind::Giant);
        if burning && !(giant && depth < DEEP_LEVEL) {
            // The kindled flag and `burn` are one timer in this port (the new
            // rule: feature-complete, not byte-identical hidden state). The
            // second hiss is the flag clearing, `:870-881`.
            w.dust.add(
                p.x,
                p.y - KINDLED_PUFF_OFFSET * radius,
                -FRAC_PI_2,
                KINDLED_PUFF_SIZE,
                DustKind::Steam,
            );
            if u.kind == UnitKind::AntHill {
                // `:883`: `P * min(1, depth) * dt`, a hazard with no attacker.
                damage::apply(w, i, HILL_DROWN_PER_SEC * depth.min(1.0) * dt, -1);
                if (w.tick + i as u64).is_multiple_of(HILL_SPLASH_TICKS) {
                    let at = Vec2 {
                        x: p.x + w.rng.signed() * radius,
                        y: p.y,
                    };
                    water_fx::splash_puff(w, at, -FRAC_PI_2, HILL_SPLASH_SIZE);
                }
            }
        }
        // `c3:870-873`: water clears the kindled flag with a 0.8 Steam puff
        // unless the body is a Giant in deep water (`j && !(E >= y.a)`).
        // `n.burningAt(A, S)` has no port counterpart (no oil field), so it is
        // always false here.
        if w.units[i].kindled && !(giant && depth < DEEP_LEVEL) {
            w.units[i].kindled = false;
            w.dust.add(
                p.x,
                p.y - KINDLED_PUFF_OFFSET * radius,
                -FRAC_PI_2,
                KINDLED_PUFF_SIZE,
                DustKind::Steam,
            );
        }
        let speed = u.vel.x.det_hypot(u.vel.y);
        if speed > WAKE_SPEED && (w.tick + i as u64).is_multiple_of(WAKE_TICKS) {
            // `:912-922`: the body's own Splash puff and sound, once on the
            // cadence. `splash_puff` also splats the surface the draw pass
            // later reads, as `makeRipples` does (`:28028-28035`).
            let angle = -FRAC_PI_2 + 0.15 * u.vel.y.det_atan2(u.vel.x);
            water_fx::splash_puff(w, p, angle, WAKE_PUFF_BASE + radius / WAKE_PUFF_DIV);
            let who = voices::who(&u);
            w.sounds.emit_source(
                Sfx::Splash,
                WAKE_SOUND_BASE + radius / WAKE_SOUND_DIV,
                p.x,
                w.w,
                who,
            );
        }
    }
}

#[cfg(test)]
#[path = "water_life_tests.rs"]
mod tests;
