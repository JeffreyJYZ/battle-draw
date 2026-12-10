//! The Giant's stomp: the frontal AoE its wind-up lands.
//!
//! Extracted from the Giant's attack branch (`c3e6031.pretty.js:21467-21508`):
//! when the wind-up is 0.3 s from done it runs once, centred on the point ahead
//! of the body (`et`, `:21975-21982`), and hits every enemy within `0.6 * radius`
//! of that point:
//!
//! - damage 55, or 90 on an ant hill (`:21496-21497`);
//! - a push of 120 and 0.4 s stun on a survivor that is not a hill (`:21498-21500`);
//! - one Dust puff of size 1.6 (`:21502`);
//! - a kind-3 blast of radius `34 * 0.8` (`:21503`), which the ripple reads as `-5`;
//! - ice harm over the same reach, damage `(55/20 - 1) * 0.3` to a floor of 0.5
//!   (`Object(O.c)(t, e, n, o, Object(O.a)(55))`, `:21504`, module 568 `:16637-16661`);
//! - `Trample` at 1.6 (`:21505`).
//!
//! The trigger is the Giant's own wind-up, [`super::giant_attack`]: against a
//! hill or a much smaller body it enters `P`, and this runs once when the timer
//! is `0.3` s from done (`c3e6031.pretty.js:21472-21506`). The other swing is
//! [`super::giant_swing`].

use super::damage;
use super::water_fx;
use super::world::{UnitKind, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// The stomp's reach, a fraction of the Giant's radius (`:21477`).
pub const STOMP_REACH: f32 = 0.6;
/// Damage to a body and to an ant hill (`:21497`).
pub const STOMP_DAMAGE: f32 = 55.0;
pub const STOMP_HILL_DAMAGE: f32 = 90.0;
/// The push and stun a survivor takes (`:21500`).
pub const STOMP_PUSH: f32 = 120.0;
pub const STOMP_STUN: f32 = 0.4;
/// The effect blast's radius (`34 * 0.8`, `:21503`), and its sound size (`:21505`).
pub const STOMP_BLAST: f32 = 34.0 * 0.8;
pub const STOMP_TRAMPLE: f32 = 1.6;
/// The ice harm's strength: `O.a(55)` is `55 / 20` (`:16653-16654`), and the
/// harm's damage is `(strength - 1) * 0.3` with a 0.5 rim factor (`:16659-16660`).
pub const STOMP_ICE_STRENGTH: f32 = 55.0 / 20.0;
pub const STOMP_ICE_MIN: f32 = 0.5;

/// The point the stomp lands on: ahead of the body, `0.7` radii forward and
/// `0.25` across (`et`, `:21975-21982`).
pub fn point(w: &World, i: usize) -> Vec2 {
    let u = &w.units[i];
    Vec2 {
        x: u.pos.x + u.facing.det_cos() * u.radius * 0.7,
        y: u.pos.y + u.facing.det_sin() * u.radius * 0.25,
    }
}

/// Run the stomp for Giant `i`. Returns how many bodies it reached, 0 for any
/// other brush.
pub fn stomp(w: &mut World, i: usize) -> usize {
    if w.units[i].kind != UnitKind::Giant {
        return 0;
    }
    let at = point(w, i);
    let reach = STOMP_REACH * w.units[i].radius;
    let team = w.units[i].team;
    let mut hit = 0;
    for j in 0..w.units.len() {
        if j == i || !w.units[j].alive || w.units[j].team == team {
            continue;
        }
        // Airborne and climbing bodies are skipped (`:21490`).
        if w.units[j].airborne() || w.units[j].stance.climb > 0.0 {
            continue;
        }
        let dx = w.units[j].pos.x - at.x;
        let dy = w.units[j].pos.y - at.y;
        let d = (dx * dx + dy * dy).sqrt().max(0.001);
        if d > reach + w.units[j].radius {
            continue;
        }
        let hill = w.units[j].is_prop();
        let dmg = if hill {
            STOMP_HILL_DAMAGE
        } else {
            STOMP_DAMAGE
        };
        damage::apply(w, j, dmg, i as i32);
        if !hill && w.units[j].hp > 0.0 {
            let dir = Vec2 {
                x: dx / d,
                y: dy / d,
            };
            super::explosion::knockback(w, j, dir, STOMP_PUSH, STOMP_STUN);
        }
        hit += 1;
    }
    super::dust::trample(&mut w.dust, at.x, at.y);
    // The kind-3 blast the draw pass turns into the Shockwave ring
    // (`:21503`, `:27872-27887`).
    w.blasts.add(at.x, at.y, STOMP_BLAST, w.time, 3);
    if w.ice.cells() > 0 {
        w.ice
            .harm(at, reach, (STOMP_ICE_STRENGTH - 1.0) * 0.3, STOMP_ICE_MIN);
    }
    water_fx::blast(w, at, STOMP_BLAST, 3);
    let who = super::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::Trample, STOMP_TRAMPLE, at.x, w.w, who);
    hit
}

#[cfg(test)]
#[path = "stomp_tests.rs"]
mod tests;
