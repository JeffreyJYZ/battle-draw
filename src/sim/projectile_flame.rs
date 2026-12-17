//! The Flamethrower's `ct` travel path (`c3:3565-3661`), split from
//! `projectile_step.rs` so each path stays under the repo's per-file cap.
//!
//! ```text
//! vx *= max(0, 1 - 2.5*dt)                       // 3570-3571
//! hit reach = radius + clamp(1 - life/maxLife)*scale // 3612, 3642
//! +5 bounds only the grid-cell window T               // 3613, 3619-3626
//! only bodies with flammability > 0               // 3635
//! every flame spawns alight = 1                   // 1986
//! every in-reach hit: B.h(full damage), kindle, alight push // 3644-3655
//! damage halves once per tick after all hits, not zeroes // 3657, 3661
//! ```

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
/// Alight kindle arm (`c3:3645`): `B.j(t,n,1.6*W.a,2.5)`.
pub(super) const ALIGHT_KINDLE_CHANCE: f32 = 2.5;
pub(super) const ALIGHT_KINDLE_SECONDS: f32 = 1.6 * fire::IGNITE_SECONDS;

/// The bundle's alight push arm (`c3:3648-3655`): force `0.35 * damage`
/// (`c3:3653`) along the flame's velocity, with `B.p`'s stun argument `0.0`
/// (`c3:3655`). `c3:3644` discards `B.h`'s shield-scaled return with a comma
/// expression, so the push is unscaled: the caller's `blocked` is deliberately
/// not a factor here and only selects the impact sound. The target-liveness
/// guard `u.hp[n] > 0` (`c3:3647`) is applied by the caller after damage.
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
    // `c3:3596-3603`: over deep water the flame burns `4 * dt` sooner, and a
    // `rng.next() < 0.08` roll raises one Steam puff and one Steam sound at the
    // tick's start point. The bundle's `oil.slickAt` gate is inert here (no oil
    // field, row 28). `t.steam.add` (`c3:3602`) has no port counterpart; the
    // Steam puff rides the shared dust ring (`DustKind::Steam`). This sits
    // before wall removal as the bundle's comma expression does (`:3579-3604`),
    // so the RNG order matches even on a tick that hits a wall.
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
            w.sounds
                .emit_at(crate::audio::Sfx::Steam, DEEP_STEAM_SOUND_SIZE, from.x, w.w);
        }
    }
    if wall_at(w, to) {
        w.projectiles[i].alive = false; // c3:3663-3664
        return;
    }
    if p.damage > 0.0 {
        let age = (1.0 - p.life / p.max_life.max(1.0e-6f32)).clamp(0.0, 1.0);
        let extra = age * p.scale; // c3:3642-3643: radius + j, no +5
        let hits = flammable_hits(w, &p, from, to, extra);
        if !hits.is_empty() {
            let owner = owner_of(w, &p);
            // `p` is a snapshot taken before the loop, so `p.damage` stays at
            // the pre-halving value for every body (`c3:3644`, `:3653`).
            for (j, at) in hits {
                let blocked = damage::apply_cause(w, j, p.damage, owner, CAUSE_BLOW);
                let def = &UNIT_DEFS[w.units[j].def];
                // Every flame is spawned alight (`c3:1986`), so each hit takes
                // the alight `B.j` arm (`c3:3645`): chance `2.5 * flammability`,
                // base `1.6 * W.a = 6.4 s`. The non-alight arm (`c3:3656`,
                // chance `1`, `W.a = 4 s`) is unreachable here.
                if w.rng.next_f32() < ALIGHT_KINDLE_CHANCE * def.flammability {
                    fire::kindle(w, j, ALIGHT_KINDLE_SECONDS);
                }
                // The push arm is gated on the projectile's own `alight` flag
                // (`p.alight[e]`, `c3:3644`), always true for a port flame
                // (`c3:1986`), *and* on the target still having hp (`u.hp[n] > 0`,
                // `c3:3647`). `damage::apply_cause` zeroes hp and clears `alive`
                // on a lethal hit (`damage.rs:178-182`), so a body killed by
                // this hit is not pushed. `B.h`'s shield-scaled return is
                // discarded (`c3:3644`); `B.p` pushes `0.35 * damage` unscaled
                // (`c3:3653`) with stun 0.0 (`c3:3655`). `B.j` is the kindle
                // helper (`c3:11057-11060`), applied above.
                if w.units[j].hp > 0.0 {
                    apply_alight_push(w, j, p.vel, p.damage, blocked);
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
            // A flame is spawned alight (`c3:1986`), so `c3:3661` halves its
            // damage once after every in-reach hit of this tick rather than
            // zeroing it: `I = !0` is set inside the body loop (`:3657`) and
            // the single halving follows the loop. The flame keeps flying and
            // can hit further bodies at half, quarter, ... damage on later
            // ticks. `p` is the pre-loop snapshot, so all bodies in one tick
            // take the same full damage before this one factor is applied.
            w.projectiles[i].damage *= 0.5;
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
