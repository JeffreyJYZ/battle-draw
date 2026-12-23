//! Projectile expiry and detonation: relights, bounces, splashes and the blast
//! burst. Split from [`super::projectile_step`] so both files stay under the
//! repo's per-file cap.

use super::explosion::{self, Blast};
use super::fmath::Det;
use super::projectile::{
    APEX_BOUNCE_SCALE, BOUNCE_LIFE_FRACTION, BOUNCE_MIN_LIFE, BOUNCE_SCALE, BOUNCE_SCATTER,
    ICE_APEX_BOUNCE_SCALE, ICE_BOUNCE_SCALE, ICE_BOUNCE_SCATTER,
};
use super::projectile_owner::{arrow, at_kind, owner_of};
use super::terrain::TerrainKind;
use super::world::World;
use crate::types::Vec2;

/// Queue one grenade `Bounce` (`c3:7497-7498`). The ring keeps the raw
/// magnitude `n`; the gain fold belongs in the `Bounce` arm of `audio::route`,
/// which applies `0.25 + 0.75 * min(1, n)` there, not at emission.
pub(super) fn bounce(w: &mut World, x: f32, scale: f32, vel: Vec2) {
    let speed = vel.x.det_hypot(vel.y);
    w.sounds.emit_source(
        crate::audio::Sfx::Bounce,
        scale * (speed / 200.0).min(1.0),
        x,
        w.w,
        crate::audio::Who::NONE,
    );
}

/// The extracted expiry (`c3:3771-3818`): water kills the relights, ice grants
/// one, and a grenade with relights left scatters and flies again instead of
/// detonating.
pub(super) fn expire(w: &mut World, i: usize) {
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
        // `c3:3781-3786`: `Bounce` at the landing x, sized before c3:3794-3795
        // overwrites the velocity with the scattered vector. Grenade-only.
        if p.lobbed() {
            bounce(w, p.pos.x, 1.0, p.vel);
        }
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
        // `c3:3797`: the relit arc loses most of its height, less on ice.
        p.apex *= if ice {
            ICE_APEX_BOUNCE_SCALE
        } else {
            APEX_BOUNCE_SCALE
        };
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

/// Build the extracted blast from the projectile's own fields and resolve it.
pub(super) fn burst(w: &mut World, i: usize, at: Vec2) {
    let p = w.projectiles[i];
    let b = Blast {
        radius: p.blast,
        min_falloff: p.min_falloff,
        damage: p.damage,
        push: p.push,
        stun: p.stun,
        noise_radius: p.noise_radius,
        // The only non-plasma blast descriptor here is the Grenadier's `Ee`
        // (`c3:4881-4892`); a plasma bolt declares no toss fields and so takes
        // the bundle's no-toss arm (`c3:11148-11149`).
        toss_up: if p.plasma {
            0.0
        } else {
            super::specials::GRENADE_TOSS_UP
        },
        toss_speed: if p.plasma {
            0.0
        } else {
            super::specials::GRENADE_TOSS_SPEED
        },
        toss_from: if p.plasma {
            0.0
        } else {
            super::specials::GRENADE_TOSS_FROM
        },
        // Re-recorded 2026-12-16: the plasma bolt now carries the bundle's
        // `hatChance` 0.2 (`c3:19134`) instead of a stand-in zero. Its roll is
        // still corpse-only, and `explode` loops over live bodies, so no plasma
        // blast consumes the draw today; the descriptor matches the bundle.
        hat_chance: if p.plasma {
            super::explosion::PLASMA_HAT_CHANCE
        } else {
            super::specials::GRENADE_HAT_CHANCE
        },
        plasma: p.plasma,
        owner: owner_of(w, &p),
    };
    explosion::explode(w, at, &b);
    w.projectiles[i].alive = false;
}
