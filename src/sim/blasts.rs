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
use crate::sim::fmath::Det;

#[cfg(test)]
#[path = "mine_chain_tests.rs"]
mod mine_chain_tests;
#[cfg(test)]
#[path = "mine_fuse_tests.rs"]
mod mine_fuse_tests;
#[cfg(test)]
#[path = "mine_test_util.rs"]
mod mine_test_util;

pub fn apply_barrels(w: &mut World) {
    let mut exploded: Vec<usize> = Vec::new();
    let mut changed = true;
    while changed {
        changed = false;
        for ti in 0..w.terrains.len() {
            if w.terrains[ti].kind != TerrainKind::Barrel || exploded.contains(&ti) {
                continue;
            }
            let c = w.terrains[ti].pos;
            let trigger = w
                .units
                .iter()
                .any(|u| u.alive && !u.airborne() && w.terrains[ti].contains_inflated(u.pos, 8.0));
            let chain = exploded.iter().any(|&ei| {
                let a = w.terrains[ei].pos;
                (c.x - a.x).det_powi(2) + (c.y - a.y).det_powi(2)
                    <= specials::BARREL_BLAST_RADIUS * specials::BARREL_BLAST_RADIUS
            });
            if trigger || chain {
                exploded.push(ti);
                // The extracted barrel blast: radius 70, damage 110, with the
                // 0.2 falloff floor (`c3e6031.pretty.js:11137`, `18086-18095`).
                specials_apply::barrel_death(w, c);
                changed = true;
            }
        }
    }
    let mut idxs = exploded;
    idxs.sort();
    idxs.reverse();
    for &ti in &idxs {
        w.terrains.remove(ti);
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
        if let Some(mp) = mine_state::nearest_unarmed(w, pos, radius + specials::MINE_ARM_PAD) {
            mine_state::arm(w, mp, specials::MINE_ARM_FUSE);
            w.sounds.emit_at(Sfx::MineArm, 1.0, mp.x, w.w);
        }
    }
}

pub fn apply_barrel_shot(w: &mut World, seed: usize) {
    if seed >= w.terrains.len() || w.terrains[seed].kind != TerrainKind::Barrel {
        return;
    }
    const R: f32 = specials::BARREL_BLAST_RADIUS;
    let mut exploded: Vec<usize> = vec![seed];
    specials_apply::barrel_death(w, w.terrains[seed].pos);
    let mut changed = true;
    while changed {
        changed = false;
        for ti in 0..w.terrains.len() {
            if w.terrains[ti].kind != TerrainKind::Barrel || exploded.contains(&ti) {
                continue;
            }
            let c = w.terrains[ti].pos;
            let chain = exploded.iter().any(|&ei| {
                let a = w.terrains[ei].pos;
                (c.x - a.x).det_powi(2) + (c.y - a.y).det_powi(2) <= R * R
            });
            if chain {
                exploded.push(ti);
                specials_apply::barrel_death(w, c);
                changed = true;
            }
        }
    }
    let mut idxs = exploded;
    idxs.sort();
    idxs.reverse();
    for &ti in &idxs {
        if ti < w.terrains.len() {
            w.terrains.remove(ti);
        }
    }
}
