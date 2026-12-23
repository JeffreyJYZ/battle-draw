//! The Ape's brain chain (`c3e6031.pretty.js:17373-17656`), from the perch
//! check through the chest beat, hurl, smash and Charge/Advance decision.

use super::{
    RAGE_SPEED, SMASH_TIME, SUB_BEAT, SUB_HURL_AIM, SUB_HURL_HOLD, SUB_LAND, SUB_MOUNT, SUB_SMASH,
    SUB_STRIKE, hold, hurl, move_goal, perch, run_speed, set_state, smash, walk,
};
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::step_move;
use crate::sim::world::World;
use crate::types::Vec2;

#[path = "ape_extra.rs"]
mod extra;

pub(super) fn run(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    let undead = w.units[i].undead;
    if w.units[i].sub_state == SUB_LAND {
        w.units[i].sub_state = 0;
    }
    // Extracted `at` returns before the rest of the brain while perched; the
    // climbing ramp itself is the stance pass's (`stance_perch.rs`).
    if perch::check(w, i, target, dt) {
        return;
    }
    let raging = w.units[i].ape.rage > w.time;
    if raging {
        w.units[i].morale = w.units[i].morale.max(0.6);
    }
    let scale = if raging { RAGE_SPEED } else { 1.0 };
    if matches!(w.units[i].sub_state, SUB_SMASH | SUB_STRIKE) {
        if w.units[i].stun > 0.6 || w.units[i].airborne() {
            w.units[i].sub_state = 0;
        } else {
            smash::run(w, i, target, dt);
            return;
        }
    }
    if w.units[i].sub_state == SUB_HURL_HOLD && hurl::hold_arm(w, i, target, dt) {
        return;
    }
    if w.units[i].stun > 0.0 {
        if w.units[i].sub_state != SUB_HURL_HOLD {
            w.units[i].sub_state = 0;
        }
        hold(w, i, dt);
        return;
    }
    if w.units[i].state == state::FLEE {
        if w.units[i].sub_state == SUB_HURL_HOLD {
            hurl::cancel(w, i);
        }
        w.units[i].sub_state = 0;
        let want = step_move::flee_goal(w, i, target, run_speed(w, i), dt);
        move_goal(w, i, want, dt);
        return;
    }
    if w.units[i].sub_state == SUB_BEAT {
        let d = dist(w, i, target);
        if w.time < w.units[i].timer && (target.is_none() || d > 120.0) {
            set_state(w, i, state::ALERT);
            if let Some(t) = target {
                w.units[i].facing = (w.units[t].pos.y - w.units[i].pos.y)
                    .det_atan2(w.units[t].pos.x - w.units[i].pos.x);
            }
            hold(w, i, dt);
            return;
        }
        w.units[i].sub_state = 0;
    }
    if w.units[i].sub_state == SUB_HURL_AIM && hurl::aim(w, i, target, dt) {
        return;
    }
    if w.units[i].sub_state == SUB_MOUNT && extra::mount(w, i, target, dt) {
        return;
    }
    let d = dist(w, i, target);
    // Extracted chest beat (`:17537-17570`): a gated roll when the foe is far
    // or absent, a short Alert and a morale hit on the Ape's own side.
    if !undead
        && w.units[i].sub_state == 0
        && w.time >= w.units[i].ape.aim_y
        && (w.tick + i as u64).is_multiple_of(30)
        && d > 200.0
    {
        let chance = if target.is_some() { 0.06 } else { 0.05 };
        if crate::sim::stance::hash01(i, w.tick) < (30.0 * chance) / 60.0 {
            extra::beat(w, i);
            return;
        }
    }
    // Extracted horse search (`:17571-17581`): far target, nearest burning-free
    // Horse within 260 px.
    if !undead
        && d > 120.0
        && let Some(e) = extra::nearest_horse(w, i, 260.0)
    {
        w.units[i].sub_state = SUB_MOUNT;
        w.units[i].ape.victim = e as i32;
        w.units[i].ape.aim_gen = w.units[e].generation;
        if extra::mount(w, i, target, dt) {
            return;
        }
    }
    let Some(t) = target else {
        if crate::sim::contact_reaction::apply(w, i, dt) {
            return;
        }
        crate::sim::contact_reaction::fallback(w, i, dt);
        return;
    };
    let dx = w.units[t].pos.x - w.units[i].pos.x;
    let dy = w.units[t].pos.y - w.units[i].pos.y;
    let d = dx.det_hypot(dy).max(0.001);
    // Extracted hurl search (`:17592-17634`): 70..260 px, off cooldown and no
    // enemy inside 60 px of the edge.
    if !undead
        && (70.0..=260.0).contains(&d)
        && w.time >= w.units[i].ape.next_throw
        && !super::enemy_near(w, i, 60.0, target)
        && let Some(v) = hurl::pick(w, i)
    {
        w.units[i].sub_state = SUB_HURL_AIM;
        w.units[i].ape.victim = v as i32;
        w.units[i].ape.aim_gen = w.units[v].generation;
        if hurl::aim(w, i, target, dt) {
            return;
        }
    }
    let reach = w.units[i].radius + w.units[t].radius + 7.0;
    if d <= reach {
        set_state(w, i, state::ENGAGE);
        w.units[i].facing = dy.det_atan2(dx);
        if w.units[i].cooldown <= 0.0 {
            w.units[i].sub_state = SUB_SMASH;
            w.units[i].timer = w.time + SMASH_TIME;
            let rage_hold = if raging { 0.75 } else { 1.0 };
            w.units[i].cooldown = SMASH_TIME + 0.7 * rage_hold * w.rng.range(0.85, 1.15);
        } else {
            let speed = walk(w, i) * 0.6 * scale;
            let goal = Vec2 {
                x: (dx / d) * speed,
                y: (dy / d) * speed,
            };
            move_goal(w, i, goal, dt);
        }
        return;
    }
    set_state(
        w,
        i,
        if d < 280.0 {
            state::CHARGE
        } else {
            state::ADVANCE
        },
    );
    let speed = if d < 280.0 {
        run_speed(w, i)
    } else {
        walk(w, i)
    } * scale;
    let goal = Vec2 {
        x: (dx / d) * speed,
        y: (dy / d) * speed,
    };
    move_goal(w, i, goal, dt);
}

fn dist(w: &World, i: usize, target: Option<usize>) -> f32 {
    target.map_or(f32::INFINITY, |t| {
        (w.units[t].pos.x - w.units[i].pos.x).det_hypot(w.units[t].pos.y - w.units[i].pos.y)
    })
}
