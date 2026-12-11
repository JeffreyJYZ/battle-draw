//! Per-tick projectile travel: wall bounces, body hits with penetration,
//! plasma bursts and expiry.
//!
//! The bundle runs three projectile paths: `ct` for bullets, flames and plasma
//! (`c3e6031.pretty.js:3565-3670`), `lt` for grenades (`:3671-3819`) and `ft`
//! for arrows (`:3822-3920`). This port shares one step and reads the
//! projectile's own fields to choose the path.

use super::damage;
use super::explosion::{self, Blast};
use super::kill_log::CAUSE_BLOW;
use super::projectile::{
    BOUNCE_LIFE_FRACTION, BOUNCE_MIN_LIFE, BOUNCE_SCALE, BOUNCE_SCATTER, ICE_BOUNCE_SCALE,
    ICE_BOUNCE_SCATTER, WALL_RESTITUTION,
};
use super::projectile_hit::{PLASMA_HIT_RADIUS, first_hit, shield_density};
use super::terrain::TerrainKind;
use super::world::{Projectile, World};
use crate::types::Vec2;

/// A body's extracted default density (`density ?? 1`, `c3:6358`). The port
/// does not carry per-unit density, so every body is 1.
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
    let from = p.pos;
    let to = Vec2 {
        x: from.x + p.vel.x * dt,
        y: from.y + p.vel.y * dt,
    };
    // A solid wall stops a shot, bursts a plasma bolt, and turns a lobbed
    // grenade back at half speed (`c3:3663`, `:6341`, `:3712-3722`).
    if wall_at(w, to) {
        if p.plasma {
            burst(w, i, to);
        } else if p.lobbed() {
            w.projectiles[i].vel.x *= -WALL_RESTITUTION;
            w.projectiles[i].vel.y *= -WALL_RESTITUTION;
            w.projectiles[i].life -= dt;
            if w.projectiles[i].life <= 0.0 {
                expire(w, i);
            }
        } else {
            // Extracted ricochet off a solid (`:6411`): size 0.6 at the impact.
            w.sounds.emit_source(
                crate::audio::Sfx::Ricochet,
                0.6,
                to.x,
                w.w,
                crate::audio::Who::NONE,
            );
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
            super::blasts::apply_barrel_shot(w, ti);
        }
        w.projectiles[i].alive = false;
        return;
    }
    if !p.lobbed()
        && let Some((j, at)) = unit_hit
    {
        w.stats.hits += 1;
        if p.plasma {
            burst(w, i, at);
            return;
        }
        let owner = owner_of(w, &p);
        // The hit body takes the full damage before any penetration is spent
        // (`c3:6386-6389`), then `ot` scales what is left (`c3:3542-3543`).
        let blocked = damage::apply_cause(w, j, p.damage, owner, CAUSE_BLOW);
        // Extracted impact tick (`c3:6400-6406`, `:3898-3904`): a shot turned by
        // a shield rings as a ricochet, anything else as a hit. The magnitude is
        // the shot's own `damage / 30` (capped at 1.5); an arrow is its own name
        // because an arrow must not play the bullet's preset.
        let (impact, size) = if blocked < 0.5 {
            (crate::audio::Sfx::Ricochet, (p.damage / 30.0).min(1.5))
        } else if arrow(w, &p) {
            (crate::audio::Sfx::ArrowHit, 1.0)
        } else {
            (crate::audio::Sfx::Impact, (p.damage / 30.0).min(1.5))
        };
        w.sounds
            .emit_source(impact, size, at.x, w.w, crate::audio::Who::NONE);
        let density = DEFAULT_DENSITY + shield_density(w, j, p.pos);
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
        expire(w, i);
    }
}

