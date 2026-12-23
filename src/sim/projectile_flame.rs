//! The Flamethrower's `ct` travel path (`c3:3565-3661`), split from
//! `projectile_step.rs` so each path stays under the repo's per-file cap.
//!
//! vx *= max(0, 1 - 2.5*dt)                        // 3570-3571
//! live ice: harm(age*scale, 0.9*scale*dt), chance-3 Steam // 3587-3595
//! deep water: life -= 4*dt, chance-0.08 Steam     // 3596-3603
//! hit reach = radius + age*scale (+5 only grid T) // 3612, 3619-3626, 3642
//! hit arms by `alight`, then halve or zero damage // 3644-3661

use super::damage;
use super::defs::UNIT_DEFS;
use super::dust::DustKind;
use super::explosion;
use super::fire;
use super::kill_log::CAUSE_BLOW;
use super::projectile_hit::flammable_hits;
use super::projectile_owner::owner_of;
use super::projectile_step::wall_at;
use super::terrain_mask::DEEP_LEVEL;
use super::world::World;
use crate::types::Vec2;

pub(super) const VELOCITY_DAMP: f32 = 2.5;
pub(super) const ALIGHT_PUSH: f32 = 0.35;
/// `c3:3599`: deep water shortens a flame's life by `4 * dt` each tick.
pub(super) const DEEP_STEAM_LIFE_CUT: f32 = 4.0;
/// `c3:3600`: the Steam arm rolls `rng.next() < 0.08`.
pub(super) const DEEP_STEAM_CHANCE: f32 = 0.08;
/// `c3:3601`: one Steam puff of size `0.5` at `-PI/2`.
pub(super) const DEEP_STEAM_PUFF_SIZE: f32 = 0.5;
/// `c3:3603`: `18 / X.c`, with `X.c = 26` (`c3:11648`).
pub(super) const DEEP_STEAM_SOUND_SIZE: f32 = 18.0 / 26.0;
// c3:3587-3595: live ice takes damage `0.9*scale*dt` over reach `age*scale`;
// a `rng.next() < 3*dt` roll then adds one size-`0.8` Steam puff; `minFactor` = 1.
pub(super) const ICE_HARM_DAMAGE_FACTOR: f32 = 0.9;
pub(super) const ICE_HARM_STEAM_CHANCE_PER_S: f32 = 3.0;
pub(super) const ICE_HARM_STEAM_SIZE: f32 = 0.8;
pub(super) const ICE_HARM_MIN_FACTOR: f32 = 1.0;
/// Alight kindle arm (`c3:3645`): `B.j(t,n,1.6*W.a,2.5)`.
pub(super) const ALIGHT_KINDLE_CHANCE: f32 = 2.5;
pub(super) const ALIGHT_KINDLE_SECONDS: f32 = 1.6 * fire::IGNITE_SECONDS;

/// Alight push (`c3:3648-3655`): `0.35 * damage` along velocity, stun `0.0`.
/// `c3:3644` discards `B.h`'s shield return, so the push is unscaled and
/// `blocked` only picks the sound; the `hp > 0` guard (`c3:3647`) is at the call.
pub(super) fn apply_alight_push(w: &mut World, j: usize, vel: Vec2, damage: f32, _blocked: f32) {
    let l = (vel.x * vel.x + vel.y * vel.y).sqrt().max(1.0);
    explosion::knockback(
        w,
        j,
        Vec2 {
            x: vel.x / l,
            y: vel.y / l,
        },
        ALIGHT_PUSH * damage, // c3:3653, unscaled by shield (c3:3644 discards B.h)
        0.0,                  // c3:3655
    );
}

