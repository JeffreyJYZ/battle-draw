//! Per-tick projectile travel: wall bounces, body hits with penetration,
//! plasma bursts and expiry.
//!
//! The bundle runs three projectile paths: `ct` for bullets, flames and plasma
//! (`c3e6031.pretty.js:3565-3670`), `lt` for grenades (`:3671-3819`) and `ft` for arrows (`:3822-3920`). This port shares one step and reads the
//! projectile's own fields to choose the path.

use super::damage;
use super::kill_log::CAUSE_BLOW;
use super::projectile::{WALL_CLEAR_HEIGHT, WALL_RESTITUTION};
use super::projectile_arrow as arrow_path;
use super::projectile_expire::bounce;
use super::projectile_flame as flame_path;
use super::projectile_hit::{PLASMA_HIT_RADIUS, bullet_hit_push, first_hit, shield_density};
use super::projectile_owner::{arrow, flame, owner_of};
use super::terrain::TerrainKind;
use super::world::World;
use crate::types::Vec2;

/// The bundle's `density ?? 1` fallback (`c3:6358`). A declared body uses its
/// own value from `UnitDef::density` instead; shields still add 2 (`:6360`).
pub const DEFAULT_DENSITY: f32 = 1.0;

/// Move every live projectile one tick and resolve what it meets.
pub fn projectile_hits(w: &mut World, dt: f32) {
    let mut i = 0;
    while i < w.projectiles.len() {
        if w.projectiles[i].alive {
            step_one(w, i, dt);
        }
        i += 1;
    }
    w.projectiles.retain(|p| p.alive);
}

