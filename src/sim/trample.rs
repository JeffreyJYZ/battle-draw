//! The Boar/Cavalry trample: one radial sweep, scaled by the trampler's speed.
//!
//! Extracted `v(t, i, e, p)` (`c3e6031.pretty.js:307-364`), the melee of the two
//! mount brushes. It is not one blow on the brain's target:
//!
//! - every enemy within `radius + victim radius + 1.5` is a candidate, and only
//!   the ones in the front half-plane (`dx*cos + dy*sin >= 0`) are hit (`:319-330`);
//! - `j = min(1, speed / fullSpeed)` scales the damage (`p.damage * j`), the
//!   toss speed/up and the knockback (`* j * T`); the shield multiplier `T`
//!   scales the stun (`p.stun * T`) (`:331-340`);
//! - one `Trample` is emitted per victim, at that victim's position, sized `j`
//!   (`:333`);
//! - each hit slows the *trampler* by the profile's `slowdown`, and the sweep
//!   stops once its speed falls under `minSpeed` (`:351-361`).
//!
//! The profile's `fullSpeed`/`minSpeed`/toss numbers are the extracted ones in
//! [`super::specials`]. The bundle's `lastVictim` skip and its undead-infect
//! branch are not reachable here: the port's cooldown gate is the same window,
//! and neither mount's look is undead. A victim whose shield turned the blow
//! (`T < 1`) and whose shield carries a `brace` deals it back onto the trampler
//! (`:341-350`), scaled by the same speed fraction `j`.

use super::defs::UNIT_DEFS;
use super::specials::{self, Special, special_for};
use super::world::World;
use crate::sim::fmath::Det;

/// Extracted `m = 1.5` (`:305`, `:329`): the pad on both reach tests.
pub const REACH_PAD: f32 = 1.5;
/// Extracted `r.h = 46` (`:319`, module 380's grid pad): how far past the body
/// the bundle asks the spatial grid for candidates.
pub const GRID_PAD: f32 = 46.0;
/// Extracted `f = 0.6` (`:305`): a victim only tosses when its hit was at least
/// this strong.
pub const TOSS_MIN: f32 = 0.6;
/// Extracted `u.cooldown[i] = 0.35` after a hit (`:355`).
pub const COOLDOWN: f32 = 0.35;

/// One mount's melee numbers, the bundle's profile `p`.
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub damage: f32,
    pub min_speed: f32,
    pub full_speed: f32,
    pub knockback: f32,
    pub stun: f32,
    pub toss_chance: f32,
    pub toss_up: f32,
    pub toss_speed: f32,
    pub slowdown: f32,
}

/// The extracted profile for a mount flag (`0` Boar, `1` Cavalry).
pub fn profile(flag: u8, damage: f32) -> Profile {
    if flag == 0 {
        Profile {
            damage,
            min_speed: specials::BOAR_MIN_SPEED,
            full_speed: specials::BOAR_FULL_SPEED,
            knockback: specials::BOAR_KNOCKBACK,
            stun: specials::BOAR_STUN,
            toss_chance: specials::BOAR_TOSS_CHANCE,
            toss_up: specials::BOAR_TOSS_UP,
            toss_speed: specials::BOAR_TOSS_SPEED,
            slowdown: specials::BOAR_SLOWDOWN,
        }
    } else {
        Profile {
            damage,
            min_speed: specials::CAVALRY_MIN_SPEED,
            full_speed: specials::CAVALRY_FULL_SPEED,
            knockback: specials::CAVALRY_KNOCKBACK,
            stun: specials::CAVALRY_STUN,
            toss_chance: specials::CAVALRY_TOSS_CHANCE,
            toss_up: specials::CAVALRY_TOSS_UP,
            toss_speed: specials::CAVALRY_TOSS_SPEED,
            slowdown: specials::CAVALRY_SLOWDOWN,
        }
    }
}

