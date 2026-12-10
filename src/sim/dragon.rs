//! The Dragon's own sub-state machine: the chase leap and the rear kick.
//!
//! Extracted from the Dragon's brain (`c3e6031.pretty.js:1415-1432`,
//! `:1555-2069`). Every creature in the bundle shares one `subState`/`timer`
//! array, so the Dragon's states are numbers of its own:
//!
//! - `O = 2`: the rear kick (`:1416`, `:1705-1752`, triggered at `:1816-1822`);
//! - `j = 4`: the leap's wind-up, `T = 5`: the airborne hold, `R = 6`: the
//!   descending arc (`:1418-1420`), all three entered by `it` (`:2012-2034`)
//!   from the trigger at `:1793-1815`.
//!
//! This port keeps them in [`Dragon`] on the unit rather than in
//! `Unit::sub_state`/`Unit::timer`, which the colony and the combat state
//! machine already share and whose timer `state::entry_timer` rewrites on every
//! state change (the Giant keeps its own the same way, `giant_attack.rs`).

use super::world::{UnitKind, World};
use crate::sim::fmath::Det;

#[path = "dragon_flight.rs"]
mod flight;
#[path = "dragon_kick.rs"]
mod kick;
#[path = "dragon_landing.rs"]
mod landing;
#[path = "dragon_leap.rs"]
mod leap;
#[path = "dragon_pose.rs"]
mod pose;

pub use kick::KICK_TRAMPLE;
pub use landing::{LAND_BLAST, LAND_TRAMPLE};
pub use pose::{Pose, pose};

/// Extracted sub-states (`c3e6031.pretty.js:1415-1420`): none, the rear kick
/// `O`, then the leap's `j`, `T` and `R`.
pub const PHASE_NONE: u8 = 0;
pub const PHASE_KICK: u8 = 2;
pub const PHASE_WINDUP: u8 = 4;
pub const PHASE_AIR: u8 = 5;
pub const PHASE_DESCEND: u8 = 6;

/// Extracted `D` (`:1430`): the leap's height, px. The wind-up rises to it on
/// `D * e²` and the descent falls from it on the same curve (`:1574`, `:1651`).
pub const LEAP_HEIGHT: f32 = 45.0;
/// Extracted `z` (`:1431`): how long the descending arc takes, s.
pub const DESCEND_TIME: f32 = 0.5;
/// Extracted `it` (`:2019`): the wind-up before the leap, s.
pub const WINDUP: f32 = 0.6;
/// Extracted `C` (`:1426`): the Dragon's melee reach in body radii, reused by
/// the leap's aim points (`:1613`, `:1807`).
pub const MELEE_REACH: f32 = 2.5;
/// Extracted `F` (`:1427`): the rear kick's length, s.
pub const KICK_TIME: f32 = 0.9;
/// Extracted `:1710`: the kick lands at `timer - F + 0.45`, this long before
/// the kick's timer ends.
pub const KICK_LEAD: f32 = 0.45;

/// Extracted per-unit Dragon state: its slice of `subState`/`timer`, the
/// `role` a leap is flown with, the `leaping` marker and the two spell clocks
/// (`spellReady`, `c3e6031.pretty.js:1511`, `:1550-1554`, `:2023`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Dragon {
    /// One of the `PHASE_*` values.
    pub phase: u8,
    /// The phase's deadline, the extracted `u.timer[i]`.
    pub timer: f32,
    /// Extracted `role[i]` (`:2018`): 0 lands short, 1 overshoots, 2 and 3
    /// circle the target before descending (`:1592-1623`).
    pub role: u8,
    /// Extracted `leaping[i] === k.a` (`k.a = 3`, module 506): true from the
    /// takeoff to the landing. The leap owns the body while it is set.
    pub leaping: bool,
    /// The leap spell's deadline, `spellReady[i * 4 + 3]` (module 507's four
    /// spells, `:1550-1554`, `:2023`).
    pub leap_ready: f32,
    /// The kick spell's deadline, `spellReady[i * 4 + 1]` (`:1821`).
    pub kick_ready: f32,
    /// The kick's `aimY[i]` latch (`:1709-1712`): a kick hits once per wind-up.
    pub fired: bool,
    /// Extracted `wander[i]` (`:1907-1919`): the ±1 side the Dragon's head
    /// turns to, held between ticks.
    pub wander: f32,
}

impl Dragon {
    /// The extracted leap test `sub === j || sub === T || sub === R`
    /// (`c3e6031.pretty.js:2039`).
    pub fn in_leap(&self) -> bool {
        matches!(self.phase, PHASE_WINDUP | PHASE_AIR | PHASE_DESCEND)
    }
}

/// Advance the Dragon's machine. Returns true while it owns the body, so the
/// caller skips the toss physics, the stun pause and the generic brain.
///
/// The bundle's `V` (`:1555-1869`) zeroes `goal`, `face` and `stun` first, so a
/// leaping Dragon is steered by its own machine and a stun never cancels it.
pub fn tick(w: &mut World, i: usize, target: Option<usize>, dt: f32) -> bool {
    if !w.units[i].alive || w.units[i].kind != UnitKind::Dragon {
        return false;
    }
    let side = head_side(w.units[i].dragon.wander, w.units[i].facing);
    w.units[i].dragon.wander = side;
    match w.units[i].dragon.phase {
        PHASE_NONE => {
            if leap::trigger(w, i, target) {
                flight::run(w, i, target, dt);
                return true;
            }
            if kick::trigger(w, i, target) {
                kick::run(w, i, dt);
                return true;
            }
            false
        }
        PHASE_WINDUP | PHASE_AIR | PHASE_DESCEND => {
            flight::run(w, i, target, dt);
            true
        }
        PHASE_KICK => {
            kick::run(w, i, dt);
            true
        }
        _ => false,
    }
}

/// Extracted `J` (`:1907-1919`): the ±1 side the head turns to, held while
/// the facing stays near vertical and re-chosen once it is clearly sideways.
fn head_side(side: f32, facing: f32) -> f32 {
    let n = facing.det_cos();
    if n > 0.2 {
        1.0
    } else if n < -0.2 {
        -1.0
    } else if side == 0.0 {
        if n >= 0.0 { 1.0 } else { -1.0 }
    } else {
        side
    }
}

#[cfg(test)]
#[path = "dragon_bench.rs"]
mod bench;
