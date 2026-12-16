//! Barrel and mine blasts: the extracted props that explode on contact.
//!
//! Split from `terrain_hazards.rs` so the continuous passes (solids, fluids) and
//! the discrete explosions stay separate.

use super::explosion::{self, Blast};
use super::motion;
use super::specials;
use super::specials_apply;
use super::terrain::{TerrainKind, mine_state};
use super::world::World;
use crate::audio::Sfx;

#[cfg(test)]
#[path = "barrel_fuse_tests.rs"]
mod barrel_fuse_tests;
#[path = "barrel_state.rs"]
mod barrel_state;
#[cfg(test)]
#[path = "mine_chain_tests.rs"]
mod mine_chain_tests;
#[cfg(test)]
#[path = "mine_fuse_tests.rs"]
mod mine_fuse_tests;
#[cfg(test)]
#[path = "mine_test_util.rs"]
mod mine_test_util;

/// The barrel terrain pass (`c3:18086-18263`, bounded 2026-12-16 fuse slice):
/// tick armed fuses and detonate only the expired ones, then let a grounded
/// body arm a touched barrel. Touch no longer detonates on the same tick; the
/// 8 px reach and the 70 px chain are preserved.
pub fn apply_barrels(w: &mut World) {
    barrel_state::prune(w);
    for pos in barrel_state::tick_fuses(w) {
        if let Some(ti) = w
            .terrains
            .iter()
            .position(|t| t.kind == TerrainKind::Barrel && t.pos == pos)
        {
            w.terrains.remove(ti);
        }
        barrel_state::forget(w, pos);
        // Keep the 70 px chain, but through the table: neighbours arm with the
        // same fixed fuse and blast on their own expiry, not in this pass.
        barrel_state::chain_arm(w, pos, specials::BARREL_BLAST_RADIUS);
        // The extracted barrel blast: radius 70, damage 110, 0.2 falloff
        // floor (`c3e6031.pretty.js:11137`, `18086-18095`).
        specials_apply::barrel_death(w, pos);
    }
    for ti in 0..w.terrains.len() {
        if w.terrains[ti].kind != TerrainKind::Barrel {
            continue;
        }
        let c = w.terrains[ti].pos;
        let trigger = w
            .units
            .iter()
            .any(|u| u.alive && !u.airborne() && w.terrains[ti].contains_inflated(u.pos, 8.0));
        if trigger {
            barrel_state::arm(w, c);
        }
    }
}

/// One mine's `Q` call (`c3:20065`, descriptor `:20041-20052`, owner `-1`).
fn detonate(w: &mut World, pos: crate::types::Vec2) {
    let b = Blast {
        radius: specials::MINE_BLAST_RADIUS,
        min_falloff: specials::MINE_MIN_FALLOFF,
        damage: specials::MINE_BLAST_DAMAGE,
        push: specials::MINE_PUSH,
        stun: specials::MINE_STUN,
        noise_radius: specials::MINE_NOISE_RADIUS,
        toss_up: specials::MINE_TOSS_UP,
        toss_speed: specials::MINE_TOSS_SPEED,
        toss_from: specials::MINE_TOSS_FROM,
        hat_chance: specials::MINE_HAT_CHANCE,
        plasma: false,
        owner: -1,
    };
    explosion::explode(w, pos, &b);
}

/// The unarmed mine centres in terrain order, built once per pass. It is the
/// same set `mine_state::nearest_unarmed` walks, but the 2026-12-16 barrel fuse
/// keeps a saturated field's bodies alive across the first ticks; rescanning
/// every terrain and the fuse table once per body was the gate stall.
fn unarmed_mines(w: &World) -> Vec<crate::types::Vec2> {
    w.terrains
        .iter()
        .filter(|t| t.kind == TerrainKind::Mines && mine_state::fuse(w, t.pos).is_none())
        .map(|t| t.pos)
        .collect()
}

/// `mine_state::nearest_unarmed`'s tie rule over the precomputed set: the
/// closest centre within `reach`, last one winning an exact tie.
fn nearest_from_list(
    from: crate::types::Vec2,
    reach: f32,
    list: &[crate::types::Vec2],
) -> Option<crate::types::Vec2> {
    let mut best: Option<crate::types::Vec2> = None;
    let mut best_d2 = reach * reach;
    for &p in list {
        let dx = p.x - from.x;
        let dy = p.y - from.y;
        let d2 = dx * dx + dy * dy;
        if d2 <= best_d2 {
            best_d2 = d2;
            best = Some(p);
        }
    }
    best
}

/// The mine pass `M` (`c3:20056-20087`): first run armed fuses and detonate the
/// expired ones, then let each eligible body arm its nearest unarmed mine.
/// Contact no longer detonates on that same tick: the bundle arms with `m = 0.4`
/// and emits `MineArm` (`:20080-20087`).
pub fn apply_mines(w: &mut World) {
    mine_state::prune(w);
    for pos in mine_state::tick_fuses(w) {
        if let Some(ti) = w
            .terrains
            .iter()
            .position(|t| t.kind == TerrainKind::Mines && t.pos == pos)
        {
            w.terrains.remove(ti);
        }
        mine_state::forget(w, pos);
        detonate(w, pos);
    }
    let mut unarmed = unarmed_mines(w);
    for k in 0..w.units.len() {
        let (alive, hp, z, vz, leaping, climb, prop, mass, radius, pos) = {
            let u = &w.units[k];
            (
                u.alive,
                u.hp,
                u.z,
                u.vz,
                u.slime.leaping,
                u.stance.climb,
                u.is_prop(),
                motion::motion_for(u.def).mass,
                u.radius,
                u.pos,
            )
        };
        // The body gate (`c3:20067-20079`): dead, airborne, climbing, leaping,
        // a prop or too light cannot press a plate. The bundle's `d.b` case
        // (`:20076`) has no port state, so it is not approximated here.
        if !alive
            || hp <= 0.0
            || z > 0.0
            || vz > 0.0
            || leaping
            || climb > 0.0
            || prop
            || mass < specials::MINE_MASS_GATE
        {
            continue;
        }
        if let Some(mp) = nearest_from_list(pos, radius + specials::MINE_ARM_PAD, &unarmed) {
            mine_state::arm(w, mp, specials::MINE_ARM_FUSE);
            // A mine armed earlier in this pass is no longer unarmed for later
            // bodies, matching `nearest_unarmed`'s fuse check.
            if let Some(i) = unarmed.iter().position(|p| *p == mp) {
                unarmed.remove(i);
            }
            w.sounds.emit_at(Sfx::MineArm, 1.0, mp.x, w.w);
        }
    }
}

/// A shot or arrow that punctures a Barrel (`onPunctured`, `c3:18235-18244`)
/// arms the same fixed 3.5 s fuse as touch instead of detonating on impact.
/// The bundle's exact shot arm (`time + (penetrating ? 4.5 : 9)` gated at 60 %
/// for shots, `:18239-18241`) needs projectile penetration and armour-at-impact
/// state this port has no counterpart for, so it stays deferred (row 58).
pub fn apply_barrel_shot(w: &mut World, seed: usize) {
    if seed >= w.terrains.len() || w.terrains[seed].kind != TerrainKind::Barrel {
        return;
    }
    barrel_state::arm(w, w.terrains[seed].pos);
}