fn step_one(w: &mut World, i: usize, dt: f32) {
    let p = w.projectiles[i];
    // The bundle dispatches by projectile kind (`c3:6280-6291`): Flame -> ct,
    // Arrow -> ft, Grenade -> lt; the rest take the shared sweep below. This
    // port has no `kind` field, so the owner's brush is the identity, as the
    // existing `arrow` helper already does.
    if flame(w, &p) {
        flame_path::step(w, i, dt);
        return;
    }
    if arrow(w, &p) {
        arrow_path::step(w, i, dt);
        return;
    }
    let from = p.pos;
    let to = Vec2 {
        x: from.x + p.vel.x * dt,
        y: from.y + p.vel.y * dt,
    };
    // A solid wall stops a shot, bursts a plasma bolt, and turns a lobbed
    // grenade back at half speed; `:3712` gates it on `4*apex*r*(1-r) < 10`.
    if p.arc_height() < WALL_CLEAR_HEIGHT && wall_at(w, to) {
        if p.plasma {
            super::projectile_expire::burst(w, i, to);
        } else if p.lobbed() {
            // `c3:3715-3720`: `Bounce` at the pre-move x, sized pre-restitution.
            bounce(w, from.x, 0.8, p.vel);
            w.projectiles[i].vel.x *= -WALL_RESTITUTION;
            w.projectiles[i].vel.y *= -WALL_RESTITUTION;
            w.projectiles[i].life -= dt;
            if w.projectiles[i].life <= 0.0 {
                super::projectile_expire::expire(w, i);
            }
        } else {
            w.sounds.emit_source(
                crate::audio::Sfx::Ricochet,
                0.6,
                to.x,
                w.w,
                crate::audio::Who::NONE,
            );
            let angle = (-(p.vel.y)).atan2(-(p.vel.x)) + 0.9 * w.rng.signed();
            w.dust
                .add(to.x, to.y, angle, 0.7, super::dust::DustKind::Spark);
            w.projectiles[i].alive = false;
        }
        return;
    }
    let extra = if p.plasma { PLASMA_HIT_RADIUS } else { 0.0 };
    let sx = to.x - from.x;
    let sy = to.y - from.y;
    let len2 = (sx * sx + sy * sy).max(1e-6);
    let mut barrel_hit: Option<(usize, f32)> = None;
    for (ti, t) in w.terrains.iter().enumerate() {
        if t.kind != TerrainKind::Barrel {
            continue;
        }
        let dx = t.pos.x - from.x;
        let dy = t.pos.y - from.y;
        let tt = ((dx * sx + dy * sy) / len2).clamp(0.0, 1.0);
        let cx = dx - sx * tt;
        let cy = dy - sy * tt;
        let reach = t.radius + extra;
        if cx * cx + cy * cy < reach * reach && barrel_hit.is_none_or(|(_, bt)| tt < bt) {
            barrel_hit = Some((ti, tt));
        }
    }
    // The bundle's near-miss arm (`c3:6335-6338`) runs inside the body sweep,
    // before the direct-hit resolution below. Separate `&mut World` pass:
    // `first_hit` only borrows, while `B.x` (`c3:11228-11235`) mutates morale.
    if !p.lobbed() {
        super::bullet_near_miss::suppress(w, &p, from, to);
    }
    let unit_hit = if !p.lobbed() {
        first_hit(w, &p, from, to)
    } else {
        None
    };
    let unit_t = unit_hit.map(|(_, at)| {
        if sx.abs() > 1e-6 {
            ((at.x - from.x) / sx).clamp(0.0, 1.0)
        } else if sy.abs() > 1e-6 {
            ((at.y - from.y) / sy).clamp(0.0, 1.0)
        } else {
            0.0
        }
    });
    let barrel_t = barrel_hit.map(|(_, t)| t);
    let barrel_first = match (barrel_t, unit_t) {
        (Some(bt), Some(ut)) => bt <= ut,
        (Some(_), None) => true,
        _ => false,
    };
    if barrel_first {
        if let Some((ti, _)) = barrel_hit {
            super::blasts::apply_barrel_shot(w, ti, true, p.penetration);
        }
        w.projectiles[i].alive = false;
        return;
    }
    if !p.lobbed()
        && let Some((j, at)) = unit_hit
    {
        w.stats.hits += 1;
        if p.plasma {
            super::projectile_expire::burst(w, i, at);
            return;
        }
        if super::projectile_deflect::try_deflect_gate(w, i, j, from, to, at) {
            return;
        }
        let owner = owner_of(w, &p);
        // The hit body takes the full damage before any penetration is spent
        // (`c3:6386-6389`), then `ot` scales what is left (`c3:3542-3543`).
        let blocked = damage::apply_cause(w, j, p.damage, owner, CAUSE_BLOW);
        // Extracted `B.p` (`c3:6389-6395`), with `climb > 0` gated in the helper.
        bullet_hit_push(w, j, from, to, p.damage, blocked);
        // Extracted hat knock (`c3:6397`): `At`'s state and sound half only.
        super::bullet_hat_knock::knock(w, j, p.damage, blocked);
        // Extracted impact tick (`c3:6400-6406`): a bullet or flame turned by a
        // shield rings as a Ricochet, anything else as a hit. The arrow's own
        // arm (`c3:3898-3904`, `:3899`) names `Block` instead and lives in
        // `projectile_arrow.rs`; an arrow never reaches this shared step.
        // The magnitude here is the shot's own `damage / 30` (capped at 1.5).
        let (impact, size) = if blocked < 0.5 {
            (crate::audio::Sfx::Ricochet, (p.damage / 30.0).min(1.5))
        } else if super::projectile_owner::shuriken(w, &p) {
            // Extracted `:6399-6404`: a Shuriken rings `ArrowHit` at 0.5.
            (crate::audio::Sfx::ArrowHit, 0.5)
        } else if arrow(w, &p) {
            (crate::audio::Sfx::ArrowHit, 1.0)
        } else {
            (crate::audio::Sfx::Impact, (p.damage / 30.0).min(1.5))
        };
        w.sounds
            .emit_source(impact, size, at.x, w.w, crate::audio::Who::NONE);
        let density = super::defs::UNIT_DEFS[w.units[j].def]
            .density
            .unwrap_or(DEFAULT_DENSITY)
            + shield_density(w, j, p.pos);
        if p.penetration > density {
            let pen = p.penetration;
            w.projectiles[i].damage *= (pen - density) / pen;
            w.projectiles[i].penetration = pen - density;
            w.projectiles[i].passed = j as i32;
        } else {
            w.projectiles[i].alive = false;
            return;
        }
    }
    w.projectiles[i].pos = to;
    w.projectiles[i].life -= dt;
    if w.projectiles[i].life <= 0.0 {
        super::projectile_expire::expire(w, i);
    }
}

pub(super) fn wall_at(w: &World, p: Vec2) -> bool {
    w.terrains
        .iter()
        .any(|t| t.kind == TerrainKind::Wall && t.contains(p))
}
#[cfg(test)]
#[path = "projectile_penetration_tests.rs"]
mod penetration_tests;
#[cfg(test)]
#[path = "projectile_step_tests.rs"]
mod tests;
