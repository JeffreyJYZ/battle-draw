//! The Alligator's shared brain `A` (`c3e6031.pretty.js:2219-2359`): the jaws
//! victim lock, the contact bite, the Charge entry with its herd recruit, the
//! water seek and shore walk, and the Idle wander.

use super::helpers::{
    face, move_goal, recruit, run_speed, set_state, take_target, walk, wet_within,
};
use super::{
    CHARGE_RANGE, CHARGE_TIMER, CHASE_SIGHT, ENGAGE_PAD, HP_MIN, JAWS_LOCK, LOCK_SIGHT,
    RECRUIT_TIMER, SHORE, SUB_CHARGE, SUB_ENGAGE, WANDER_CHANCE, WANDER_GOAL, WANDER_TURN,
    WATER_SEEK,
};
use crate::sim::damage;
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::step_move;
use crate::sim::world::World;
use crate::types::Vec2;

pub(super) fn run(w: &mut World, i: usize, _target: Option<usize>, dt: f32) {
    // Extracted top (`:2221-2225`): clear the goal; a stunned body only keeps
    // its heading. The stun gate lives in `step` before this dispatch, so the
    // heading write is already done by the caller's paused body.
    let wet = damage::wet(w, i);
    let hurt = w.units[i].hp < HP_MIN * w.units[i].max_hp;
    // Extracted `:2228-2232`: sub-state 3 re-locks onto its remembered victim
    // while that body's generation still matches, else drops to 2.
    if w.units[i].sub_state == JAWS_LOCK {
        let p = w.units[i].alligator.last_victim;
        if p >= 0
            && w.units[p as usize].alive
            && w.units[p as usize].generation == w.units[i].alligator.aim_gen
        {
            if w.units[i].target != Some(p as usize) {
                super::helpers::set_target(w, i, p as usize);
            }
        } else {
            w.units[i].sub_state = SUB_ENGAGE;
        }
    }
    let c = take_target(w, i);
    if let Some(c) = c.filter(|_| !hurt) {
        if chased_or_engaged(w, i, c, dt) {
            return;
        }
    } else if matches!(w.units[i].sub_state, SUB_CHARGE | JAWS_LOCK) {
        // Extracted `:2327`: only sub-states 1 and 3 fall back here.
        w.units[i].sub_state = SUB_ENGAGE;
    }
    // Extracted `:2329`: a 2 that is dry and near water resets to 0.
    if !(w.units[i].sub_state == SUB_ENGAGE && !wet && wet_within(w, i, WATER_SEEK).is_some()) {
        w.units[i].sub_state = 0;
    }
    if !wet {
        if let Some(q) = wet_within(w, i, WATER_SEEK) {
            set_state(w, i, if hurt { state::FLEE } else { state::ADVANCE });
            let speed = if hurt {
                run_speed(w, i)
            } else {
                2.0 * walk(w, i)
            };
            let goal = step_move::toward(w, i, q, 1.0, speed);
            move_goal(w, i, goal, dt);
            return;
        }
        if hurt && let Some(c) = c {
            set_state(w, i, state::FLEE);
            let goal = step_move::flee_goal(w, i, Some(c), run_speed(w, i), dt);
            move_goal(w, i, goal, dt);
            return;
        }
    }
    if wet
        && w.water.shore_at(w.units[i].pos) < SHORE
        && let Some(q) = super::helpers::inward(w, w.units[i].pos)
    {
        set_state(w, i, state::ADVANCE);
        let goal = step_move::toward(w, i, q, 1.0, walk(w, i));
        move_goal(w, i, goal, dt);
        return;
    }
    // Extracted Idle (`:2347-2355`): only a wet body wanders, at a 0.3*dt roll.
    set_state(w, i, state::IDLE);
    let mut goal = Vec2 { x: 0.0, y: 0.0 };
    if wet {
        if w.rng.next_f32() < WANDER_CHANCE * dt {
            w.units[i].wander += WANDER_TURN * w.rng.signed();
        }
        let a = w.units[i].wander;
        goal = Vec2 {
            x: WANDER_GOAL * a.det_cos(),
            y: WANDER_GOAL * a.det_sin(),
        };
    }
    move_goal(w, i, goal, dt);
}

/// The target-present, not-hurt half (`:2234-2322`): the lock/charge timeout,
/// the contact bite, and the Charge entry.
fn chased_or_engaged(w: &mut World, i: usize, c: usize, dt: f32) -> bool {
    let dx = w.units[c].pos.x - w.units[i].pos.x;
    let dy = w.units[c].pos.y - w.units[i].pos.y;
    let d = dx.det_hypot(dy);
    let d = if d == 0.0 { 0.001 } else { d };
    let locked = w.units[i].sub_state == JAWS_LOCK;
    let chase = w.units[i].sub_state == SUB_CHARGE || locked;
    if chase
        && (w.time > w.units[i].timer
            || (wet_within(w, i, WATER_SEEK).is_some()
                && wet_within(w, i, if locked { LOCK_SIGHT } else { CHASE_SIGHT }).is_none()))
    {
        w.units[i].sub_state = SUB_ENGAGE;
        return false;
    }
    if d <= w.units[i].radius + w.units[c].radius + ENGAGE_PAD {
        set_state(w, i, state::ENGAGE);
        face(w, i, dx, dy);
        if w.units[i].cooldown <= 0.0 {
            super::bite(w, i, c, dx / d, dy / d);
        }
        // The bundle's goal stays cleared in Engage (`:2221`), so the steering
        // system still decelerates and integrates the body this tick.
        move_goal(w, i, Vec2 { x: 0.0, y: 0.0 }, dt);
        return true;
    }
    if !chase && (d > CHARGE_RANGE || w.units[i].sub_state == SUB_ENGAGE) {
        return false;
    }
    if !chase {
        w.units[i].sub_state = SUB_CHARGE;
        w.units[i].timer = w.time + CHARGE_TIMER;
        recruit(w, i, c, RECRUIT_TIMER);
        super::helpers::charge_sound(w, i);
    }
    set_state(w, i, state::CHARGE);
    let goal = step_move::toward(w, i, w.units[c].pos, 1.0, run_speed(w, i));
    move_goal(w, i, goal, dt);
    true
}
