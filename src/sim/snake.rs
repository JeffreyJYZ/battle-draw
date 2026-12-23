//! The Snake's own body state, brain, carry and hooks
//! (`c3e6031.pretty.js:20775-21053`, `:21054-21062`).
//!
//! The trail itself lives in [`super::snake_body`]/[`super::snake_bodies`];
//! this module keeps the per-unit lock slice and dispatches the extracted
//! pieces. `subState` `1` is the constrict (`A`), `subState`/`timer`/`target`/
//! `cooldown`/`hurled` stay on the shared [`super::unit::Unit`] fields.
//!
//! Recorded divergences: `u.pz` has no field, so the carry writes one `z`;
//! `u.mass` is a definition property here, so the swallow's mass gain is not
//! applied; `c.B`'s perch redirect and `c.r`'s perch clear resolve to the plain
//! body because trees are terrain; `r.h`'s nav branch has no nav grid.

use super::defs::UNIT_DEFS;
use super::world::World;

#[path = "snake_bite.rs"]
mod bite_impl;
#[path = "snake_brain.rs"]
mod brain_impl;
#[path = "snake_carry.rs"]
mod carry_impl;
#[path = "snake_helpers.rs"]
mod helpers;
#[path = "snake_hooks.rs"]
mod hooks_impl;

pub(crate) use helpers::{
    clear_perch, is_current, move_raw, release, run_speed, second_chance, set_state, set_target,
    size_ratio, take_target, walk, weave,
};
pub use hooks_impl::{face_stroke, init, on_damaged, on_death};

/// Extracted `A = 1` (`:20771`): the constrict sub-state.
pub const SUB_CONSTRICT: u8 = 1;
/// Extracted `S = 8e-4` (`:20772`): radius gained per victim max HP.
pub(super) const RADIUS_GROWTH: f32 = 8e-4;
/// Extracted `r.h = 46` (`:10869`): the hard radius cap.
pub(super) const MAX_RADIUS: f32 = 46.0;
/// Extracted `l <= 12` (`:20909`): the bite/constrict arm.
pub(super) const CONTACT_REACH: f32 = 12.0;
/// Extracted `u.z[e] = 7` (`:21007`) while carried.
pub(super) const CARRY_Z: f32 = 7.0;

/// The Snake's lock slice (`link`, `linkGen`, `linkAt`, `aimY`, `lastVictim`,
/// `aimX`) plus the role colour the dead FIFO records.
#[derive(Clone, Copy, Debug)]
pub struct Snake {
    /// `link[i]`: the constricted body, -1 when none.
    pub link: i32,
    /// `linkGen[i]`: that body's generation when seized.
    pub link_gen: u32,
    /// `linkAt[i]`: when it was seized.
    pub link_at: f32,
    /// `aimY[i]`: the victim's radius to restore on release.
    pub aim_y: f32,
    /// `lastVictim[i]`: the body that last hurt this Snake, -1 when none.
    pub last_victim: i32,
    /// `aimX[i]`: that body's generation.
    pub aim_gen: u32,
    /// `role[i]`: always 0 for a Snake, recorded for the dead snapshot.
    pub role: u8,
}

impl Default for Snake {
    fn default() -> Self {
        Self {
            link: -1,
            link_gen: 0,
            link_at: 0.0,
            aim_y: 0.0,
            last_victim: -1,
            aim_gen: 0,
            role: 0,
        }
    }
}

pub(super) fn is_snake(w: &World, i: usize) -> bool {
    UNIT_DEFS[w.units[i].def].name == "Snake"
}

/// The Snake's whole brain (`:20873-21053`), dispatched at the bundle's brain
/// point. It owns the body's state, goal, facing and bite.
pub fn brain(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    if is_snake(w, i) {
        brain_impl::run(w, i, target, dt);
    }
}

/// The carry hook (`:20982-21036`), run before the stun gate each tick.
pub fn carry(w: &mut World, i: usize) {
    if is_snake(w, i) {
        carry_impl::run(w, i);
    }
}

#[cfg(test)]
#[path = "snake_body_tests.rs"]
mod body_tests;
#[cfg(test)]
#[path = "snake_brain_tests.rs"]
mod brain_tests;
#[cfg(test)]
#[path = "snake_carry_tests.rs"]
mod carry_tests;
#[cfg(test)]
#[path = "snake_hook_tests.rs"]
mod hook_tests;
#[cfg(test)]
#[path = "snake_registry_tests.rs"]
mod registry_tests;
