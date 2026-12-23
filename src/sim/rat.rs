//! The Rat's own brain (`c3e6031.pretty.js:13827-14118`): carrion search and
//! eating, group wander, idle pause, target Charge/Engage and the goal wobble.
//!
//! Extracted pieces: `init` `:13900-13904`, `brain` `:13905-14118`, the carrion
//! filter `R` `:14119-14128`, the carrion feeder primitive `L` `:14129-14143`
//! and the Rat-pressure `P` `:14149-14169`. The module constants are
//! `S = 1.2` (wander offset), `M = 0.35` (bite cooldown base), `_ = 1.4`
//! (carrion orbit speed), `j = 2` (idle-pause sub-state) and `O = 120`.
//!
//! Not ported, and why:
//! - the wall route (`:13986-14049`) needs a per-unit `los` flag and a wall nav
//!   grid with `nearestHole`/`isSolidAt`/`gnaw`; this port has neither (see
//!   `boar.rs:18-19`, `alligator.rs:16-17`, PARITY's nav entry), so the direct
//!   Charge goal is the bundle's own non-wall branch;
//! - `r.B`'s perch redirect resolves to the target itself here, because trees are
//!   terrain and never unit bodies (the same stand-in as the Alligator's);
//! - `u.face = NaN` has no counterpart: this port keeps one drawn angle and a
//!   branch that writes no angle leaves it as it was.
//!
//! `subState`/`timer`/`wander`/`cooldown` are the shared `Unit` fields the
//! bundle also keeps per unit, so the Rat needs no slice of its own.

use super::contact_reaction;
use super::motion;
use super::state;
use super::step_move;
use crate::sim::defs::UNIT_DEFS;
use crate::types::Vec2;

#[path = "rat_carrion.rs"]
mod carrion;
#[path = "rat_group.rs"]
mod group;
#[path = "rat_target.rs"]
mod target;

/// Extracted `S = 1.2` (`:13818`): the wander offset scale in the carrion orbit
/// and the Charge lead angle.
pub(super) const WANDER_SCALE: f32 = 1.2;
/// Extracted `M = 0.35` (`:13819`): the bite cooldown base.
pub(super) const BITE_COOLDOWN: f32 = 0.35;
/// Extracted `_ = 1.4` (`:13823`): the carrion orbit walk-speed factor.
pub(super) const ORBIT_SPEED: f32 = 1.4;
/// Extracted `j = 2` (`:13824`): the idle-pause sub-state.
pub(super) const PAUSE_SUB: u8 = 2;
/// Extracted `r.a` (`:10858`): the fixed brain step the Rat's own brain runs at.
pub(super) const BUNDLE_DT: f32 = 1.0 / 60.0;

pub fn is_rat(w: &super::world::World, i: usize) -> bool {
    UNIT_DEFS[w.units[i].def].name == "Rat"
}

/// Extracted `init` (`:13900-13904`): `cooldown = 0.5*rng.next()` then
/// `wander = rng.signed()`, two draws per Rat in spawn order. Appended after
/// every existing brush's spawn draws so no other stream moves.
pub fn init(w: &mut super::world::World, i: usize) {
    if !is_rat(w, i) {
        return;
    }
    w.units[i].cooldown = 0.5 * w.rng.next_f32();
    w.units[i].wander = w.rng.signed();
}

pub(super) fn walk(w: &super::world::World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].walk_speed.unwrap_or(60.0)
}

pub(super) fn run_speed(w: &super::world::World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].run_speed.unwrap_or(100.0)
}

/// Extracted `m.b` (`:11554-11556`): write the state, reset `stateTime` only on
/// a change, never touch the timer.
pub(super) fn set_state(w: &mut super::world::World, i: usize, s: u8) {
    if w.units[i].state != s {
        w.units[i].state = s;
        w.units[i].state_time = 0.0;
    }
}

/// Extracted `r.z` (`:10976-10983`): the target slot is valid only while the
/// body is alive, above zero HP and the same generation; an invalid slot is
/// cleared to -1 here (`None`).
pub(super) fn take_target(
    w: &mut super::world::World,
    i: usize,
    target: Option<usize>,
) -> Option<usize> {
    let n = target?;
    let ok = w
        .units
        .get(n)
        .is_some_and(|t| t.alive && t.hp > 0.0 && t.generation == w.units[i].conceal.target_gen);
    if ok {
        Some(n)
    } else {
        w.units[i].target = None;
        None
    }
}

/// The steering every goal goes through: flock, motion, then the position step
/// (`yt.c` after the brain).
pub(super) fn move_goal(w: &mut super::world::World, i: usize, goal: Vec2, dt: f32) {
    let goal = super::ai::steer(w, i, goal);
    motion::apply(w, i, goal, dt);
    step_move::integrate(w, i, dt);
}

/// The `m`/idle path keeps the existing port arms' shape: no flock steer, just
/// the goal and the step (as `contact_reaction::apply` and `contact_false` do).
pub(super) fn raw_goal(w: &mut super::world::World, i: usize, goal: Vec2, dt: f32) {
    motion::apply(w, i, goal, dt);
    step_move::integrate(w, i, dt);
}

/// The Rat's whole brain (`:13905-14118`), dispatched from
/// [`super::step::step`] at the bundle's brain point.
pub fn brain(w: &mut super::world::World, i: usize, target: Option<usize>, dt: f32) {
    if !is_rat(w, i) {
        return;
    }
    w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };
    let e = take_target(w, i, target);
    let mut goal = Vec2 { x: 0.0, y: 0.0 };
    let mut face: Option<f32> = None;
    let mut raw = false;
    if w.units[i].stun > 0.0 {
        // `u.face[i] = u.heading[i]`: this port has one drawn angle, so the
        // heading snap is a no-op. The body still integrates at zero goal.
        raw = true;
    } else if w.units[i].state == state::FLEE {
        goal = step_move::flee_goal(w, i, e, run_speed(w, i), dt);
    } else if let Some(t) = e {
        face = target::run(w, i, t, &mut goal);
    } else if !carrion::run(w, i, &mut goal) {
        if let Some(g) = contact_reaction::goal(w, i) {
            set_state(w, i, state::ADVANCE);
            goal = g;
            raw = true;
        } else {
            // `m.b(Idle)` then `A.a(t,i,r.a,0.5*walkSpeed,7)` (`:13977-13979`).
            set_state(w, i, state::IDLE);
            let speed = 0.5 * walk(w, i);
            goal = contact_reaction::wander::wander(w, i, BUNDLE_DT, speed, 7.0)
                .unwrap_or(Vec2 { x: 0.0, y: 0.0 });
            raw = true;
        }
    }
    if let Some(f) = face {
        w.units[i].facing = f;
    }
    group::modifiers(w, i, e, &mut goal);
    if raw {
        raw_goal(w, i, goal, dt);
    } else {
        move_goal(w, i, goal, dt);
    }
}

// The two post-brain blocks live in `rat_group.rs` to keep this file under the cap.

#[cfg(test)]
#[path = "rat_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "rat_carrion_tests.rs"]
mod carrion_tests;
