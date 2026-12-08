//! The Giant's attacks and its tree/throw machinery, ported from its brain.
//!
//! The bundle keeps one sub-state machine on the unit (`c3e6031.pretty.js:21467-21973`):
//!
//! - against a hill or a body under `0.4 * radius`, the Giant enters `P` for
//!   `G = 0.7 s` (`:21348`, `:21739-21743`); when `time >= timer - 0.3` it flips
//!   to `I` and runs the frontal stomp once (`:21471-21506`), then clears at
//!   `timer`;
//! - against anything else it enters sub-state `1` for `0.09 s`
//!   (`:21783-21786`), and when the timer ends it runs the longer swing
//!   (`:21509-21567`);
//! - a light grounded body can be grabbed instead (`N`, `:21768-21782`);
//! - with no target in 140 px it may uproot a tree (`7` then `H`,
//!   `:21572-21609`, `:21924-21973`);
//! - and it throws a grabbed body at its target (`j`, `:21431-21464`).
//!
//! This port keeps the machine in [`Giant`] on the unit rather than reusing
//! `Unit::sub_state`/`Unit::timer`: those are shared with the colony and the
//! combat state machine, and `state::entry_timer` rewrites the timer on every
//! state change, which would cancel a wind-up the bundle completes regardless.

use super::world::World;

#[path = "giant_start.rs"]
mod giant_start;
#[path = "giant_hurl.rs"]
mod hurl;
#[path = "giant_throw.rs"]
mod throw;
#[path = "giant_tree.rs"]
mod tree;

pub use giant_start::start;
/// The extracted wall line-of-sight test, the Dragon's leap reads it too
/// (`c3e6031.pretty.js:1804`).
pub use throw::line_clear;

/// Extracted `G` (`:21348`): the stomp wind-up length.
pub const WINDUP: f32 = 0.7;
/// Extracted `:21472`: the stomp lands this long before the wind-up ends.
pub const WINDUP_LEAD: f32 = 0.3;
/// Extracted `:21786`: the second swing's delay.
pub const SWING_DELAY: f32 = 0.09;
/// Extracted cooldowns (`:21743`, `:21784`) and their jitter.
pub const STOMP_COOLDOWN: f32 = 1.1;
pub const SWING_COOLDOWN: f32 = 1.5;
pub const COOLDOWN_MIN: f32 = 0.85;
pub const COOLDOWN_MAX: f32 = 1.15;
/// Extracted `:21740`, `:21765`: the Giant only starts a blow within this
/// angle of its heading.
pub const AIM_TOLERANCE: f32 = 0.5;
/// Extracted `:21711`: a target under this fraction of the Giant's radius is
/// small enough to stomp instead of swing.
pub const SMALL_TARGET: f32 = 0.4;
/// No attack in flight.
pub const PHASE_NONE: u8 = 0;
/// Sub-state `1`: the second swing's delay.
pub const PHASE_SWING: u8 = 1;
/// Sub-state `P`: the stomp's wind-up, not yet fired.
pub const PHASE_WINDUP: u8 = 2;
/// Sub-state `I`: the stomp fired, waiting out the rest of the wind-up.
pub const PHASE_STOMPED: u8 = 3;
/// Sub-state `7`: walking at a tree to uproot it (`:21939-21947`).
pub const PHASE_TREE: u8 = 5;
/// Sub-state `H = 8`: hoisting the tree (`:21948-21972`).
pub const PHASE_HOIST: u8 = 6;
/// Sub-state `j = 2`: holding a throwable body (`:21431-21464`).
pub const PHASE_THROW: u8 = 7;

/// Extracted per-unit Giant state: its slice of `subState`/`timer`, the
/// carried `role`, and the throw clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct Giant {
    pub phase: u8,
    pub timer: f32,
    /// The body or tree this phase holds, `None` outside a carry.
    pub held: Option<usize>,
    /// Extracted `role[i]` (`:21957`): 0 no tree, 1 a tree club, 2 a charred
    /// one. This port has no `singed` terrain, so only 1 is reachable.
    pub role: u8,
    /// Extracted `nextThrow[i]` (`:21419`, `:21460`): when the next throw may
    /// start. 0 until the first Giant tick seeds it, the bundle doing it at spawn.
    pub next_throw: f32,
    /// Extracted `firedAt[i]` (`:21459`): the last throw, which the pose's
    /// follow-through `D` counts from (`:21866-21867`).
    pub fired_at: f32,
    /// Where the held tree stood when it was grabbed. The bundle's `aimX[i]`
    /// generation check (`z`, `:21869-21878`) keeps a recycled slot from being
    /// carried; the terrain list re-indexes on removal, so the position is the
    /// same check here.
    pub aim: crate::types::Vec2,
}

impl Giant {
    /// Extracted `D(t, i)` (`:21856-21868`): the progress the shader reads as
    /// `v_more.z` (`:22213`): 0..1 hoisting, 1..2 the throw's follow-through,
    /// 2..3 eating, 3..4 stomping.
    pub fn lift(&self, time: f32) -> f32 {
        let ramp = |len: f32| (1.0 - (self.timer - time) / len).clamp(0.0, 1.0);
        match self.phase {
            hurl::PHASE_HURL => 2.0 + ramp(hurl::HURL_TIME),
            PHASE_HOIST => ramp(tree::HOIST_TIME),
            PHASE_THROW => ramp(throw::THROW_TIME),
            PHASE_WINDUP | PHASE_STOMPED => 3.0 + ramp(WINDUP),
            _ => {
                let e = time - self.fired_at;
                if self.fired_at > 0.0 && e < throw::FOLLOW {
                    1.0 + e / throw::FOLLOW
                } else {
                    0.0
                }
            }
        }
    }
}

/// Advance the Giant's machine. Returns true while it owns the body, so the
/// caller skips its ordinary move and blow.
pub fn tick(w: &mut World, i: usize, target: Option<usize>, dt: f32) -> bool {
    match w.units[i].giant.phase {
        PHASE_NONE => {
            if w.units[i].kind != super::world::UnitKind::Giant {
                return false;
            }
            // `$` returns false when it drops a hoist, and the bundle's brain
            // then falls through to the throw block in the same tick.
            if tree::search(w, i, target) && tree::run(w, i, target, dt) {
                return true;
            }
            if throw::search(w, i, target, dt) {
                return throw::run(w, i, target, dt);
            }
            false
        }
        hurl::PHASE_HURL => {
            hurl::run(w, i);
            // The brain still zeroes the goal and integrates during the carry.
            super::step_move::brake(w, i, dt);
            super::step_move::integrate(w, i, dt);
            true
        }
        PHASE_TREE | PHASE_HOIST => tree::run(w, i, target, dt),
        PHASE_THROW => throw::run(w, i, target, dt),
        _ => {
            let time = w.time;
            if w.units[i].giant.phase == PHASE_WINDUP
                && time >= w.units[i].giant.timer - WINDUP_LEAD
            {
                w.units[i].giant.phase = PHASE_STOMPED;
                super::stomp::stomp(w, i);
            }
            if w.units[i].giant.phase == PHASE_SWING && time >= w.units[i].giant.timer {
                w.units[i].giant.phase = PHASE_NONE;
                super::giant_swing::swing(w, i);
            }
            if time >= w.units[i].giant.timer {
                w.units[i].giant.phase = PHASE_NONE;
            }
            // The bundle zeroes the goal and faces the heading during both sub-states.
            super::step_move::brake(w, i, dt);
            super::step_move::integrate(w, i, dt);
            true
        }
    }
}
