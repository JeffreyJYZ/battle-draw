//! The conceal pass, the bundle's `conceal` system (`c3e6031.pretty.js:5957-6005`).
//!
//! Runs after formation and before perception, so this tick's `unseen` is what
//! acquisition reads. For every alive unit it starts from the persistent
//! `hidden`, lowers it under steam, water ice, water stealth, a Cheetah's stalk
//! and a Necromancer's lurk, and writes `unseen` plus `unseenBySeers` (the same
//! before the lurk floor, so a Mage that declares `seesLurkers` still sees a
//! lurker). A radius is a *concealment* radius: a searcher beyond it does not
//! notice the body ([`super::combat::nearest_enemy`]).
//!
//! `hidden` itself is written only by the perch pass ([`super::stance`]) and its
//! releases; this pass reads it and leaves it alone, exactly as the bundle does.

use super::defs::UNIT_DEFS;
use super::defs_flags::{aquatic_for, lurk_for, stalk_for, water_stealth_for};
use super::state;
use super::terrain::TerrainKind;
use super::terrain_mask::WET_LEVEL;
use super::world::World;
use crate::sim::fmath::Det;

/// Extracted `50` (`:5971`): steam hides a body from anything past this.
pub const STEAM_HIDDEN: f32 = 50.0;
/// Extracted `0.001` (`:5976`): an aquatic body on frozen water is all but gone.
pub const FROZEN_HIDDEN: f32 = 0.001;
/// Extracted `25` (`:5995`): a stalking body behind a wall it cannot see past.
pub const STALK_WALL_MIN: f32 = 25.0;
/// Extracted `0.35` (`:5970`): the steam opacity that conceals.
pub const STEAM_THRESHOLD: f32 = 0.35;
/// Extracted `-0.25` (`:5991`): the dot below which the target faces away.
pub const FACING_AWAY: f32 = -0.25;

/// Extracted `wetAt(u, i)` (`:12250-12256`): the body is on the ground and the
/// water under it is at least [`WET_LEVEL`] deep, read under an aquatic body.
fn wet_at(w: &World, i: usize) -> bool {
    let u = &w.units[i];
    if w.water.cells() == 0 || u.z > 0.0 || u.stance.climb != 0.0 {
        return false;
    }
    let depth = if aquatic_for(&UNIT_DEFS[u.def].name) {
        w.depth_under(u.pos)
    } else {
        w.depth_at(u.pos)
    };
    depth >= WET_LEVEL
}

/// The target slot still holds the body it was acquired from (`:5986`).
fn current_target(w: &World, i: usize) -> Option<usize> {
    let n = w.units[i].target?;
    let t = w.units.get(n)?;
    (t.alive && t.generation == w.units[i].conceal.target_gen).then_some(n)
}

/// One conceal tick: step the steam field, then recompute every alive body.
pub fn pass(w: &mut World, dt: f32) {
    if w.steam.count() > 0 {
        w.steam.step(dt, w.time);
    }
    let has_steam = w.steam.count() > 0;
    let has_water = w.water.cells() > 0;
    let time = w.time;
    for i in 0..w.units.len() {
        let u = w.units[i];
        if !u.alive {
            continue;
        }
        let def = &UNIT_DEFS[u.def];
        let mut r = u.conceal.hidden;
        if has_steam && w.steam.at(u.pos.x, u.pos.y, time) > STEAM_THRESHOLD {
            r = if r > 0.0 {
                r.min(STEAM_HIDDEN)
            } else {
                STEAM_HIDDEN
            };
        }
        if has_water {
            if aquatic_for(&def.name) && w.ice.frozen_at(u.pos, &w.water) {
                r = FROZEN_HIDDEN;
            }
            if let Some(ws) = water_stealth_for(&def.name)
                && wet_at(w, i)
            {
                r = if r > 0.0 { r.min(ws) } else { ws };
            }
        }
        if let Some(stalk) = stalk_for(&def.name)
            && u.state == state::ALERT
        {
            let e = stalk_radius(w, i, stalk);
            r = if r > 0.0 { r.min(e) } else { e };
        }
        let by_seers = r;
        if let Some(lurk) = lurk_for(&def.name) {
            r = if r > 0.0 { r.min(lurk) } else { lurk };
        }
        w.units[i].conceal.unseen = r;
        w.units[i].conceal.unseen_by_seers = by_seers;
    }
}

/// Extracted stalk block (`:5983-5997`): halve when the target faces away, and
/// floor at 25 when a wall blocks the stalker's view of it.
fn stalk_radius(w: &World, i: usize, stalk: f32) -> f32 {
    let mut e = stalk;
    if let Some(n) = current_target(w, i) {
        let a = w.units[i].pos;
        let b = w.units[n].pos;
        let dx = a.x - b.x;
        let dy = a.y - b.y;
        let len = dx.det_hypot(dy).max(0.001);
        let dot = (dx * w.units[n].facing.det_cos() + dy * w.units[n].facing.det_sin()) / len;
        if dot <= FACING_AWAY {
            e *= 0.5;
        }
        let wall = w.terrains.iter().any(|t| t.kind == TerrainKind::Wall);
        if wall && !super::giant_attack::line_clear(w, b, a) {
            e = e.min(STALK_WALL_MIN);
        }
    }
    e
}

#[cfg(test)]
#[path = "conceal_acquire_tests.rs"]
mod acquire_tests;
#[cfg(test)]
#[path = "conceal_test_util.rs"]
mod test_util;
#[cfg(test)]
#[path = "conceal_tests.rs"]
mod tests;
