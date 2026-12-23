//! The Snake's brain (`c3e6031.pretty.js:20873-21053`): lock retention, the
//! frog second chance, the no-target contact/wander branches, the Charge, the
//! bite or constrict arm, the orbit while cooling down, and the chase.

use super::{
    CONTACT_REACH, SUB_CONSTRICT, is_current, move_raw, run_speed, second_chance, set_state,
    set_target, take_target, walk, weave,
};
use crate::sim::contact_reaction;
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::step_move;
use crate::sim::world::World;
use crate::types::Vec2;

pub(super) fn run(w: &mut World, i: usize, _target: Option<usize>, dt: f32) {
    w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };

    if w.units[i].sub_state == SUB_CONSTRICT {
        // `:20879-20881`: the carry owns the body; force Engage and return.
        set_state(w, i, state::ENGAGE);
        move_raw(w, i, Vec2 { x: 0.0, y: 0.0 }, dt);
        return;
    }
    if w.units[i].stun > 0.0 {
        return;
    }
    // `:20883-20892`: keep the remembered victim while it is current and
    // healthy, else fall back to the target slot; re-mark a retained one.
    let last = w.units[i].snake.last_victim;
    let kept = last >= 0 && w.units[last as usize].hp > 0.0;
    let mut n =
        if w.time < w.units[i].timer && kept && is_current(w, last, w.units[i].snake.aim_gen) {
            Some(last as usize)
        } else {
            take_target(w, i)
        };
    if let Some(t) = n
        && last >= 0
        && t == last as usize
    {
        set_target(w, i, t);
    }
    if n.is_some_and(|t| w.units[t].hurled) {
        n = None;
    }
    if n.is_none() {
        n = second_chance(w, i);
    }
    if n.is_some_and(|t| w.units[t].hurled) {
        n = None;
    }
    if n.is_none() {
        no_target(w, i, dt);
        return;
    }
    let t = n.unwrap();
    let dx = w.units[t].pos.x - w.units[i].pos.x;
    let dy = w.units[t].pos.y - w.units[i].pos.y;
    let len = dx.hypot(dy);
    let edge = len - w.units[i].radius - w.units[t].radius;
    w.units[i].facing = dy.det_atan2(dx);
    set_state(w, i, state::CHARGE);
    if edge <= CONTACT_REACH {
        if w.units[i].cooldown <= 0.0 {
            super::bite_impl::bite(w, i, t);
            move_raw(w, i, Vec2 { x: 0.0, y: 0.0 }, dt);
        } else {
            let len = len.max(1.0);
            let speed = 0.4 * walk(w, i);
            let slot_gen = w.units[i].generation;
            let sidle = w.snakes.of(slot_gen, i).sidle;
            let d = if edge < 3.0 {
                -1.0
            } else {
                ((edge - 7.0) / 4.0).clamp(-1.0, 1.0)
            };
            let goal = Vec2 {
                x: ((-dy * sidle) / len + (dx / len) * d) * speed,
                y: ((dx * sidle) / len + (dy / len) * d) * speed,
            };
            let goal = weave(w, i, dt, goal);
            move_raw(w, i, goal, dt);
        }
        return;
    }
    let goal = step_move::toward(w, i, w.units[t].pos, 1.0, run_speed(w, i));
    let goal = weave(w, i, dt, goal);
    move_raw(w, i, goal, dt);
}

/// `:20895-20902`: grouped contact first (`Advance`), else `Idle` and the
/// 0.6-walk wander; both end in the weave `O`.
fn no_target(w: &mut World, i: usize, dt: f32) {
    if let Some(g) = contact_reaction::goal(w, i) {
        set_state(w, i, state::ADVANCE);
        let goal = weave(w, i, dt, g);
        move_raw(w, i, goal, dt);
        return;
    }
    set_state(w, i, state::IDLE);
    let speed = 0.6 * walk(w, i);
    let g =
        contact_reaction::wander::wander(w, i, dt, speed, 40.0).unwrap_or(Vec2 { x: 0.0, y: 0.0 });
    let goal = weave(w, i, dt, g);
    move_raw(w, i, goal, dt);
}
