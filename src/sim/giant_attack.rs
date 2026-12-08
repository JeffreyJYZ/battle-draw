//! The Giant's two attacks and their wind-ups, ported from its brain.
//!
//! The bundle keeps one sub-state machine on the unit (`c3e6031.pretty.js:21467-21567`):
//!
//! - against a hill or a body under `0.4 * radius`, the Giant enters `P` for
//!   `G = 0.7 s` (`:21348`, `:21739-21743`); when `time >= timer - 0.3` it flips
//!   to `I` and runs the frontal stomp once (`:21471-21506`), then clears at
//!   `timer`;
//! - against anything else it enters sub-state `1` for `0.09 s`
//!   (`:21783-21786`), and when the timer ends it runs the longer swing
//!   (`:21509-21567`).
//!
//! This port keeps the machine in [`Giant`] on the unit rather than reusing
//! `Unit::sub_state`/`Unit::timer`: those are shared with the colony and the
//! combat state machine, and `state::entry_timer` rewrites the timer on every
//! state change, which would cancel a wind-up the bundle completes regardless.

use super::world::World;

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

/// Extracted per-unit attack state, the Giant's slice of `subState`/`timer`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Giant {
    pub phase: u8,
    pub timer: f32,
}

/// Try to start one of the Giant's attacks. Called from the attack dispatch
/// while the body is engaged; the bundle's own gates are re-checked here.
pub fn start(w: &mut World, i: usize, target: usize) {
    let t = target;
    if t >= w.units.len() || !w.units[t].alive || w.units[t].team == w.units[i].team {
        return;
    }
    let u = &w.units[i];
    let v = &w.units[t];
    let dx = v.pos.x - u.pos.x;
    let dy = v.pos.y - u.pos.y;
    let aim = dy.atan2(dx);
    if super::motion::shortest_angle(u.facing - aim).abs() >= AIM_TOLERANCE {
        return;
    }
    let small = v.is_prop()
        || (v.radius < SMALL_TARGET * u.radius && v.team != u.team && v.stance.climb == 0.0);
    if small {
        let p = super::stomp::point(w, i);
        let gap = (v.pos.x - p.x).hypot(v.pos.y - p.y);
        // The bundle charges instead while the target is outside the stomp
        // point's reach (`:21718-21733`).
        if gap > v.radius + super::stomp::STOMP_REACH * u.radius * 0.8 {
            return;
        }
        let cd = STOMP_COOLDOWN * w.rng.range(COOLDOWN_MIN, COOLDOWN_MAX);
        w.units[i].cooldown = cd;
        w.units[i].giant = Giant {
            phase: PHASE_WINDUP,
            timer: w.time + WINDUP,
        };
    } else {
        let cd = SWING_COOLDOWN * w.rng.range(COOLDOWN_MIN, COOLDOWN_MAX);
        w.units[i].cooldown = cd;
        w.units[i].stance.attack = 1.0;
        w.units[i].giant = Giant {
            phase: PHASE_SWING,
            timer: w.time + SWING_DELAY,
        };
    }
}

/// Advance an attack already in flight. Returns true while it owns the body, so
/// the caller skips its ordinary move and blow.
pub fn tick(w: &mut World, i: usize, dt: f32) -> bool {
    if w.units[i].giant.phase == PHASE_NONE {
        return false;
    }
    let time = w.time;
    if w.units[i].giant.phase == PHASE_WINDUP && time >= w.units[i].giant.timer - WINDUP_LEAD {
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
