//! The Ninja's own brain, carry hook and per-unit state
//! (`c3e6031.pretty.js:22786-23080`).
//!
//! The bundle keeps the Ninja's `subState`, `aimX`/`aimY`, `hopStart`,
//! `leaping`, `homeX`/`homeY` and `timer` in the shared per-unit arrays. This
//! port keeps them in [`Ninja`] on the unit instead: `Unit::timer` is rewritten
//! by `state::entry_timer` on every combat state change, and `Unit::aim`
//! belongs to the colony and the Dragon. `subState` is a bitfield: bit 1 smoke
//! used, bit 2 the dash corridor swept, bit 4 a shuriken thrown since landing.

use super::world::{Unit, UnitKind, World};
use crate::types::Vec2;

#[path = "ninja_blow.rs"]
mod blow;
#[path = "ninja_brain.rs"]
mod brain_impl;
#[path = "ninja_carry.rs"]
mod carry_impl;
#[path = "ninja_helpers.rs"]
mod helpers;
#[path = "ninja_shuriken.rs"]
mod shuriken_impl;

/// Extracted `A = 0.65` (`:22786`): the melee cooldown base.
pub const COOLDOWN: f32 = 0.65;
/// Extracted `S = 520` (`:22787`): the shuriken speed.
pub const SHURIKEN_SPEED: f32 = 520.0;
/// Extracted `M = 0.18` (`:22788`): the dash duration, and the divisor that
/// turns the corridor into a velocity.
pub const DASH_TIME: f32 = 0.18;
/// Extracted `E = 4` (`:22789`): the shuriken mark in `subState`.
pub const SHURIKEN_MARK: u8 = 4;
/// Bit 1 of `subState` (`:22927`, `:22933`): the smoke bomb has been used.
pub const SMOKE_USED: u8 = 1;
/// Bit 2 of `subState` (`:22847`, `:22849`): the dash corridor was swept.
pub const DASH_SWEPT: u8 = 2;

/// The shuriken's life, `228 / S` (`:23031`).
pub const SHURIKEN_LIFE: f32 = 228.0 / SHURIKEN_SPEED;
/// The shuriken's damage (`:23043`).
pub const SHURIKEN_DAMAGE: f32 = 6.0;
/// How long the smoke hop drives the flee goal (`:22950`).
pub const HOP_TIME: f32 = 1.6;
/// The smoke hop's health fraction (`:22928`).
pub const HOP_HP: f32 = 0.4;
/// The smoke hop's trigger distance (`:22930`).
pub const HOP_RANGE: f32 = 140.0;
/// Steam cloud radius and life of the smoke bomb (`:22935`).
pub const STEAM_RADIUS: f32 = 48.0;
pub const STEAM_LIFE: f32 = 3.5;
/// The six smoke puffs' count, size, ellipse and angle spread (`:22936-22945`).
pub const SMOKE_PUFFS: usize = 6;
pub const SMOKE_SIZE: f32 = 1.4;
/// The melee's aim tolerance (`:23068`).
pub const AIM_TOLERANCE: f32 = 0.7;

/// Extracted per-unit Ninja state: its `subState` bitfield, the two aim clocks,
/// the hop clock, the leap marker, the dash origin and the dash clock.
#[derive(Clone, Copy, Debug)]
pub struct Ninja {
    /// Bits [`SMOKE_USED`], [`DASH_SWEPT`] and [`SHURIKEN_MARK`].
    pub sub_state: u8,
    /// Extracted `aimX[i]`: the earliest time for the next dash.
    pub aim_x: f32,
    /// Extracted `aimY[i]`: the earliest time for the next shuriken fan.
    pub aim_y: f32,
    /// Extracted `hopStart[i]`: when the smoke bomb went off, `-inf` before it.
    pub hop_start: f32,
    /// Extracted `leaping[i]`: set by the dash, cleared on landing.
    pub leaping: bool,
    /// Extracted `homeX[i]`/`homeY[i]`: where the dash started.
    pub home_x: f32,
    pub home_y: f32,
    /// Extracted `timer[i]`: when the dash started.
    pub timer: f32,
}

