//! The Dragon's descent and landing blast.
//!
//! Extracted `R` and the landing (`c3e6031.pretty.js:1650-1696`):
//!
//! - the descent falls from `D = 45` on `D * f²` over `z = 0.5 s`, walking at
//!   the aim at `min(walkSpeed, 2 * gap)` (`:1650-1655`);
//! - the landing clears the leap, damps the velocity to a fifth, and hits every
//!   grounded enemy within `2.4 * radius`: 20 damage, then a `180 * m` push and
//!   `0.4 * m` stun for `m` the shield multiplier (`:1664-1683`);
//! - it publishes one kind-3 blast at `1.6 * radius` (the ripple reads it as
//!   `-5` over deep water, `makeRipples` `:28016-28026`), six dust puffs and
//!   one `Trample` at 3 (`:1685-1695`).

use super::LEAP_HEIGHT;
use crate::sim::dust::DustKind;
use crate::sim::fmath::Det;
use crate::sim::world::World;
use crate::sim::{damage, explosion, voices, water_fx};
use crate::types::Vec2;
use std::f32::consts::TAU;

/// Extracted `2.4` (`:1664`): the landing reach in body radii.
pub const LAND_REACH: f32 = 2.4;
/// Extracted `:1681-1683`: 20 base damage, `180 * m` push and `0.4 * m` stun.
pub const LAND_DAMAGE: f32 = 20.0;
pub const LAND_PUSH: f32 = 180.0;
pub const LAND_STUN: f32 = 0.4;
/// Extracted `:1685`: the kind-3 blast is `1.6 * radius`.
pub const LAND_BLAST: f32 = 1.6;
/// Extracted `:1695`: the landing `Trample` is at 3.
pub const LAND_TRAMPLE: f32 = 3.0;
/// Extracted `:1686-1694`: six dust puffs of size 1.6.
pub const LAND_PUFFS: usize = 6;
pub const LAND_PUFF_SIZE: f32 = 1.6;

/// Extracted `:1650-1655`: the fall back to the ground on `D * f²`, walking at
/// the aim; at the timer the landing runs.
pub fn descend(w: &mut World, i: usize) -> Option<Vec2> {
    let time = w.time;
    let remaining = (w.units[i].dragon.timer - time).max(0.0);
    let f = remaining / super::DESCEND_TIME;
    w.units[i].z = LEAP_HEIGHT * f * f;
    w.units[i].vz = 0.0;
    if time >= w.units[i].dragon.timer {
        land(w, i);
        return None;
    }
    let aim = w.units[i].aim;
    let p = w.units[i].pos;
    let (dx, dy) = (aim.x - p.x, aim.y - p.y);
    let h = dx.det_hypot(dy).max(0.001);
    let speed = (2.0 * h).min(walk_speed(w, i));
    Some(Vec2 {
        x: dx / h * speed,
        y: dy / h * speed,
    })
}

/// Extracted `:1656-1696`: clear the leap, hit every grounded enemy in reach,
/// publish the kind-3 blast and its ripple, raise the dust and one Trample.
fn land(w: &mut World, i: usize) {
    let time = w.time;
    {
        let u = &mut w.units[i];
        u.z = 0.0;
        u.vz = 0.0;
        u.dragon.leaping = false;
        u.dragon.phase = super::PHASE_NONE;
        u.vel.x *= 0.2;
        u.vel.y *= 0.2;
    }
    let (x, y, radius, team) = {
        let u = &w.units[i];
        (u.pos.x, u.pos.y, u.radius, u.team)
    };
    let reach = LAND_REACH * radius;
    for j in 0..w.units.len() {
        if j == i || !w.units[j].alive || w.units[j].hp <= 0.0 || w.units[j].team == team {
            continue;
        }
        let (dx, dy) = (w.units[j].pos.x - x, w.units[j].pos.y - y);
        let d = dx.det_hypot(dy).max(0.001);
        // Extracted `:1679`: airborne bodies are skipped.
        if d > reach + w.units[j].radius || w.units[j].z > 0.0 {
            continue;
        }
        let m = damage::apply(w, j, LAND_DAMAGE, i as i32);
        if w.units[j].hp > 0.0 {
            let dir = Vec2 {
                x: dx / d,
                y: dy / d,
            };
            explosion::knockback(w, j, dir, LAND_PUSH * m, LAND_STUN * m);
        }
    }
    let at = Vec2 { x, y };
    let blast = LAND_BLAST * radius;
    // The kind-3 ring request, and the ripple it raises over deep water
    // (`makeRipples`, `:28016-28026`).
    w.blasts.add(x, y, blast, time, 3);
    water_fx::blast(w, at, blast, 3);
    for _ in 0..LAND_PUFFS {
        let px = x + w.rng.signed() * radius * 1.5;
        let py = y + w.rng.signed() * radius * 0.5;
        let a = w.rng.next_f32() * TAU;
        w.dust.add(px, py, a, LAND_PUFF_SIZE, DustKind::Dust);
    }
    let who = voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::Trample, LAND_TRAMPLE, x, w.w, who);
}

/// The Dragon's walk speed, `walkSpeed` in its block (`c3e6031.pretty.js:1453`).
fn walk_speed(w: &World, i: usize) -> f32 {
    crate::sim::defs::UNIT_DEFS[w.units[i].def]
        .walk_speed
        .unwrap_or(60.0)
}
