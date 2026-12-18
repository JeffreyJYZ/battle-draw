//! The Archer's `ft` travel path (`c3:3822-3915`), split from
//! `projectile_step.rs` so each path stays under the repo's per-file cap.
//!
//! The arrow moves and ages first; it only resolves on the tick its life runs
//! out, against a body within 5 px of the *final point*, never a body merely
//! crossed mid-flight (`:3831-3854`). The perch redirect, eye-shot blind,
//! stuck-arrow decal and oil ignition arms are named below where this port has
//! no counterpart state; the dry-landing 50 % mine arm is live (`:3912`).

use super::blasts;
use super::damage;
use super::defs::UNIT_DEFS;
use super::explosion;
use super::fire;
use super::kill_log::CAUSE_BLOW;
use super::projectile_hit::at_point;
use super::projectile_owner::owner_of;
use super::specials::MINE_ARM_FUSE;
use super::terrain::MINE_RADIUS;
use super::terrain::TerrainKind;
use super::terrain::mine_state;
use super::world::World;
use crate::sim::fmath::Det;
use crate::types::Vec2;

pub(super) const EYE_SHOT_BONUS: f32 = 60.0;
/// `c3:3908`, `:3910`: a deep-water landing Splash carries magnitude `0.6`,
/// both as the sound size and the puff size.
pub(super) const DEEP_SPLASH_SIZE: f32 = 0.6;
/// `c3:3908`: a dry landing keeps `ArrowHit` at `0.5`.
pub(super) const DRY_LANDING_SIZE: f32 = 0.5;
/// `c3:20054`: module 615's `j` gate `A = 0.5` (`:20098-20102`).
pub(super) const ARROW_MINE_ARM_CHANCE: f32 = 0.5;

