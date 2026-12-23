//! The Boar's whole brain and its damage hook (`c3e6031.pretty.js:22548-22727`),
//! split from [`super::boar`] so each file stays under the repo cap.

use super::{COHORT_ALARM, alert, cohort_alarm, set_state};
use crate::sim::state;
use crate::sim::step_move;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted `onDamaged(t,i,e)` (`:22717-22727`): remember the attacker as the
/// target when it is a live enemy, alarm the cohort, and Charge out of Idle or
/// Alert. `damage::apply_cause` calls this for a Boar target only.
pub fn on_damaged(w: &mut World, i: usize, attacker: i32) {
    if attacker >= 0 {
        let a = attacker as usize;
        if a < w.units.len() && w.units[a].alive && w.units[a].team != w.units[i].team {
            w.units[i].target = Some(a);
        }
    }
    cohort_alarm(w, i, COHORT_ALARM);
    let s = w.units[i].state;
    if s == state::IDLE || s == state::ALERT {
        set_state(w, i, state::CHARGE);
    }
}

/// The Boar's whole brain (`:22548-22716`): burn flee, the Flee-to-Alert
/// conversion, then the Idle/Alert/Advance/Charge switch. It owns its state,
/// movement, trample and gore.
pub(super) fn run(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };
    if w.units[i].stun > 0.0 {
        return;
    }
    let g = w.units[i].cohort;
    // Burn-to-Flee with trample (`:22553-22557`): a non-undead burning Boar is
    // forced to Flee, runs the exact flee goal and tramples at speed.
    if w.units[i].burning > 0.0 && !w.units[i].undead {
        set_state(w, i, state::FLEE);
        let want = step_move::flee_goal(w, i, target, super::run(w, i), dt);
        super::trample_now(w, i);
        super::move_goal(w, i, want, dt);
        return;
    }
    // `u.state[i] === Flee && N(t,i)` (`:22562`): a routing Boar is turned back
    // into Alert before the switch, so the Alert arm below is what runs.
    if w.units[i].state == state::FLEE {
        alert(w, i);
    }
    match w.units[i].state {
        state::IDLE => {
            super::idle::run(w, i, dt);
            let alarm = g >= 0 && w.cohorts.get(g as usize).is_some_and(|c| c.alert > 0.0);
            if target.is_some() || alarm || w.units[i].noise > 0.5 {
                alert(w, i);
            }
        }
        state::ALERT => super::advance::alert(w, i, target, dt),
        state::ADVANCE => super::advance::advance(w, i, target, dt),
        state::CHARGE => super::charge::run(w, i, target, dt),
        _ => set_state(w, i, state::IDLE),
    }
}
