//! Dragon/Giant projectile deflect (`c3e6031.pretty.js:3500-3537`).
//!
//! Only `Dragon` and `Giant` declare `deflects: !0` (`:1448`, `:21361`); a
//! blocked hit rolls `at` before damage and, on success, reflects the shot,
//! damages and pushes the body, reduces damage/penetration, and lets the
//! projectile survive one px past the surface.

use super::damage;
use super::explosion;
use super::projectile_owner::owner_of;
use super::world::World;
use crate::audio::{Sfx, Who};
use crate::types::Vec2;

#[cfg(test)]
#[path = "projectile_deflect_tests.rs"]
mod tests;

/// Roll `at` (`c3:3500-3506`) for a deflect-capable body on a blocked hit.
/// Returns true and applies `st` when the roll succeeds.
pub fn try_deflect_gate(w: &mut World, i: usize, j: usize, from: Vec2, to: Vec2, at: Vec2) -> bool {
    if !super::defs::UNIT_DEFS[w.units[j].def].deflects {
        return false;
    }
    let density = super::defs::UNIT_DEFS[w.units[j].def]
        .density
        .unwrap_or(super::projectile_step::DEFAULT_DENSITY)
        + super::projectile_hit::shield_density(w, j, w.projectiles[i].pos);
    if w.projectiles[i].penetration > density {
        return false;
    }
    try_deflect(w, i, j, from, to, at)
}

pub fn try_deflect(w: &mut World, i: usize, j: usize, from: Vec2, to: Vec2, at: Vec2) -> bool {
    let p = w.projectiles[i];
    let sx = to.x - from.x;
    let sy = to.y - from.y;
    let len2 = (sx * sx + sy * sy).max(1e-6);
    let dx = w.units[j].pos.x - from.x;
    let dy = w.units[j].pos.y - from.y;
    let t = ((dx * sx + dy * sy) / len2).clamp(0.0, 1.0);
    let cx = dx - sx * t;
    let cy = dy - sy * t;
    let h = cx * cx + cy * cy;
    let radius = w.units[j].radius;
    let extra = if p.plasma {
        super::projectile_hit::PLASMA_HIT_RADIUS
    } else {
        0.0
    };
    let l = h.sqrt() / (radius + extra);
    let hh = ((l - 0.35) / 0.5).clamp(0.0, 1.0);
    if hh > 0.0 && w.rng.next_f32() < hh {
        deflect(w, i, j, at);
        true
    } else {
        false
    }
}

/// Reflect, damage, push, reduce and relocate a projectile that has just
/// deflected off body `j` at hit point `at`. `stats.hits` is already counted
/// by the caller (`c3:6363`), so this does not increment it again.
pub fn deflect(w: &mut World, i: usize, j: usize, at: Vec2) {
    let p = w.projectiles[i];
    let unit_pos = w.units[j].pos;
    // Impact normal from the body centre to the hit point (`c3:3516-3519`).
    let ux = at.x - unit_pos.x;
    let uy = at.y - unit_pos.y;
    let m = (ux * ux + uy * uy).sqrt().max(0.001);
    let kx = ux / m;
    let ky = uy / m;
    // Reflect across the surface normal when approaching (`c3:3521`).
    let dot = p.vel.x * kx + p.vel.y * ky;
    if dot < 0.0 {
        w.projectiles[i].vel.x -= 2.0 * dot * kx;
        w.projectiles[i].vel.y -= 2.0 * dot * ky;
    }
    w.projectiles[i].vel.x *= 0.7;
    w.projectiles[i].vel.y *= 0.7;

    let owner = owner_of(w, &p);
    let returned = damage::apply_cause(w, j, 0.2 * p.damage, owner, super::kill_log::CAUSE_BLOW);
    // Push along the impact normal (`c3:3527`, `1 * damage * 0.2 * _`).
    let push_dir = Vec2 { x: -kx, y: -ky };
    explosion::knockback(w, j, push_dir, 1.0 * p.damage * 0.2 * returned, 0.0);

    w.projectiles[i].damage *= 0.7;
    w.projectiles[i].penetration *= 0.5;
    w.projectiles[i].passed = j as i32;
    // Place the projectile one px past the surface (`c3:3532-3533`).
    w.projectiles[i].pos = Vec2 {
        x: at.x + kx,
        y: at.y + ky,
    };
    w.sounds
        .emit_source(Sfx::Ricochet, 1.0, at.x, w.w, Who::NONE);
}
