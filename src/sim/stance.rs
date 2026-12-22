//! Stance: the body's physical situation, resolved from the sim's own state.
//!
//! Three extracted per-unit ramps live here. Each one is read straight by the unit shader, so
//! each drives a silhouette the renderer can branch on:
//!
//! - `u.prone[i]`, the Sniper gone to ground (assignment `c3e6031.pretty.js:20644`, the
//!   `proneWant` decision `:20705-20724`). The shader draws `smoothstep(0.0, 1.0, pose.w)` of it
//!   and mixes in `PRONE_BODY_C` / `PRONE_HEAD` / `PRONE_FEET` (`:22213`).
//! - `u.perch[i]` / `u.climb[i]`, the tree a climbing unit holds and how far up it is (assignment
//!   `:20690` for the Sniper, `:17418` for the Ape, climb ramp `:20593` / `:17876`). `ct()`
//!   publishes `more.y = 6 + climb` (`:17943`), which the shader reads as the hang
//!   (`more.y` 6..7, `APE_HANG_GRIP`, `:22213`).
//! - `u.attack[i]`, the attack pose, 1 at the strike falling to 0 over the unit's own
//!   `look.attack.time` (`:6159-6163`). The shader's zombie-jaw and snake-gape branches read it as
//!   `pose.y`.
//!
//! Split from [`super::pose`] so the state ramps and the id mapping stay separate files, and from
//! the two passes so no file carries another's constants.

use super::defs::UNIT_DEFS;
use super::terrain::TerrainKind;
use super::world::World;
use crate::sim::fmath::Det;

#[path = "stance_perch.rs"]
mod perch;
#[path = "stance_prone.rs"]
mod prone;

/// The extracted per-unit stance state. Kept as one field on [`super::unit::Unit`] rather than five
/// loose ones, so the entity stays under the repo's file cap.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stance {
    /// Extracted `prone[i]`: 0 standing, 1 flat (`:20644`).
    pub prone: f32,
    /// Extracted `proneWant[i]`: the unit has decided to lie down (`:20515`).
    pub prone_want: bool,
    /// Extracted `perch[i]`, the tree taken, stored as `index + 1` as the bundle does, 0 none
    /// (`:20690`).
    pub perch: u32,
    /// Extracted `climb[i]`: 0 on the ground, 1 up in the canopy (`:17876`).
    pub climb: f32,
    /// Extracted `attack[i]`: 1 at the strike, falling to 0 (`:6159`).
    pub attack: f32,
    /// Seconds this body has stood ready with nothing to do, the extracted scan-and-roll pair
    /// (`:20650-20653`, `:20715`) kept as its dwell.
    pub settle: f32,
}

/// A body slower than this has no movement goal this tick, px/s. The bundle's own test is
/// `0 === u.goalX[i] && 0 === u.goalY[i]`; a body still creeping from deceleration would otherwise
/// read as moving for another few ticks.
pub(super) const STILL_EPS: f32 = 1.0;

/// Extracted `look.attack.time`, the seconds the attack pose takes to fall from 1 to 0
/// (`c3e6031.pretty.js:6159-6163` reads it, each def declares it).
///
/// The Zombie 0.3 (`:15284`), Snake 0.3 (`:20843`) and Giant 0.6
/// (`docs/research/data/unit_giant.js:67`) are pinned here: they are the ones whose
/// silhouette moves through the pose, so their timing is what the mapping reads. Every other unit
/// declares its own value, and the default below is what the other branches see anyway.
pub fn attack_time(def: usize) -> f32 {
    match UNIT_DEFS.get(def).map(|d| d.name.as_str()) {
        Some("Zombie") => 0.3,
        Some("Snake") => 0.3,
        // `look.attack.time = 0.6` (`docs/research/data/unit_giant.js:67`): the Giant's
        // smash pose lasts twice the default, and its shader reads all of it.
        Some("Giant") => 0.6,
        _ => 0.3,
    }
}

/// Advance every stance ramp for one unit this tick. `target` is the unit's current target; every
/// gate below reads its distance, never a stale one.
pub fn tick(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    decay_attack(w, i, dt);
    perch::tick(w, i, target, dt);
    if prone::applies(w, i) {
        prone::tick(w, i, target, dt);
    }
}

/// Extracted attack-pose decay (`c3e6031.pretty.js:6159-6163`):
/// `attack = max(0, attack - dt / look.attack.time)`.
fn decay_attack(w: &mut World, i: usize, dt: f32) {
    let u = &mut w.units[i];
    if u.stance.attack > 0.0 {
        u.stance.attack = (u.stance.attack - dt / attack_time(u.def)).max(0.0);
    }
}

/// Distance to a unit's target, or infinity with none (`c3e6031.pretty.js:20701`).
pub(super) fn target_distance(w: &World, i: usize, target: Option<usize>) -> f32 {
    target.map_or(f32::INFINITY, |t| {
        let a = w.units[i].pos;
        let b = w.units[t].pos;
        (b.x - a.x).det_hypot(b.y - a.y)
    })
}

/// A body with no movement goal this tick (`:20704`, `0 !== goalX || 0 !== goalY` inverted).
pub(super) fn is_still(u: &super::unit::Unit) -> bool {
    u.vel.x.det_hypot(u.vel.y) <= STILL_EPS
}

/// True when a water patch covers this body (`:20717`, `water.wetAt`).
pub(super) fn in_water(w: &World, i: usize) -> bool {
    let p = w.units[i].pos;
    w.terrains
        .iter()
        .any(|t| t.kind == TerrainKind::Water && t.contains(p))
}

/// Port of module 376's `f(i, t)` (`c3e6031.pretty.js:10799-10806`), in 0..1.
///
/// The bundle draws `rng.next()` for its arming rolls and for the per-unit scan gate. A pure hash
/// of (id, tick) replaces it so a cosmetic decision cannot perturb the shared rng stream: the same
/// seed still replays bit for bit.
pub(super) fn hash01(i: usize, t: u64) -> f32 {
    let mut e =
        (i as u32).wrapping_add(1).wrapping_mul(374_761_393) ^ (t as u32).wrapping_mul(668_265_263);
    e = (e ^ (e >> 13)).wrapping_mul(1_274_126_177);
    e ^= e >> 16;
    e as f32 / 4_294_967_296.0
}

#[cfg(test)]
#[path = "stance_tests_fixtures.rs"]
#[allow(dead_code)] // shared fixtures: each includer uses only its subset
mod stance_tests_fixtures;

#[cfg(test)]
#[path = "stance_tests_live.rs"]
mod live_tests;
#[cfg(test)]
#[path = "stance_tests.rs"]
mod tests;
