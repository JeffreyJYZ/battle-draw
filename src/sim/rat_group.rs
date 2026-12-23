//! The Rat's two post-brain blocks (`c3e6031.pretty.js:14079-14116`): the idle
//! pause sub-state and the goal-facing group wobble.

use super::{BUNDLE_DT, PAUSE_SUB};
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::world::World;
use crate::types::Vec2;

/// Runs after the inner brain, on every branch, as the bundle does.
pub(super) fn modifiers(w: &mut World, i: usize, e: Option<usize>, goal: &mut Vec2) {
    // `n = state === Idle && c.z(u,i) < 0 && threat === 0`.
    let n = w.units[i].state == state::IDLE && e.is_none() && w.units[i].threat == 0.0;
    let mut holding = false;
    if w.units[i].sub_state == PAUSE_SUB {
        if w.time < w.units[i].timer && n {
            // The block zeroes the goal and returns; the wobble below still
            // runs on the zero goal, where it is a no-op.
            *goal = Vec2 { x: 0.0, y: 0.0 };
            holding = true;
        } else {
            w.units[i].sub_state = 0;
        }
    }
    if !holding && n && w.rng.next_f32() < 0.3 * BUNDLE_DT {
        w.units[i].sub_state = PAUSE_SUB;
        w.units[i].aim.x = w.time;
        w.units[i].timer = w.time + 0.9 * w.rng.range(0.6, 1.4);
    }
    // Wobble (`:14097-14116`): rotate the goal by a gap-scaled sine. It applies
    // at every gap, capped at 1 once the gap reaches 40, not only inside 40.
    if goal.x == 0.0 && goal.y == 0.0 {
        return;
    }
    let gap = match e {
        Some(t) => {
            (w.units[t].pos.x - w.units[i].pos.x).det_hypot(w.units[t].pos.y - w.units[i].pos.y)
                - w.units[i].radius
                - w.units[t].radius
        }
        None => f32::INFINITY,
    };
    let a = 0.3
        * (gap / 40.0).min(1.0)
        * (1.6 * w.time * std::f32::consts::TAU + 2.4 * i as f32).det_sin();
    let (c, s) = (a.det_cos(), a.det_sin());
    let (gx, gy) = (goal.x, goal.y);
    goal.x = gx * c - gy * s;
    goal.y = gx * s + gy * c;
}

#[cfg(test)]
#[path = "rat_group_tests.rs"]
mod tests;
