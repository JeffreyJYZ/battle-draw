//! The Alligator's own hooks and shared brain (`c3e6031.pretty.js:2094-2367`).
//!
//! Extracted pieces: `init` `:2167-2169`, `onDamaged` `:2170-2184`, the shared
//! brain `A` `:2219-2359` with helpers `S`/`O`/`M`/`E`/`_` `:2360-2369`, and the
//! jaw `carry` `:2186-2217` called at `:6166-6168`.
//!
//! This port keeps the Alligator's jaw slice in [`Alligator`]: the bundle's
//! `jaws`, `jawsGen`, `jawsUntil`, `lastVictim` and `aimX` (a generation) arrays.
//! `subState` and `timer` stay on the shared [`super::unit::Unit`] fields, like
//! the Boar's, because the brain is dispatched before the generic state write.
//! `target`/`targetGen` are the shared target slot and [`super::conceal_state`].
//!
//! Not ported, and why each is a no-op or unreachable here:
//! - `u.pz` (previous z) has no field: this port keeps one z and the shader
//!   interpolates nothing.
//! - `h.c`'s nav branch needs a wall/mine nav grid this port lacks, so the goal
//!   is the bundle's own direct branch.
//! - `r.B`'s perch stand-in: trees are terrain here, never unit bodies, so a
//!   bitten target resolves to itself.
//! - the ZombieAlligator variant shares `A` in the bundle through a spread of
//!   the Alligator def (`:5772-5776`); this port has no such brush, so `E`'s
//!   same-brain test is the plain Alligator name.

use super::world::World;

#[path = "alligator_consts.rs"]
mod consts;
pub use consts::*;

#[path = "alligator_helpers.rs"]
mod helpers;
use helpers::is_gator;
pub(crate) use helpers::untossable;

#[path = "alligator_bite.rs"]
mod bite_impl;
#[path = "alligator_brain.rs"]
mod brain_impl;
#[path = "alligator_carry.rs"]
mod carry_impl;
#[path = "alligator_damage.rs"]
mod damage_impl;

use bite_impl::bite;
pub use damage_impl::on_damaged;

/// The Alligator's jaw and victim-lock slice (`:2094-2218`, `:2344-2369`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Alligator {
    /// `jaws[i]`: the held victim's index plus one, 0 when no jaw is closed.
    pub jaws: i32,
    /// `jawsGen[i]`: the victim's generation when grabbed.
    pub jaws_gen: u32,
    /// `jawsUntil[i]`: the hold's deadline.
    pub jaws_until: f32,
    /// `lastVictim[i]`: the locked victim, -1 when none.
    pub last_victim: i32,
    /// `aimX[i]`: the locked victim's generation.
    pub aim_gen: u32,
}

/// Extracted `init` (`:2167-2169`): one uniform angle draw per Alligator, in
/// spawn order, appended after every other brush's init so no stream moves.
pub fn init(w: &mut World, i: usize) {
    if !is_gator(w, i) {
        return;
    }
    w.units[i].wander = w.rng.next_f32() * std::f32::consts::TAU;
}

/// The shared brain `A`, dispatched from [`super::step::step`] at the bundle's
/// brain point. It owns state, movement and the bite for an Alligator.
pub fn brain(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    if is_gator(w, i) {
        brain_impl::run(w, i, target, dt);
    }
}
/// The carry hook (`:2186-2217`), run before the stun gate each tick.
pub fn carry(w: &mut World, i: usize) {
    if is_gator(w, i) {
        carry_impl::run(w, i);
    }
}

#[cfg(test)]
#[path = "alligator_carry_tests.rs"]
mod carry_tests;
#[cfg(test)]
#[path = "alligator_hook_tests.rs"]
mod hook_tests;
#[cfg(test)]
#[path = "alligator_tests.rs"]
mod tests;
