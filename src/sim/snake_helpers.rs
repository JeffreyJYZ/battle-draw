//! Shared reads and writes for the Snake's brain, carry and hooks
//! (`c3e6031.pretty.js:20775-21091`).

use super::super::defs::{UNIT_DEFS, index_of};
use super::super::fmath::Det;
use super::super::motion;
use super::super::step_move;
use super::super::world::World;
use crate::types::Vec2;

/// Extracted state write (`m.b`, `:11554-11556`): reset `stateTime` only on a
/// change, never touch the timer.
pub(crate) fn set_state(w: &mut World, i: usize, s: u8) {
    if w.units[i].state != s {
        w.units[i].state = s;
        w.units[i].state_time = 0.0;
    }
}

/// Extracted `c.u` (`:10984-10986`): set the target slot and its generation.
pub(crate) fn set_target(w: &mut World, i: usize, e: usize) {
    w.units[i].target = Some(e);
    w.units[i].conceal.target_gen = w.units[e].generation;
}

/// Extracted `c.z` (`:10976-10983`): the target only while alive, above zero HP
/// and the same generation; an invalid slot is cleared.
pub(crate) fn take_target(w: &mut World, i: usize) -> Option<usize> {
    let n = w.units[i].target?;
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

/// Extracted `u.isCurrent(i, gen)` (`:13582-13584`): a live slot of that gen.
pub(crate) fn is_current(w: &World, idx: i32, slot_gen: u32) -> bool {
    idx >= 0
        && w.units
            .get(idx as usize)
            .is_some_and(|u| u.alive && u.generation == slot_gen)
}

pub(crate) fn walk(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].walk_speed.unwrap_or(60.0)
}

pub(crate) fn run_speed(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].run_speed.unwrap_or(100.0)
}

pub(crate) fn sight(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].sight_range
}

/// Extracted `j(t,i)` (`:21054-21056`): the attacker's radius over the Snake's.
pub(crate) fn size_ratio(w: &World, i: usize) -> f32 {
    w.units[i].radius / UNIT_DEFS[index_of("Snake")].radius
}

/// Extracted `T(t,i,e)` (`:21057-21062`): let go of a carried body.
pub(crate) fn release(w: &mut World, i: usize, e: usize) {
    w.units[e].hurled = false;
    w.units[e].radius = if w.units[i].snake.aim_y > 0.0 {
        w.units[i].snake.aim_y
    } else {
        UNIT_DEFS[w.units[e].def].radius
    };
    w.units[e].z = w.units[e].z.max(1.0);
}

/// Extracted `c.r` (`:11319-11321`): clear perch, climb and hidden.
pub(crate) fn clear_perch(w: &mut World, e: usize) {
    w.units[e].stance.perch = 0;
    w.units[e].stance.climb = 0.0;
    w.units[e].conceal.hidden = 0.0;
}

/// Extracted `O(t,i,dt)` (`:21038-21047`) over the body's own `travelled`/
/// `weave`, plus the `_` rotation (`:21048-21053`) of velocity and goal.
pub(crate) fn weave(w: &mut World, i: usize, dt: f32, goal: Vec2) -> Vec2 {
    let speed = (w.units[i].vel.x * w.units[i].vel.x + w.units[i].vel.y * w.units[i].vel.y).sqrt();
    let radius = w.units[i].radius;
    let slot_gen = w.units[i].generation;
    let a = {
        let body = w.snakes.of(slot_gen, i);
        body.travelled += speed * dt;
        0.7 * ((body.travelled / (12.0 * radius)) * std::f32::consts::TAU + 1.7 * i as f32)
            .det_sin()
    };
    let body = w.snakes.of(slot_gen, i);
    let delta = (a - body.weave).clamp(-0.7, 0.7);
    body.weave = a;
    let u = &mut w.units[i];
    let (vx, vy) = (u.vel.x, u.vel.y);
    let (dc, ds) = (delta.det_cos(), delta.det_sin());
    u.vel.x = vx * dc - vy * ds;
    u.vel.y = vx * ds + vy * dc;
    let (gc, gs) = (a.det_cos(), a.det_sin());
    Vec2 {
        x: goal.x * gc - goal.y * gs,
        y: goal.x * gs + goal.y * gc,
    }
}

/// The extracted steering tail: motion then the position step.
pub(crate) fn move_raw(w: &mut World, i: usize, goal: Vec2, dt: f32) {
    motion::apply(w, i, goal, dt);
    step_move::integrate(w, i, dt);
}

/// Extracted `y.a` (`:13611-13630`): second chance, the nearest dry living non-
/// undead Frog within `sight`. No Frog brush exists here, so it is normally none.
pub(crate) fn second_chance(w: &World, i: usize) -> Option<usize> {
    let range = sight(w, i);
    let mut best = -1i64;
    let mut best_d = f32::INFINITY;
    for (j, u) in w.units.iter().enumerate() {
        if UNIT_DEFS[u.def].name != "Frog"
            || u.hp <= 0.0
            || u.undead
            || super::super::damage::wet(w, j)
        {
            continue;
        }
        let d = (u.pos.x - w.units[i].pos.x).hypot(u.pos.y - w.units[i].pos.y);
        if d < best_d && d <= range {
            best_d = d;
            best = j as i64;
        }
    }
    (best >= 0).then_some(best as usize)
}