/// Run the sweep for unit `i`. Returns how many victims it hit.
pub fn run(w: &mut World, i: usize) -> usize {
    let name = super::defs::UNIT_DEFS[w.units[i].def].name.clone();
    let Special::Toss(flag) = special_for(&name) else {
        return 0;
    };
    let base = super::defs::UNIT_DEFS[w.units[i].def]
        .damage_per_hit
        .unwrap_or(0.0);
    let p = profile(flag, base);
    let (x, y, heading, radius, team) = {
        let u = &w.units[i];
        (u.pos.x, u.pos.y, u.facing, u.radius, u.team)
    };
    let (hx, hy) = (heading.det_cos(), heading.det_sin());
    let mut speed = w.units[i].vel.x.det_hypot(w.units[i].vel.y);
    // The bundle only calls the trample above the profile's minimum speed
    // (`:22556`, `:15681`), so a standing mount does nothing.
    if speed < p.min_speed {
        return 0;
    }
    let who = super::voices::who(&w.units[i]);
    let mut hit = 0;
    let mut ids = Vec::new();
    candidates(w, x, y, radius + GRID_PAD + REACH_PAD, &mut ids);
    for j in ids {
        if j == i || !w.units[j].alive || w.units[j].hp <= 0.0 {
            continue;
        }
        if w.units[j].team == team || w.units[j].is_prop() || w.units[j].stance.climb > 0.0 {
            continue;
        }
        let dx = w.units[j].pos.x - x;
        let dy = w.units[j].pos.y - y;
        let d = dx.det_hypot(dy).max(0.001);
        if d > radius + w.units[j].radius + REACH_PAD {
            continue;
        }
        if dx * hx + dy * hy < 0.0 {
            continue;
        }
        let scale = (speed / p.full_speed).min(1.0);
        let m = super::damage::apply(w, j, p.damage * scale, i as i32);
        w.stats.impacts += 1;
        w.sounds.emit_source(
            crate::audio::Sfx::Trample,
            scale,
            w.units[j].pos.x,
            w.w,
            who,
        );
        let side = if hx * dy - hy * dx >= 0.0 { 1.0 } else { -1.0 };
        let dir = crate::types::Vec2 {
            x: 0.8 * hx - hy * side * 0.6,
            y: 0.8 * hy + hx * side * 0.6,
        };
        if m >= TOSS_MIN && w.rng.next_f32() < p.toss_chance {
            super::toss::toss(
                w,
                j,
                dir.x,
                dir.y,
                p.toss_speed * scale * m,
                p.toss_up * scale * m,
            );
        } else {
            super::explosion::knockback(w, j, dir, p.knockback * scale * m, p.stun * m);
        }
        // Shield-brace recoil (`:341-350`): `T < 1 && P > 0 && T(t, i, P*j, c)`.
        let brace = UNIT_DEFS[w.units[j].def]
            .shield
            .as_ref()
            .map_or(0.0, |s| s.brace);
        if m < 1.0 && brace > 0.0 {
            super::damage::apply(w, i, brace * scale, j as i32);
        }
        w.units[i].stance.attack = 1.0;
        w.units[i].vel.x *= p.slowdown;
        w.units[i].vel.y *= p.slowdown;
        speed *= p.slowdown;
        hit += 1;
        if speed < p.min_speed {
            break;
        }
    }
    if hit > 0 {
        w.units[i].cooldown = COOLDOWN;
    }
    hit
}

/// Fill `out` with the units the spatial grid puts within `range` of `(x, y)`.
/// Falls back to every unit when the world has no grid (unit tests, benches).
fn candidates(w: &World, x: f32, y: f32, range: f32, out: &mut Vec<usize>) {
    if w.grid.is_empty() {
        out.extend(0..w.units.len());
        return;
    }
    let cols = (w.w / w.grid_cell).ceil() as usize + 1;
    let rows = (w.h / w.grid_cell).ceil() as usize + 1;
    let c0 = ((x - range) / w.grid_cell).floor().max(0.0) as usize;
    let c1 = ((x + range) / w.grid_cell).ceil().min(cols as f32 - 1.0) as usize;
    let r0 = ((y - range) / w.grid_cell).floor().max(0.0) as usize;
    let r1 = ((y + range) / w.grid_cell).ceil().min(rows as f32 - 1.0) as usize;
    for cy in r0..=r1 {
        for cx in c0..=c1 {
            let idx = cy * cols + cx;
            if idx < w.grid.len() {
                out.extend_from_slice(&w.grid[idx]);
            }
        }
    }
}