impl Default for Ninja {
    fn default() -> Self {
        // `init` (`:22835-22842`) sets `hopStart = -Infinity` and zeroes the
        // rest; the aim clocks are overwritten at spawn, so 0 is their default.
        Self {
            sub_state: 0,
            aim_x: 0.0,
            aim_y: 0.0,
            hop_start: f32::NEG_INFINITY,
            leaping: false,
            home_x: 0.0,
            home_y: 0.0,
            timer: 0.0,
        }
    }
}

pub fn is_ninja(u: &Unit) -> bool {
    u.kind == UnitKind::Ninja
}

/// Extracted `O.init` (`:22835-22842`): the three spawn draws, in order, once
/// per Ninja in spawn order after every existing brush's draws.
pub fn init(w: &mut World, i: usize) {
    if !is_ninja(&w.units[i]) {
        return;
    }
    let time = w.time;
    let cd = w.rng.next_f32() * COOLDOWN;
    let aim_x = time + 1.0 * w.rng.next_f32();
    let aim_y = time + 0.4 * w.rng.next_f32();
    w.units[i].cooldown = cd;
    let n = &mut w.units[i].ninja;
    n.aim_x = aim_x;
    n.aim_y = aim_y;
    n.hop_start = f32::NEG_INFINITY;
    n.sub_state = 0;
}

/// The extract's `carry` hook: runs every tick before the stun gate and the
/// brain (`c3e6031.pretty.js:6166-6168`).
pub fn carry(w: &mut World, i: usize) {
    if is_ninja(&w.units[i]) {
        carry_impl::run(w, i);
    }
}

/// Extracted `O.brain` (`:22910-23080`), dispatched at the bundle's brain point.
pub fn brain(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    if is_ninja(&w.units[i]) {
        brain_impl::run(w, i, target, dt);
    }
}

/// The brain's stun arm (`:22922-22924`): keep the heading. The port has one
/// angle, so nothing is left to write; the step's stun block stops the body.
pub fn stunned(w: &mut World, i: usize) {
    if is_ninja(&w.units[i]) {
        w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };
    }
}

/// Extracted `f.b` (`:11554-11556`): write a state and reset its clock only on
/// a change, never touching the timer.
pub(crate) fn set_state(w: &mut World, i: usize, s: u8) {
    if w.units[i].state != s {
        w.units[i].state = s;
        w.units[i].state_time = 0.0;
    }
}

pub(crate) fn walk_speed(w: &World, i: usize) -> f32 {
    super::defs::UNIT_DEFS[w.units[i].def]
        .walk_speed
        .unwrap_or(60.0)
}

pub(crate) fn run_speed(w: &World, i: usize) -> f32 {
    super::defs::UNIT_DEFS[w.units[i].def]
        .run_speed
        .unwrap_or(100.0)
}

/// The bundle's `1 === u.los[i] || 0 === t.walls.count`: a clear line, or no
/// wall on the field. This port has no per-unit `los`, so the wall test is
/// recomputed exactly as `archer_move` does.
pub(crate) fn line_of_sight(w: &World, i: usize, t: usize) -> bool {
    let wall = w
        .terrains
        .iter()
        .any(|tr| tr.kind == super::terrain::TerrainKind::Wall);
    !wall || super::giant_attack::line_clear(w, w.units[i].pos, w.units[t].pos)
}

/// Extracted `r.z` (`:10976-10983`): a target is valid only while the slot
/// holds a live body of the same generation, else it is cleared to `-1`.
pub(crate) fn valid_target(w: &mut World, i: usize, target: Option<usize>) -> Option<usize> {
    let t = target?;
    if t < w.units.len()
        && w.units[t].alive
        && w.units[t].generation == w.units[i].conceal.target_gen
        && w.units[t].hp > 0.0
    {
        Some(t)
    } else {
        w.units[i].target = None;
        None
    }
}

#[cfg(test)]
#[path = "ninja_carry_tests.rs"]
mod carry_tests;
#[cfg(test)]
#[path = "ninja_shuriken_tests.rs"]
mod shuriken_tests;
#[cfg(test)]
#[path = "ninja_test_util.rs"]
mod test_util;
#[cfg(test)]
#[path = "ninja_tests.rs"]
mod tests;