/// The extracted expiry (`c3:3771-3818`): water kills the relights, ice grants
/// one, and a grenade with relights left scatters and flies again instead of
/// detonating.
fn expire(w: &mut World, i: usize) {
    let mut p = w.projectiles[i];
    let wet = at_kind(w, p.pos, TerrainKind::Water);
    let ice = at_kind(w, p.pos, TerrainKind::Ice);
    let deep = w.depth_at(p.pos) >= super::terrain_mask::DEEP_LEVEL;
    if wet {
        p.bounces = 0;
        // Extracted (`c3:3771-3774`): a lobbed shot coming down in deep water
        // splashes 0.8 as its bounces are spent.
        if deep && p.lobbed() {
            super::water_fx::splash_puff(w, p.pos, -std::f32::consts::FRAC_PI_2, 0.8);
        }
    }
    if ice && p.scale < 2.0 {
        p.scale = 2.0;
        p.bounces = p.bounces.saturating_add(1);
    }
    if p.bounces > 0 {
        p.bounces -= 1;
        let scatter = if ice {
            ICE_BOUNCE_SCATTER
        } else {
            BOUNCE_SCATTER
        };
        let a = scatter * w.rng.signed();
        let scale = if ice { ICE_BOUNCE_SCALE } else { BOUNCE_SCALE };
        let (sin, cos) = a.sin_cos();
        p.vel = Vec2 {
            x: (p.vel.x * cos - p.vel.y * sin) * scale,
            y: (p.vel.x * sin + p.vel.y * cos) * scale,
        };
        p.life = (BOUNCE_LIFE_FRACTION * p.max_life).max(BOUNCE_MIN_LIFE);
        p.max_life = p.life;
        p.trail = -1.0;
        w.projectiles[i] = p;
        return;
    }
    if p.blast > 0.0 {
        burst(w, i, p.pos);
    } else {
        // Extracted (`c3:6435-6444`): a shot that dies over deep water with no
        // blast to spend leaves a 0.5 Splash puff instead.
        if deep {
            super::water_fx::splash_puff(w, p.pos, -std::f32::consts::FRAC_PI_2, 0.5);
        } else if arrow(w, &p) {
            // Extracted arrow landing (`:3908`): `arrow-hit` at size 0.5 where
            // the arrow runs out over dry ground.
            w.sounds.emit_source(
                crate::audio::Sfx::ArrowHit,
                0.5,
                p.pos.x,
                w.w,
                crate::audio::Who::NONE,
            );
        }
        w.projectiles[i].alive = false;
    }
}

fn burst(w: &mut World, i: usize, at: Vec2) {
    let p = w.projectiles[i];
    let b = Blast {
        radius: p.blast,
        min_falloff: p.min_falloff,
        damage: p.damage,
        push: p.push,
        stun: p.stun,
        noise_radius: p.noise_radius,
        plasma: p.plasma,
        owner: owner_of(w, &p),
    };
    explosion::explode(w, at, &b);
    w.projectiles[i].alive = false;
}

fn wall_at(w: &World, p: Vec2) -> bool {
    w.terrains
        .iter()
        .any(|t| t.kind == TerrainKind::Wall && t.contains(p))
}

/// Does this shot come from the Archer? The reference separates an arrow from a
/// bullet by the projectile's kind (`p.kind[e] === P.a.Shuriken`, `:6399`); this
/// port's projectile carries no kind, so the owner's brush is the identity and
/// the Archer is the only bow (`:22392`, `:22398`).
fn arrow(w: &World, p: &Projectile) -> bool {
    let owner = owner_of(w, p);
    owner >= 0 && super::defs::UNIT_DEFS[w.units[owner as usize].def].name == "Archer"
}

fn at_kind(w: &World, p: Vec2, kind: TerrainKind) -> bool {
    w.terrains.iter().any(|t| t.kind == kind && t.contains(p))
}

/// The owner a projectile's hit or blast credits: the extracted
/// `isCurrent(owner, ownerGen)` check (`c3e6031.pretty.js:3615-3616`,
/// `3696-3697`). A unit slot is never reused here, so being alive is the whole
/// test; a grenade dropped by a dying body therefore credits nobody.
pub fn owner_of(w: &World, p: &Projectile) -> i32 {
    if p.owner >= 0 && (p.owner as usize) < w.units.len() && w.units[p.owner as usize].alive {
        p.owner
    } else {
        -1
    }
}

#[cfg(test)]
#[path = "projectile_step_tests.rs"]
mod tests;