pub(super) fn step(w: &mut World, i: usize, dt: f32) {
    let damp = (1.0 - VELOCITY_DAMP * dt).max(0.0);
    let p = w.projectiles[i];
    w.projectiles[i].vel = Vec2 {
        x: p.vel.x * damp,
        y: p.vel.y * damp,
    };
    let p = w.projectiles[i];
    let from = p.pos;
    let to = Vec2 {
        x: from.x + p.vel.x * dt,
        y: from.y + p.vel.y * dt,
    };
    // `c3:3587-3595`: live ice takes `0.9*scale*dt` harm over reach `age*scale`
    // and a `rng.next() < 3*dt` roll adds one size-`0.8` Steam puff at the tick's
    // start point. It precedes the deep-water roll (`c3:3600`) for RNG order,
    // and `age` is read before the `4*dt` life cut (`c3:3599`).
    let age = (1.0 - p.life / p.max_life.max(1.0e-6f32)).clamp(0.0, 1.0);
    if w.ice.harm(
        from,
        age * p.scale,
        ICE_HARM_DAMAGE_FACTOR * p.scale * dt,
        ICE_HARM_MIN_FACTOR,
    ) && w.rng.next_f32() < ICE_HARM_STEAM_CHANCE_PER_S * dt
    {
        w.dust.add(
            from.x,
            from.y,
            -std::f32::consts::FRAC_PI_2,
            ICE_HARM_STEAM_SIZE,
            DustKind::Steam,
        );
    }
    // `c3:3596-3603`: over deep water the flame burns `4 * dt` sooner and a
    // `rng.next() < 0.08` roll raises a size-`0.5` Steam puff and a Steam sound.
    // `oil.slickAt` is inert (no oil field); `t.steam.add` (`:3602`) has no
    // port counterpart. This sits before wall removal for RNG order.
    if w.depth_at(from) >= DEEP_LEVEL {
        w.projectiles[i].life -= DEEP_STEAM_LIFE_CUT * dt;
        if w.rng.next_f32() < DEEP_STEAM_CHANCE {
            w.dust.add(
                from.x,
                from.y,
                -std::f32::consts::FRAC_PI_2,
                DEEP_STEAM_PUFF_SIZE,
                DustKind::Steam,
            );
            // `:3602`: the same puff raises a steam puff at 6 px above, radius
            // 18 and life 1.6, drawn from no RNG.
            w.steam.add(from.x, from.y - 6.0, 18.0, 1.6, w.time);
            w.sounds
                .emit_at(crate::audio::Sfx::Steam, DEEP_STEAM_SOUND_SIZE, from.x, w.w);
        }
    }
    if wall_at(w, to) {
        w.projectiles[i].alive = false; // c3:3663-3664
        return;
    }
    if p.damage > 0.0 {
        let extra = age * p.scale; // c3:3642-3643: radius + j, no +5
        let hits = flammable_hits(w, &p, from, to, extra);
        if !hits.is_empty() {
            let owner = owner_of(w, &p);
            // `p` is a snapshot taken before the loop, so `p.damage` stays at
            // the pre-halving value for every body (`c3:3644`, `:3653`).
            for (j, at) in hits {
                let blocked = damage::apply_cause(w, j, p.damage, owner, CAUSE_BLOW);
                let def = &UNIT_DEFS[w.units[j].def];
                // `c3:3644-3656`: the projectile's own `alight` picks the arm.
                if p.alight {
                    // `c3:3645`: chance `2.5 * flammability`, base `1.6 * W.a`.
                    if w.rng.next_f32() < ALIGHT_KINDLE_CHANCE * def.flammability {
                        fire::kindle(w, j, ALIGHT_KINDLE_SECONDS);
                    }
                    // `c3:3647-3655`: only a survivor is pushed, unscaled.
                    if w.units[j].hp > 0.0 {
                        apply_alight_push(w, j, p.vel, p.damage, blocked);
                    }
                } else if w.rng.next_f32() < def.flammability {
                    // `c3:3656`: `B.j(t,n,W.a,1)`, chance `1 * flammability`,
                    // base `W.a = 4 s`, and no push.
                    fire::kindle(w, j, fire::IGNITE_SECONDS);
                }
                w.stats.hits += 1;
                w.sounds.emit_source(
                    if blocked < 0.5 {
                        crate::audio::Sfx::Ricochet
                    } else {
                        crate::audio::Sfx::Impact
                    },
                    (p.damage / 30.0).min(1.5),
                    at.x,
                    w.w,
                    crate::audio::Who::NONE,
                );
            }
            // `c3:3661`: one spend after the loop. Alight halves; non-alight
            // zeroes, so later ticks skip the whole hit loop (`c3:3604`).
            w.projectiles[i].damage = if p.alight { p.damage * 0.5 } else { 0.0 };
        }
    }
    w.projectiles[i].pos = to;
    w.projectiles[i].life -= dt;
    if w.projectiles[i].life <= 0.0 || to.x < 0.0 || to.y < 0.0 || to.x > w.w || to.y > w.h {
        w.projectiles[i].alive = false; // c3:3667-3669
    }
}

#[cfg(test)]
#[path = "projectile_flame_alight_tests.rs"]
mod alight_tests;

#[cfg(test)]
#[path = "projectile_flame_kindle_tests.rs"]
mod kindle_tests;

#[cfg(test)]
#[path = "projectile_flame_push_tests.rs"]
mod push_tests;

#[cfg(test)]
#[path = "projectile_flame_reach_tests.rs"]
mod reach_tests;

#[cfg(test)]
#[path = "projectile_flame_multi_hit_tests.rs"]
mod multi_hit_tests;

#[cfg(test)]
#[path = "projectile_flame_steam_tests.rs"]
mod steam_tests;

#[cfg(test)]
#[path = "projectile_flame_ice_tests.rs"]
mod ice_tests;

#[cfg(test)]
#[path = "projectile_flame_non_alight_tests.rs"]
mod non_alight_tests;
