//! Cheetah brain, pounce/leap/carry, dynamic `holdsNerve` and `onDamaged`.
//!
//! Extracted from the Cheetah definition and helpers
//! (`c3e6031.pretty.js:23186-23448`): `init` `:23186-23192`, `brain`
//! `:23193-23333`, `carry` `:23334-23348`, `holdsNerve` `:23349-23352`,
//! `onDamaged` `:23353-23356`; helpers `O` `:23358-23367`, `_` `:23368-23410`,
//! `T` `:23412-23437`, `R` `:23438-23440`, `L` `:23441-23448`.
//!
//! The bundle keeps the Cheetah's `subState`/`timer` in the shared per-unit
//! arrays. This port keeps them in [`Cheetah`] on the unit instead: `Unit::timer`
//! is rewritten by `state::entry_timer` on every combat state change, which
//! would cancel the pounce and the bite hold, exactly as it would for the
//! Giant and the Dragon. `Unit::sub_state` stays the colony/combat machine's.
//!
//! `A = 1` (charge/pounce), `S = 3` (cooldown/retreat), `M = 4` (leap/carry),
//! `x = 380` (`maxSpeed`) and `k = 150` (retreat speed) are module 628's own
//! constants (`:23108-23112`); `j = 0.3` is the carry whiff damping (`:23411`).

