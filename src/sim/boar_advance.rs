//! The Boar's Alert and Advance arms (`c3e6031.pretty.js:22585-22648`), the
//! role pivot and flank movement.

use super::{ROLE_FLANK, cohort_alarm, group_dir, move_goal, run, set_state, trample_now};
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::step_move;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted `(n / r) * 6` (`:22590-22591`): the Alert approach speed.
pub const ALERT_APPROACH: f32 = 6.0;
/// Extracted flank gate (`:22596`): a cohort of at least 3 and a target past 110.
pub const FLANK_MIN_SIZE: u32 = 3;
pub const FLANK_MIN_DIST: f32 = 110.0;
/// Extracted `u.stateTime[i] > 8` (`:22628`): Advance gives up to Charge.
pub const ADVANCE_TIMEOUT: f32 = 8.0;
/// Extracted `n.radius[o] + 90` (`:22635`): Advance's flank radius pad.
pub const ADVANCE_PAD: f32 = 90.0;
/// Extracted `u.stateTime[i] > 5` (`:22611`): Alert falls back to Idle.
pub const ALERT_IDLE_AFTER: f32 = 5.0;

/// The Alert arm (`:22585-22614`).
pub(super) fn alert(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    let Some(e) = target else {
        let g = w.units[i].cohort;
        let alarm = g >= 0 && w.cohorts.get(g as usize).is_some_and(|c| c.alert > 0.0);
        if w.units[i].state_time > ALERT_IDLE_AFTER && !alarm {
            set_state(w, i, state::IDLE);
        }
        super::brake_here(w, i, dt);
        return;
    };
    let dx = w.units[e].pos.x - w.units[i].pos.x;
    let dy = w.units[e].pos.y - w.units[i].pos.y;
    let r = dx.det_hypot(dy);
    let r = if r == 0.0 { 1.0 } else { r };
    let goal = Vec2 {
        x: dx / r * ALERT_APPROACH,
        y: dy / r * ALERT_APPROACH,
    };
    if w.units[i].state_time >= w.units[i].timer {
        let ge = w.units[e].cohort;
        let flank = w.units[i].boar.role == ROLE_FLANK
            && ge >= 0
            && w.cohorts[ge as usize].size >= FLANK_MIN_SIZE
            && r > FLANK_MIN_DIST;
        if flank {
            let g = ge as usize;
            let dir = group_dir(w, i, g);
            let u = &w.units[i];
            let c = &w.cohorts[g];
            let o = dir.x * (u.pos.y - c.cy) - dir.y * (u.pos.x - c.cx);
            let side = if o.abs() > 1.0 {
                o > 0.0
            } else {
                w.rng.next_f32() < 0.5
            };
            w.units[i].sub_state = u8::from(side);
            set_state(w, i, state::ADVANCE);
        } else {
            set_state(w, i, state::CHARGE);
        }
    }
    move_goal(w, i, goal, dt);
}

/// The Advance arm (`:22615-22647`): flank around the target's cohort.
pub(super) fn advance(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    let Some(e) = target else {
        set_state(w, i, state::ALERT);
        w.units[i].timer = 0.3;
        return;
    };
    cohort_alarm(w, i, 3.0);
    let o = w.units[e].cohort;
    if o < 0 || w.units[i].state_time > ADVANCE_TIMEOUT {
        set_state(w, i, state::CHARGE);
        return;
    }
    let o = o as usize;
    let dir = group_dir(w, i, o);
    let (cx, cy, x) = {
        let c = &w.cohorts[o];
        (c.cx, c.cy, c.radius + ADVANCE_PAD)
    };
    let k = if w.units[i].sub_state == 1 { 1.0 } else { -1.0 };
    let s = -dir.y * k;
    let e2 = dir.x * k;
    let u = w.units[i].pos;
    let along = (u.x - cx) * dir.x + (u.y - cy) * dir.y;
    if along > 0.35 * x {
        set_state(w, i, state::CHARGE);
        return;
    }
    let (px, py) = if along < 0.15 * -x {
        (cx + s * x, cy + e2 * x)
    } else {
        (cx + dir.x * x + s * x * 0.5, cy + dir.y * x + e2 * x * 0.5)
    };
    let goal = step_move::toward(w, i, Vec2 { x: px, y: py }, 1.0, run(w, i));
    trample_now(w, i);
    move_goal(w, i, goal, dt);
}
