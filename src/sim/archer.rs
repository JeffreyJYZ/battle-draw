//! The Archer's own brain (`c3e6031.pretty.js:22308-22416`), with its def
//! (`:22265-22417`), aim helper `O` (`:22418-22427`) and launch closure
//! (`:22361-22402`).
//!
//! It is a whole brain, not the shared ranged shot: it writes its own state,
//! faces its own smoothed aim, runs the group helpers `m.c` and `y.b`, and
//! launches the arrow itself. [`super::step`] dispatches it at the bundle's
//! brain point and nothing after that line runs for an Archer.
//!
//! The bundle's `u.timer[i]` is the bow-draw deadline, and its `aimX`/`aimY`
//! the aim point. Both live in [`Archer`] here rather than on the shared
//! `Unit::timer`/`Unit::aim`, because `blind_reaim` and the state machine write
//! `timer` and a colony or a Dragon owns `aim`; one Archer field cannot collide
//! with another system's.

use super::defs::UNIT_DEFS;
use super::fmath::Det;
use super::state;
use super::world::{Unit, World};
use crate::types::Vec2;

#[path = "archer_helpers.rs"]
mod helpers;
#[path = "archer_move.rs"]
mod mv;
#[path = "archer_shot.rs"]
mod shot;

/// The brain's own range literal (`:22328`): `m.d(t, i, c, 340 + v * k)`. It is
/// the same number as the def's `attackRange`, but the brain reads a literal.
pub const RANGE: f32 = 340.0;
/// Module 625 `k = 0.6` (`:22260`): the closing-speed lead in the range gate
/// (`:22328`) and the base draw time (`:22410`, `:22413`). It is **not** the
/// shot's flight time, which is a local `k = A + w*S` inside the launch closure
/// (`:22379`) and never escapes it.
pub const DRAW_BASE: f32 = 0.6;
/// Extracted `340 * 1.15` (`:22425`): the clamp on the lead point.
pub const AIM_CLAMP: f32 = RANGE * 1.15;
/// Extracted `0.3` (`:22349`): the aim smoothing time.
pub const AIM_RATE: f32 = 0.3;
/// Extracted `1.1` and `6` (`:12958-12962`, `m.d`): while Engaging the range
/// gate widens to `1.1 * range + 6`.
pub const ENGAGE_SCALE: f32 = 1.1;
pub const ENGAGE_BONUS: f32 = 6.0;

/// Extracted per-Archer state: `aimX[i]`/`aimY[i]` (`:22350-22352`) and the
/// draw deadline, the bundle's `u.timer[i]` (`:22357-22415`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Archer {
    pub aim: Vec2,
    /// Positive while the bow is drawn. The bundle tests `timer > 0`, so 0 or a
    /// negative leftover means "not drawing".
    pub draw: f32,
}

fn is_archer(u: &Unit) -> bool {
    UNIT_DEFS[u.def].name == "Archer"
}

pub(super) fn walk(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].walk_speed.unwrap_or(60.0)
}

pub(super) fn run(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].run_speed.unwrap_or(100.0)
}

/// `f.b` (`:11554-11556`): write a state and reset its clock only on a change.
pub(super) fn set_state(w: &mut World, i: usize, s: u8) {
    if w.units[i].state != s {
        w.units[i].state = s;
        w.units[i].state_time = 0.0;
    }
}

/// The stun arm (`:22314-22316`): clear the draw and keep the heading. The
/// production stun block runs before the brain, so it calls this directly.
pub fn stunned(w: &mut World, i: usize) {
    w.units[i].archer.draw = 0.0;
}

/// One tick of the Archer brain. `target` is the bundle's `e = r.z(u, i)`.
pub fn brain(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    if !is_archer(&w.units[i]) {
        return;
    }
    // `(u.goalX[i] = 0, u.goalY[i] = 0, u.face[i] = NaN)` (`:22311-22313`).
    w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };
    if w.units[i].stun > 0.0 {
        stunned(w, i);
        return;
    }
    if w.units[i].state == state::FLEE {
        w.units[i].archer.draw = 0.0;
        mv::flee(w, i, target, dt);
        return;
    }
    let Some(t) = target else {
        mv::no_target(w, i, dt);
        return;
    };
    let tp = w.units[t].pos;
    let sp = w.units[i].pos;
    let dx = tp.x - sp.x;
    let dy = tp.y - sp.y;
    let c = dx.det_hypot(dy);
    let c = if c == 0.0 { 0.001 } else { c };
    // Extracted closing speed (`:22327`): how fast the target closes on us.
    let tv = w.units[t].vel;
    let closing = (-(tv.x * dx + tv.y * dy) / c).max(0.0);
    let reach = RANGE + closing * DRAW_BASE;
    let reach = if w.units[i].state == state::ENGAGE {
        reach * ENGAGE_SCALE + ENGAGE_BONUS
    } else {
        reach
    };
    if c > reach {
        // `m.d` declined (`:22329-22343`).
        w.units[i].archer.draw = 0.0;
        if closing > 20.0 {
            mv::alert(w, i, dx, dy, dt);
        } else {
            mv::move_helper(w, i, t, dx, dy, dt);
        }
        return;
    }
    // `m.d` accepted: the Engage branch (`:22344-22415`).
    let engaged_before = w.units[i].state == state::ENGAGE;
    set_state(w, i, state::ENGAGE);
    let lead = shot::lead(w, i, t, c);
    let old = w.units[i].archer.aim;
    let aim = if engaged_before {
        let f = (dt / AIM_RATE).min(1.0);
        Vec2 {
            x: old.x + (lead.x - old.x) * f,
            y: old.y + (lead.y - old.y) * f,
        }
    } else {
        lead
    };
    w.units[i].archer.aim = aim;
    let sp = w.units[i].pos;
    w.units[i].facing = (aim.y - sp.y).det_atan2(aim.x - sp.x);
    // `m.c` (`:22355`) then `y.b` (`:22356`). `m.c` assigns the goal, `y.b`
    // adds to it, and the bundle's steering system applies it after the brain.
    let mut goal = helpers::backoff(w, i, t, dx, dy, c);
    helpers::odds_push(w, i, t, dx, dy, c, &mut goal);
    // The draw timer, the launch and the volley schedule (`:22357-22415`).
    shot::tick(w, i);
    super::motion::apply(w, i, goal, dt);
    super::step_move::integrate(w, i, dt);
}

#[cfg(test)]
#[path = "archer_test_util.rs"]
mod test_util;

#[cfg(test)]
#[path = "archer_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "archer_aim_tests.rs"]
mod aim_tests;

#[cfg(test)]
#[path = "archer_shot_tests.rs"]
mod shot_tests;
