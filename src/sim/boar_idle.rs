//! The Boar's Idle arm (`c3e6031.pretty.js:22564-22584`): seek water when hurt,
//! else roam-wander; the caller then runs the `N` Alarm checks.

use super::{WANDER_REACH, WATER_SEEK_HP, WATER_SEEK_REACH, brake_here, move_goal, walk};
use crate::sim::contact_reaction::wander;
use crate::sim::fmath::Det;
use crate::sim::step_move;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted Idle helper (`:22565-22580`): a hurt Boar heads for the nearest wet
/// cell at twice its walk speed; a dry or rested one runs module 510's roam.
pub(super) fn run(w: &mut World, i: usize, dt: f32) {
    let (hp, max_hp) = (w.units[i].hp, w.units[i].max_hp);
    if w.water.cells() > 0 && hp < max_hp * WATER_SEEK_HP {
        // `if (t.water.wetAt(u,i)) return;`: already wet, no wander goal.
        if crate::sim::damage::wet(w, i) {
            brake_here(w, i, dt);
            return;
        }
        let p = w.units[i].pos;
        if let Some(q) = step_move::nearest_wet(w, p, WATER_SEEK_REACH) {
            let dx = q.x - p.x;
            let dy = q.y - p.y;
            let n = dx.det_hypot(dy);
            let n = if n == 0.0 { 1.0 } else { n };
            let speed = walk(w, i) * 2.0;
            move_goal(
                w,
                i,
                Vec2 {
                    x: dx / n * speed,
                    y: dy / n * speed,
                },
                dt,
            );
            return;
        }
    }
    match wander::wander(w, i, dt, walk(w, i), WANDER_REACH) {
        Some(goal) => move_goal(w, i, goal, dt),
        None => brake_here(w, i, dt),
    }
}