pub(super) fn step(w: &mut World, i: usize, dt: f32) {
    let p = w.projectiles[i];
    let at = Vec2 {
        x: (p.pos.x + p.vel.x * dt).clamp(0.0, w.w),
        y: (p.pos.y + p.vel.y * dt).clamp(0.0, w.h),
    };
    w.projectiles[i].pos = at;
    w.projectiles[i].life -= dt;
    if w.projectiles[i].life > 0.0 {
        return; // c3:3832-3834
    }
    let p = w.projectiles[i];
    let v = (p.vel.x * p.vel.x + p.vel.y * p.vel.y).sqrt().max(1.0);
    let dir = Vec2 {
        x: p.vel.x / v,
        y: p.vel.y / v,
    };
    if let Some(j) = at_point(w, &p, at) {
        // A perched body would redirect the hit to its tree (`c3:3857-3860`).
        // Here `stance.perch` holds a terrain index, not a unit, so there is
        // no unit to redirect to and the arrow stays on the body it reached.
        let _perch_roll =
            w.units[j].stance.climb > 0.5 && w.units[j].stance.perch > 0 && w.rng.next_f32() < 0.6;
        let owner = owner_of(w, &p);
        let def = &UNIT_DEFS[w.units[j].def];
        let behind =
            (w.units[j].facing.det_cos() * dir.x + w.units[j].facing.det_sin() * dir.y) < -0.8;
        let eye = super::defs_table::eye_shot_for(&def.name);
        // Re-recorded 2026-12-16: the bundle's `blind[l] === 0` gate is now the
        // unit's own permanent flag (`:3887-3894`), not the stand-in "no target".
        // A Giant already tracking a target can be blinded, and stays blind for
        // life; sight drops to 55 px through `ai::sight_for`. The +60 damage,
        // target clear, hit count and removal stay in the bundle's order.
        if eye > 0.0 && !w.units[j].blind && behind && w.rng.next_f32() < eye {
            w.units[j].blind = true;
            w.units[j].target = None;
            damage::apply_cause(w, j, p.damage + EYE_SHOT_BONUS, owner, CAUSE_BLOW);
            w.stats.hits += 1;
            w.projectiles[i].alive = false;
            return;
        }
        let blocked = damage::apply_cause(w, j, p.damage, owner, CAUSE_BLOW);
        // `c3:3863`: an alight arrow ignites the struck body (`B.m(t, l, W.a)`).
        if p.alight {
            fire::kindle(w, j, fire::IGNITE_SECONDS);
        }
        explosion::knockback(w, j, dir, 45.0 * blocked, 0.1 * blocked); // c3:3896
        // `c3:3898-3904`, `:3899`: a shield-facing arrow (x < 0.5) names `Block`,
        // not the bullet path's `Ricochet` (`c3:6401`); an unblocked hit keeps
        // `ArrowHit`. `Block` routes to the silent Hit group (`audio/route.rs`).
        w.sounds.emit_source(
            if blocked < 0.5 {
                crate::audio::Sfx::Block
            } else {
                crate::audio::Sfx::ArrowHit
            },
            1.0,
            at.x,
            w.w,
            crate::audio::Who::NONE,
        );
        w.stats.hits += 1;
        // `pt` sticks the arrow in the victim (`c3:3897`); this sim has no
        // stuck-arrow decal state, so only the hit sound and push are carried.
    } else if let Some(ti) = prop_at(w, at) {
        // A prop takes the punctured arm (`c3:3864-3877`); a Tree here has no
        // `onPunctured` state, so only the Barrel gets its blast.
        if w.terrains[ti].kind == TerrainKind::Barrel {
            blasts::apply_barrel_shot(w, ti, false, 0.0);
        }
        w.sounds.emit_source(
            crate::audio::Sfx::ArrowHit,
            1.0,
            at.x,
            w.w,
            crate::audio::Who::NONE,
        );
    } else {
        // `c3:3907-3912`: over deep water a landing raises a Splash at `0.6`
        // and one size-`0.6` Splash puff at `-PI/2`; dry ground keeps ArrowHit
        // at `0.5` and rolls the 50 % mine arm. The stuck-arrow decal and oil
        // ignition stay deferred (no counterpart state here).
        let deep = w.depth_at(at) >= super::terrain_mask::DEEP_LEVEL;
        w.sounds.emit_source(
            if deep {
                crate::audio::Sfx::Splash
            } else {
                crate::audio::Sfx::ArrowHit
            },
            if deep {
                DEEP_SPLASH_SIZE
            } else {
                DRY_LANDING_SIZE
            },
            at.x,
            w.w,
            crate::audio::Who::NONE,
        );
        if deep {
            super::water_fx::splash_puff(w, at, -std::f32::consts::FRAC_PI_2, DEEP_SPLASH_SIZE);
        } else {
            // `c3:3911-3912`: the dry arm adds the stuck-arrow decal (no state
            // here) and calls module 615's `j` (`:20098-20102`). `j` finds the
            // nearest mine first, then rolls `rng.next() < A`, so a miss spends
            // no draw; `E` arms with `m = 0.4` and one MineArm at magnitude 1.
            if let Some(p) = mine_state::nearest_unarmed(w, at, MINE_RADIUS) {
                if w.rng.next_f32() < ARROW_MINE_ARM_CHANCE {
                    mine_state::arm(w, p, MINE_ARM_FUSE);
                    w.sounds.emit_at(crate::audio::Sfx::MineArm, 1.0, p.x, w.w);
                }
            }
        }
    }
    w.projectiles[i].alive = false; // c3:3915
}

fn prop_at(w: &World, at: Vec2) -> Option<usize> {
    w.terrains
        .iter()
        .position(|t| matches!(t.kind, TerrainKind::Barrel | TerrainKind::Tree) && t.contains(at))
}

#[cfg(test)]
#[path = "projectile_arrow_landing_tests.rs"]
mod landing_tests;

#[cfg(test)]
#[path = "projectile_arrow_mine_tests.rs"]
mod mine_tests;

#[cfg(test)]
#[path = "projectile_arrow_block_sound_tests.rs"]
mod block_sound_tests;
