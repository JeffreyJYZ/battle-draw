//! Per-state movement: the goal each state asks for, through standoff and flock.
//!
//! Split from `step.rs` so the decision path and the movement path stay separate.

use super::defs::UNIT_DEFS;
use super::motion;
use super::state;
use super::world::{Unit, World};
use crate::types::Vec2;

pub(super) fn move_by_state(
    w: &mut World,
    i: usize,
    target: Option<usize>,
    goal: Option<Vec2>,
    dt: f32,
) {
    let st = w.units[i].state;
    // A goal produced by the state, before flock and standoff are layered on.
    let seek = |w: &mut World, want: Vec2, dt: f32| {
        // Standoff first: a ranged unit holds `minDistance` instead of walking
        // into contact (`minDistance` is per unit, e.g. 120 for a Soldier).
        let hold = match target {
            Some(t) => super::ai::standoff_goal(w, i, t, want),
            None => want,
        };
        // Then the flock steer, weighted by this unit's own block.
        let goal = super::ai::steer(w, i, hold);
        motion::apply(w, i, goal, dt);
    };
    match st {
        state::ADVANCE | state::ENGAGE => match target {
            Some(t) => {
                let p = w.units[t].pos;
                let speed = step_speed(&w.units[i]);
                let want = toward(w, i, p, 1.0, speed);
                seek(w, want, dt);
            }
            // Nothing local: close on the enemy centroid so two drawn teams
            // still meet, without the renderer moving anyone.
            None => {
                if let Some(g) = goal {
                    let speed = step_speed(&w.units[i]);
                    let want = toward(w, i, g, 1.0, speed);
                    seek(w, want, dt);
                    let dx = g.x - w.units[i].pos.x;
                    let dy = g.y - w.units[i].pos.y;
                    w.units[i].facing = dy.atan2(dx);
                } else {
                    brake(w, i, dt);
                }
            }
        },
        state::CHARGE => {
            if let Some(t) = target {
                let p = w.units[t].pos;
                let speed = step_speed(&w.units[i]) * 1.5;
                let want = toward(w, i, p, 1.0, speed);
                seek(w, want, dt);
            }
        }
        state::FLEE => {
            // Retreat: away from the threat when one is known, otherwise away
            // from the enemy centroid (`c3e6031.pretty.js:11504`, `-threatX`).
            let away = target
                .map(|t| w.units[t].pos)
                .or(goal)
                .unwrap_or(Vec2 { x: 0.0, y: 0.0 });
            let speed = step_speed(&w.units[i]);
            let want = toward(w, i, away, -1.0, speed);
            seek(w, want, dt);
        }
        _ => brake(w, i, dt),
    }
    integrate(w, i, dt);
}

/// A velocity of `speed` toward `p`, or away from it when `sign` is `-1`.
pub(super) fn toward(w: &World, i: usize, p: Vec2, sign: f32, speed: f32) -> Vec2 {
    let dx = (p.x - w.units[i].pos.x) * sign;
    let dy = (p.y - w.units[i].pos.y) * sign;
    let len = (dx * dx + dy * dy).sqrt().max(1e-6);
    Vec2 {
        x: dx / len * speed,
        y: dy / len * speed,
    }
}

pub(super) fn brake(w: &mut World, i: usize, dt: f32) {
    let m = motion::motion_for(w.units[i].def);
    let drop = m.decel * dt;
    let speed = (w.units[i].vel.x.powi(2) + w.units[i].vel.y.powi(2)).sqrt();
    if speed <= drop || speed < 1e-6 {
        w.units[i].vel.x = 0.0;
        w.units[i].vel.y = 0.0;
    } else {
        w.units[i].vel.x -= w.units[i].vel.x / speed * drop;
        w.units[i].vel.y -= w.units[i].vel.y / speed * drop;
    }
}

pub(super) fn step_speed(u: &Unit) -> f32 {
    let def = &UNIT_DEFS[u.def];
    def.run_speed
        .unwrap_or(100.0)
        .min(def.max_speed.unwrap_or(120.0))
}

pub(super) fn integrate(w: &mut World, i: usize, dt: f32) {
    // Water pace is set by terrain() after the move, so this uses last tick's.
    let pace = w.units[i].water_pace;
    w.units[i].pos.x += w.units[i].vel.x * dt * pace;
    w.units[i].pos.y += w.units[i].vel.y * dt * pace;
    w.units[i].pos.x = w.units[i].pos.x.clamp(0.0, w.w);
    w.units[i].pos.y = w.units[i].pos.y.clamp(0.0, w.h);
    if w.units[i].cooldown > 0.0 {
        w.units[i].cooldown -= dt;
    }
}
