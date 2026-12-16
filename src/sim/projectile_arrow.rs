//! The Archer's `ft` travel path (`c3:3822-3915`), split from
//! `projectile_step.rs` so each path stays under the repo's per-file cap.
//!
//! The arrow moves and ages first; it only resolves on the tick its life runs
//! out, against a body within 5 px of the *final point*, never a body merely
//! crossed mid-flight (`:3831-3854`). The perch redirect, eye-shot blind,
//! stuck-arrow decal and oil ignition arms are named below where this port has
//! no counterpart state.

use super::blasts;
use super::damage;
use super::defs::UNIT_DEFS;
use super::explosion;
use super::kill_log::CAUSE_BLOW;
use super::projectile_hit::at_point;
use super::projectile_owner::owner_of;
use super::terrain::TerrainKind;
use super::world::World;
use crate::sim::fmath::Det;
use crate::types::Vec2;

pub(super) const EYE_SHOT_BONUS: f32 = 60.0;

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
        explosion::knockback(w, j, dir, 45.0 * blocked, 0.1 * blocked); // c3:3896
        w.sounds.emit_source(
            if blocked < 0.5 {
                crate::audio::Sfx::Ricochet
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
        // No stuck-arrow decal or oil field in this port (`c3:3907-3913`);
        // the landing sound is the surviving arm.
        w.sounds.emit_source(
            crate::audio::Sfx::ArrowHit,
            0.5,
            at.x,
            w.w,
            crate::audio::Who::NONE,
        );
    }
    w.projectiles[i].alive = false; // c3:3915
}

fn prop_at(w: &World, at: Vec2) -> Option<usize> {
    w.terrains
        .iter()
        .position(|t| matches!(t.kind, TerrainKind::Barrel | TerrainKind::Tree) && t.contains(at))
}