use super::state;
use super::world::{Unit, UnitKind, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

#[path = "cheetah_brain.rs"]
mod brain_impl;
#[path = "cheetah_charge.rs"]
mod charge_impl;
#[path = "cheetah_contact.rs"]
mod contact_impl;
#[path = "cheetah_move.rs"]
mod move_impl;

pub use contact_impl::{contact, undead_drain};
pub(crate) use move_impl::{max_speed, run_speed, seek, steer_to, victim, walk_speed};

/// Extracted sub-states: none, charge/pounce `A`, held bite `2`, cooldown `S`,
/// leap/carry `M` (`:23110-23112`, `:23211-23235`).
pub const SUB_NONE: u8 = 0;
pub const SUB_CHARGE: u8 = 1;
pub const SUB_BITE: u8 = 2;
pub const SUB_COOLDOWN: u8 = 3;
pub const SUB_LEAP: u8 = 4;

/// Extracted `k` (`:23109`): the retreat speed in the cooldown sub-state.
pub const RETREAT_SPEED: f32 = 150.0;
/// Extracted `x` (`:23108`): the module's `maxSpeed`, equal to the def's own.
pub const MAX_SPEED: f32 = 380.0;
/// Extracted `j` (`:23411`): velocity kept when a leap lands on nothing.
pub const CARRY_DAMP: f32 = 0.3;
/// Extracted `onDamaged` threshold (`:23355`): `0.3 * maxHp`.
pub const ABORT_DAMAGE: f32 = 0.3;

/// Extracted per-unit Cheetah state: its slice of `subState`/`timer`, the
/// current victim and its generation, the leap aim coin, and the leap marker.
#[derive(Clone, Copy, Debug)]
pub struct Cheetah {
    /// One of the `SUB_*` values.
    pub sub_state: u8,
    /// The sub-state's deadline, the extracted `u.timer[i]`.
    pub timer: f32,
    /// Extracted `lastVictim[i]`: the index a pounce or bite is committed to.
    pub last_victim: i32,
    /// Extracted `aimX[i]` (`:23302`): the victim's `gen` when it was picked.
    pub aim_x: u32,
    /// Extracted `aimY[i]` (`:23303`): `1` when the pounce may leap (`rng < 0.35`).
    pub aim_y: u8,
    /// Extracted `leaping[i]`: set by the leap, cleared on landing.
    pub leaping: bool,
    /// Extracted `hopStart[i]` (`:23400`): when the leap began.
    pub hop_start: f32,
}

impl Default for Cheetah {
    fn default() -> Self {
        // `init` (`:23186-23192`): subState 0, timer 0, lastVictim -1.
        Self {
            sub_state: SUB_NONE,
            timer: 0.0,
            last_victim: -1,
            aim_x: 0,
            aim_y: 0,
            leaping: false,
            hop_start: 0.0,
        }
    }
}

/// Extracted `holdsNerve(t, i)` (`:23349-23352`): a Cheetah in the pounce, the
/// bite hold or the leap keeps its nerve, so a morale break waits for it.
pub fn holds_nerve(u: &Unit) -> bool {
    matches!(u.cheetah.sub_state, SUB_CHARGE | SUB_BITE | SUB_LEAP)
}

/// Extracted `onDamaged` (`:23353-23356`): a Cheetah held in the bite
/// (`subState === 2`) that takes at least `0.3 * maxHp` in one blow drops the
/// hold through `L`.
pub fn on_damaged(w: &mut World, i: usize, damage: f32) {
    if w.units[i].cheetah.sub_state != SUB_BITE || damage < ABORT_DAMAGE * w.units[i].max_hp {
        return;
    }
    reset(w, i);
}

/// Extracted `L` (`:23441-23448`): leave a leap, enter the cooldown/retreat for
/// `2.5` s, forget the victim and go `Idle`.
pub(crate) fn reset(w: &mut World, i: usize) {
    if w.units[i].cheetah.sub_state == SUB_LEAP {
        w.units[i].cheetah.leaping = false;
    }
    w.units[i].cheetah.sub_state = SUB_COOLDOWN;
    w.units[i].cheetah.timer = w.time + 2.5;
    w.units[i].cheetah.last_victim = -1;
    set_state(w, i, state::IDLE);
}

/// The bundle's `_t.b` (`:11554-11556`): set the state, reset `stateTime` on a
/// change, never touch the timer.
pub(crate) fn set_state(w: &mut World, i: usize, s: u8) {
    if w.units[i].state != s {
        w.units[i].state = s;
        w.units[i].state_time = 0.0;
    }
}

/// The Cheetah's carry hook, called every tick before the stun gate and the
/// brain (`c3e6031.pretty.js:6166-6168`). A leap that reaches its timer lands:
/// a victim inside `radius + radius + 10` takes the contact blow, otherwise the
/// body keeps 30% of its speed, puffs Dust and drops to the cooldown.
pub fn carry(w: &mut World, i: usize) {
    if w.units[i].kind != UnitKind::Cheetah
        || w.units[i].cheetah.sub_state != SUB_LEAP
        || w.time < w.units[i].cheetah.timer
    {
        return;
    }
    w.units[i].cheetah.leaping = false;
    let e = victim(w, i);
    let (nx, ny, d) = match e {
        Some(e) => {
            let dx = w.units[e].pos.x - w.units[i].pos.x;
            let dy = w.units[e].pos.y - w.units[i].pos.y;
            let d = dx.det_hypot(dy).max(0.001);
            (dx / d, dy / d, d)
        }
        None => (0.0, 0.0, 0.001),
    };
    if let Some(e) = e
        && d <= w.units[i].radius + w.units[e].radius + 10.0
    {
        contact(w, i, e, nx, ny, true);
        return;
    }
    w.units[i].vel.x *= CARRY_DAMP;
    w.units[i].vel.y *= CARRY_DAMP;
    let (x, y, h) = (w.units[i].pos.x, w.units[i].pos.y, w.units[i].facing);
    w.dust.add(x, y, h, 0.8, super::dust::DustKind::Dust);
    reset(w, i);
}

/// Extracted brain stun return (`:23200-23206`), run after `step` has already
/// decremented `stun` and stopped the body: a stun past `0.3` s aborts a pounce
/// or a bite through `L`.
pub fn stunned(w: &mut World, i: usize) {
    if w.units[i].stun > 0.3 && matches!(w.units[i].cheetah.sub_state, SUB_CHARGE | SUB_BITE) {
        reset(w, i);
    }
}

/// The Cheetah's whole brain (`:23193-23333`), dispatched from `step::step` at
/// the bundle's brain point.
pub fn brain(w: &mut World, i: usize, target: Option<usize>, goal: Option<Vec2>, dt: f32) {
    brain_impl::run(w, i, target, goal, dt);
}

#[cfg(test)]
#[path = "cheetah_hook_tests.rs"]
mod hook_tests;
#[cfg(test)]
#[path = "cheetah_tests.rs"]
mod tests;
