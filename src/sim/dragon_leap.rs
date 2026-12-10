//! The Dragon's leap trigger and takeoff.
//!
//! Extracted from the Dragon's brain (`c3e6031.pretty.js:1793-1815`) and its
//! takeoff `it` (`:2012-2034`):
//!
//! - the trigger needs the leap spell ready, a target, and either a crowd of
//!   seven inside 1.9 radii (it leaves away from their centre, `:1793-1797`) or
//!   a target beyond `3 * radius` that is wet while the Dragon is dry, hidden
//!   behind a wall, or over 260 px away (`:1799-1806`);
//! - a roll then picks the aim: 35% overshoot the target by 170 px, 30% aim at
//!   it (circling role 2 or 3), 35% land short by the melee reach
//!   (`:1807-1813`);
//! - the takeoff clamps the aim to the field, starts the leap's cooldown and
//!   raises five dust puffs (`:2012-2034`).
//!
//! The flight itself is [`super::flight`], the landing [`super::landing`].

use super::{MELEE_REACH, WINDUP};
use crate::sim::dust::DustKind;
use crate::sim::fmath::Det;
use crate::sim::world::World;
use crate::sim::{damage, giant_attack};
use crate::types::Vec2;
use std::f32::consts::PI;
use std::f32::consts::TAU;

/// Extracted `U` on spell 3 (`:2023`): the leap's cooldown, jittered
/// `0.85..1.15`.
pub const LEAP_COOLDOWN: f32 = 6.0;
/// Extracted `:1805`: a target farther than this is always worth a leap.
pub const CHASE_LEAP: f32 = 260.0;
/// Extracted `:1810`: how far past the target an overshooting leap aims.
pub const OVERSHOOT: f32 = 170.0;
/// Extracted `:2025-2033`: the takeoff's five dust puffs of size 1.3.
pub const FLAP_PUFFS: usize = 5;
pub const FLAP_PUFF_SIZE: f32 = 1.3;

/// Start a leap when the Dragon's trigger fires. Returns whether it did.
pub fn trigger(w: &mut World, i: usize, target: Option<usize>) -> bool {
    if w.time < w.units[i].dragon.leap_ready {
        return false;
    }
    let Some(e) = target else { return false };
    let (x, y, radius) = {
        let u = &w.units[i];
        (u.pos.x, u.pos.y, u.radius)
    };
    let tp = w.units[e].pos;
    let (dx, dy) = (tp.x - x, tp.y - y);
    let h = dx.det_hypot(dy).max(0.001);
    // Extracted `:1793-1797`: seven bodies close in and the Dragon leaves
    // away from their centre instead of at its target.
    let crowd = super::kick::crowd(w, i, 1.9 * radius);
    if crowd.total >= 7 {
        let (cx, cy) = (x - crowd.cx, y - crowd.cy);
        let a = if cx.det_hypot(cy) > 1.0 {
            cy.det_atan2(cx)
        } else {
            dy.det_atan2(dx) + PI
        };
        start(w, i, x + 180.0 * a.det_cos(), y + 180.0 * a.det_sin(), 0);
        return true;
    }
    if h <= 3.0 * radius {
        return false;
    }
    // Extracted `:1799-1806`: water, a walled line, or sheer distance.
    let wet_target = damage::wet(w, e);
    let wet_self = damage::wet(w, i);
    let blocked = !giant_attack::line_clear(w, Vec2 { x, y }, tp);
    if !(wet_target && !wet_self) && !blocked && h <= CHASE_LEAP {
        return false;
    }
    // Extracted `:1807-1813`: the roll that picks the aim and role.
    let roll = w.rng.next_f32();
    let combined = radius * MELEE_REACH + w.units[e].radius;
    let (ax, ay, role) = if roll < 0.35 {
        (tp.x + dx / h * OVERSHOOT, tp.y + dy / h * OVERSHOOT, 1)
    } else if roll < 0.65 {
        let role = if w.rng.next_f32() < 0.5 { 2 } else { 3 };
        (tp.x, tp.y, role)
    } else {
        (tp.x - dx / h * combined, tp.y - dy / h * combined, 0)
    };
    start(w, i, ax, ay, role);
    true
}

/// Extracted `it` (`:2012-2034`): enter the wind-up, clamp the aim to the
/// field, start the cooldown and raise the takeoff puffs.
fn start(w: &mut World, i: usize, x: f32, y: f32, role: u8) {
    let (r, ww, hh) = {
        let u = &w.units[i];
        (u.radius, w.w, w.h)
    };
    let ready = w.time + LEAP_COOLDOWN * w.rng.range(0.85, 1.15);
    {
        let d = &mut w.units[i].dragon;
        d.phase = super::PHASE_WINDUP;
        d.role = role;
        d.timer = w.time + WINDUP;
        d.leaping = true;
        d.leap_ready = ready;
    }
    w.units[i].aim = Vec2 {
        x: x.clamp(r, ww - r),
        y: y.clamp(r, hh - r),
    };
    // Extracted `:2024`: `Flap` at 2; this port's Sfx vocabulary has no Flap.
    for _ in 0..FLAP_PUFFS {
        let px = w.units[i].pos.x + w.rng.signed() * r * 1.5;
        let py = w.units[i].pos.y + w.rng.signed() * r * 0.5;
        let a = w.rng.next_f32() * TAU;
        w.dust.add(px, py, a, FLAP_PUFF_SIZE, DustKind::Dust);
    }
}
