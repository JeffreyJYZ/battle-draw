//! The Piranha's own brain and init (`c3e6031.pretty.js:5180-5435`), with its
//! two school helpers `Ye`/`Ke` and the shore clamp `Xe` (`:5437-5513`).
//!
//! `init` `:5251-5254`, `brain` `:5255-5434`. The brain replaces the generic
//! machine for a Piranha: it clears the goal itself, writes its own state and
//! drives movement and the bite, so [`super::step`] dispatches it at the
//! bundle's brain point and nothing after that line runs for it.
//!
//! This port keeps the Piranha's victim lock in [`Piranha`]: the bundle's
//! `lastVictim` and `aimX` (a generation). `timer` and `wander` stay on the
//! shared [`super::unit::Unit`] fields, like the Alligator's sub-state.

use super::defs::UNIT_DEFS;
use super::world::World;

#[path = "piranha_bite.rs"]
mod bite_impl;
#[path = "piranha_brain.rs"]
mod brain_impl;
#[path = "piranha_helpers.rs"]
mod helpers;
#[path = "piranha_stranded.rs"]
mod stranded_impl;

/// Extracted `Fe = 260` (`:5175`): the search radius, also the wounded-target
/// gate. A full-HP target is only picked up inside `170` (`:5325`).
pub const SEARCH_RADIUS: f32 = 260.0;
/// Extracted `De = new Int32Array(24)` (`:5178`): the shared query scratch, so
/// one scan reads at most 24 candidates.
pub const SCAN_CAP: usize = 24;
/// Extracted `Ge = 0.6` (`:5176`): the stranded hop timer scale.
pub const HOP_SCALE: f32 = 0.6;
/// Extracted full-HP target gate `170` (`:5325`).
pub const FULL_HP_RANGE: f32 = 170.0;
/// Extracted contact pad `radius[i] + radius[e] + 3` (`:5339`).
pub const ENGAGE_PAD: f32 = 3.0;

/// The Piranha's `lastVictim`/`aimX` slice (`:5301-5332`), plus its extracted
/// `heading` read by the stranded and no-target arms (`:5267`, `:5421-5422`).
#[derive(Clone, Copy, Debug)]
pub struct Piranha {
    /// `lastVictim[i]`, -1 when none.
    pub last_victim: i32,
    /// `aimX[i]`: the locked victim's generation.
    pub aim_gen: u32,
    /// `heading[i]`: the spawn heading. This brain reads it but never writes
    /// it, so it stays the angle the body was drawn at.
    pub heading: f32,
}

impl Default for Piranha {
    fn default() -> Self {
        Self {
            last_victim: -1,
            aim_gen: 0,
            heading: 0.0,
        }
    }
}

pub(super) fn is_piranha(w: &World, i: usize) -> bool {
    UNIT_DEFS[w.units[i].def].name == "Piranha"
}

/// Extracted `init` (`:5251-5254`): one wander angle per Piranha in spawn
/// order, and its victim lock cleared. Appended after every other brush's
/// draws, so no other stream moves.
pub fn init(w: &mut World, i: usize) {
    if !is_piranha(w, i) {
        return;
    }
    w.units[i].piranha.heading = w.units[i].facing;
    w.units[i].wander = w.rng.next_f32() * std::f32::consts::TAU;
    w.units[i].piranha.last_victim = -1;
}

/// The whole brain, dispatched from [`super::step::step`] at the brain point.
pub fn brain(w: &mut World, i: usize, _target: Option<usize>, dt: f32) {
    if is_piranha(w, i) {
        brain_impl::run(w, i, dt);
    }
}

/// The stun arm (`:5296-5297`) for the stun block that runs before the brain.
/// A wet Piranha keeps its heading and clears the hop timer; a dry one still
/// runs the stranded drain, because that arm returns before the stun test.
pub fn stunned(w: &mut World, i: usize, dt: f32) {
    if !is_piranha(w, i) {
        return;
    }
    // The bundle's airborne skip (`:6174-6176`) comes before the brain, so a
    // rising body runs neither the drain nor the stun arm.
    if w.units[i].z > 0.0 || w.units[i].vz > 0.0 {
        return;
    }
    if super::damage::wet(w, i) {
        w.units[i].timer = 0.0;
        w.units[i].facing = w.units[i].piranha.heading;
    } else {
        stranded_impl::run(w, i, dt);
    }
}

#[cfg(test)]
#[path = "piranha_hook_tests.rs"]
mod hook_tests;
#[cfg(test)]
#[path = "piranha_tests.rs"]
mod tests;
