//! Per-unit step: state transition, movement by state, and attack dispatch.

use super::attack;
use super::combat;
use super::defs::UNIT_DEFS;
use super::motion;
use super::state;
use super::world::{Unit, World};
use crate::types::Vec2;

/// Attack range plus body radius: the reach at which Engage is entered.
pub fn engage_range(u: &Unit) -> f32 {
    let def = &UNIT_DEFS[u.def];
    def.attack_range.unwrap_or(30.0) + u.radius + def.radius
}

pub fn step(w: &mut World, i: usize, target: Option<usize>, goal: Option<Vec2>, dt: f32) {
    w.units[i].state_time += dt;
    if w.units[i].stun > 0.0 {
        w.units[i].stun -= dt;
        // A stunned unit keeps its velocity but is not steered or allowed to act.
        integrate(w, i, dt);
        return;
    }
    let engage = engage_range(&w.units[i]);
    let alert = engage * 3.0;
    let dist = target.map(|t| {
        let tp = w.units[t].pos;
        (tp.x - w.units[i].pos.x).hypot(tp.y - w.units[i].pos.y)
    });
    let hp_ratio = w.units[i].hp_ratio();
    let cur = w.units[i].state;
    let timer = w.units[i].timer;
    let ctx = state::Ctx {
        hp_ratio,
        // No local target reads as a distant goal, never as Alert range.
        dist: Some(dist.unwrap_or(f32::INFINITY)),
        engage_range: engage,
        alert_range: alert,
    };
    let block = super::morale::for_unit(&UNIT_DEFS[w.units[i].def].name);
    let target_morale = super::morale::target(&block, hp_ratio, odds(w, i, target));
    let next = state::decide_full(
        cur,
        &ctx,
        w.time,
        timer,
        &block,
        w.units[i].morale,
        w.units[i].state_time,
    );
    w.units[i].morale = super::morale::step(w.units[i].morale, target_morale, &block, dt);
    if next != cur {
        w.units[i].state = next;
        w.units[i].state_time = 0.0;
        w.units[i].timer = state::entry_timer(next, w.time);
    }
    face_enemy(w, i, target);
    move_by_state(w, i, target, goal, dt);
    if w.units[i].state == state::ENGAGE {
        attack::attack(w, i, target);
    }
}

/// Enemy-to-self strength ratio inside sight, the extracted `odds` (`u.odds[i]`)
/// that the morale formula reads (`c3e6031.pretty.js:6090`). 1.0 when nothing
/// is nearby, so a quiet field carries no morale penalty.
fn odds(w: &World, i: usize, target: Option<usize>) -> f32 {
    let Some(t) = target else { return 1.0 };
    let me = w.units[i].strength.max(0.1);
    (w.units[t].strength / me).max(0.0)
}

fn face_enemy(w: &mut World, i: usize, target: Option<usize>) {
    let Some(t) = target else { return };
    let dx = w.units[t].pos.x - w.units[i].pos.x;
    let dy = w.units[t].pos.y - w.units[i].pos.y;
    if dx.abs() > 1e-3 || dy.abs() > 1e-3 {
        w.units[i].facing = dy.atan2(dx);
    }
}

fn move_by_state(w: &mut World, i: usize, target: Option<usize>, goal: Option<Vec2>, dt: f32) {
    let st = w.units[i].state;
    let seek = |w: &mut World, p: Vec2, sign: f32, mut speed: f32| {
        let dx = (p.x - w.units[i].pos.x) * sign;
        let dy = (p.y - w.units[i].pos.y) * sign;
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        if speed <= 0.0 {
            speed = step_speed(&w.units[i]);
        }
        let goal = Vec2 {
            x: dx / len * speed,
            y: dy / len * speed,
        };
        motion::apply(w, i, goal, dt);
    };
    match st {
        state::ADVANCE | state::ENGAGE => match target {
            Some(t) => {
                let p = w.units[t].pos;
                let speed = step_speed(&w.units[i]);
                seek(w, p, 1.0, speed)
            }
            // Nothing local: close on the enemy centroid so two drawn teams
            // still meet, without the renderer moving anyone.
            None => {
                if let Some(g) = goal {
                    let speed = step_speed(&w.units[i]);
                    seek(w, g, 1.0, speed);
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
                seek(w, p, 1.0, speed);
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
            seek(w, away, -1.0, speed);
        }
        _ => brake(w, i, dt),
    }
    integrate(w, i, dt);
}

fn brake(w: &mut World, i: usize, dt: f32) {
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

fn step_speed(u: &Unit) -> f32 {
    let def = &UNIT_DEFS[u.def];
    def.run_speed
        .unwrap_or(100.0)
        .min(def.max_speed.unwrap_or(120.0))
}

fn integrate(w: &mut World, i: usize, dt: f32) {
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

pub fn acquire(w: &World, i: usize) -> Option<usize> {
    let factor = if w.units[i].state == state::ENGAGE {
        state::DISENGAGE
    } else {
        1.0
    };
    combat::nearest_enemy(w, i, engage_range(&w.units[i]) * factor)
}
