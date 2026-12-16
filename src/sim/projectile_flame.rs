//! The Flamethrower's `ct` travel path (`c3:3565-3661`), split from
//! `projectile_step.rs` so each path stays under the repo's per-file cap.
//!
//! ```text
//! vx *= max(0, 1 - 2.5*dt)                       // 3570-3571
//! reach = radius + clamp(1 - life/maxLife) + 5    // 3612, 3642
//! only bodies with flammability > 0               // 3635
//! hit: B.h(damage), kindle, push an alight body   // 3644-3655
//! after any hit, damage = 0 (not alight)          // 3661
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
            let was_alight = w.units[j].burning > 0.0;
            let blocked = damage::apply_cause(w, j, p.damage, owner, CAUSE_BLOW);
            let def = &UNIT_DEFS[w.units[j].def];
            if w.rng.next_f32() < def.flammability {
                fire::kindle(w, j, fire::IGNITE_SECONDS); // c3:3656, chance 1
            }
            // This port has no projectile `alight` flag (`c3:12708` leaves it
            // 0 at spawn), so the target's own burning state is the counterpart
            // for the bundle's push-alight arm (`c3:3648-3655`).
            if was_alight {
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
            // With `p.alight = 0` the reference zeroes the flame's damage after
            // its first body (`c3:3661`); it keeps flying and ageing but hurts
            // nobody else.
            w.projectiles[i].damage = 0.0;
        }
    }
    w.projectiles[i].pos = to;
    w.projectiles[i].life -= dt;
    if w.projectiles[i].life <= 0.0 || to.x < 0.0 || to.y < 0.0 || to.x > w.w || to.y > w.h {
        w.projectiles[i].alive = false; // c3:3667-3669
    }
}
