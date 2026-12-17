//! The Flamethrower's `ct` travel path (`c3:3565-3661`), split from
//! `projectile_step.rs` so each path stays under the repo's per-file cap.
//!
//! ```text
//! vx *= max(0, 1 - 2.5*dt)                       // 3570-3571
//! reach = radius + clamp(1 - life/maxLife) + 5    // 3612, 3642
//! only bodies with flammability > 0               // 3635
//! every flame spawns alight = 1                   // 1986
//! hit: B.h(damage), kindle, alight push (always on) // 3644-3655
//! after a hit, alight damage halves, not zeroes   // 3661
//! ```

use super::damage;
use super::defs::UNIT_DEFS;
use super::explosion;
use super::fire;
use super::kill_log::CAUSE_BLOW;
use super::projectile_hit::first_flammable_hit;
use super::projectile_owner::owner_of;
use super::projectile_step::wall_at;
use super::world::World;
use crate::types::Vec2;

pub(super) const VELOCITY_DAMP: f32 = 2.5;
pub(super) const QUERY_PAD: f32 = 5.0;
pub(super) const ALIGHT_PUSH: f32 = 0.35;
/// Alight kindle arm (`c3:3645`): `B.j(t,n,1.6*W.a,2.5)`.
pub(super) const ALIGHT_KINDLE_CHANCE: f32 = 2.5;
pub(super) const ALIGHT_KINDLE_SECONDS: f32 = 1.6 * fire::IGNITE_SECONDS;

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
    if wall_at(w, to) {
        w.projectiles[i].alive = false; // c3:3663-3664
        return;
    }
    if p.damage > 0.0 {
        let age = (1.0 - p.life / p.max_life.max(1.0e-6f32)).clamp(0.0, 1.0);
        let extra = age * p.scale + QUERY_PAD;
        if let Some((j, at)) = first_flammable_hit(w, &p, from, to, extra) {
            let owner = owner_of(w, &p);
            let blocked = damage::apply_cause(w, j, p.damage, owner, CAUSE_BLOW);
            let def = &UNIT_DEFS[w.units[j].def];
            // Every flame is spawned alight (`c3:1986`), so the hit takes the
            // alight `B.j` arm (`c3:3645`): chance `2.5 * flammability`, base
            // `1.6 * W.a = 6.4 s`. The non-alight arm (`c3:3656`, chance `1`,
            // `W.a = 4 s`) is unreachable here.
            if w.rng.next_f32() < ALIGHT_KINDLE_CHANCE * def.flammability {
                fire::kindle(w, j, ALIGHT_KINDLE_SECONDS);
            }
            // The bundle gates its push arm on the projectile's own `alight`
            // flag (`p.alight[e]`, `c3:3644-3655`), not on the target's burning
            // state. Every port flame is spawned alight (`c3:1986`), so the arm
            // is always-on here: each hit applies the `0.35 * damage` push along
            // the flame's velocity (`B.p`, `c3:3648-3655`), with `B.p`'s stun
            // argument 0.0 (`c3:3655`). `B.j` is the kindle helper
            // (`c3:11057-11060`), applied above, not a stun/fling term.
            let l = (p.vel.x * p.vel.x + p.vel.y * p.vel.y).sqrt().max(1.0);
            explosion::knockback(
                w,
                j,
                Vec2 {
                    x: p.vel.x / l,
                    y: p.vel.y / l,
                },
                ALIGHT_PUSH * p.damage * blocked,
                0.0,
            );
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
            // A flame is spawned alight (`c3:1986`), so `c3:3661` halves its
            // damage after a hit rather than zeroing it: the flame keeps
            // flying and can hit further bodies at half, quarter, ... damage.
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
