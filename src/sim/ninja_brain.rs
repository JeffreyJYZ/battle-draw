//! Extracted `O.brain` (`c3e6031.pretty.js:22910-23080`): the leap early
//! return, the smoke hop, Flee, the targetless walk and the target decision
//! between dash, shuriken fan and melee.

use super::helpers as h;
use super::{
    AIM_TOLERANCE, HOP_HP, HOP_RANGE, HOP_TIME, SHURIKEN_MARK, SMOKE_USED, line_of_sight,
    run_speed, set_state, valid_target,
};
use crate::sim::fmath::Det;
use crate::sim::motion;
use crate::sim::state;
use crate::sim::step_move;
use crate::sim::world::World;
use crate::types::Vec2;

pub(super) fn run(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    // `if (isLeaping(t, i)) return;` (`:22912-22917`): the dash velocity carries
    // the body, so nothing steers it.
    if w.units[i].ninja.leaping {
        step_move::integrate(w, i, dt);
        return;
    }
    // `goalX = goalY = 0; face = NaN` (`:22919-22921`) and `pathing = 0` (`:6182`).
    w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };
    w.units[i].pathing = false;
    if w.units[i].stun > 0.0 {
        super::stunned(w, i);
        return;
    }
    let e = valid_target(w, i, target);
    let now = w.time;
    // The smoke bomb (`:22927-22930`): once, below 40% health, with a target
    // inside 140 px.
    if w.units[i].ninja.sub_state & SMOKE_USED == 0
        && w.units[i].hp <= HOP_HP * w.units[i].max_hp
        && let Some(t) = e
        && h::len(
            w.units[t].pos.x - w.units[i].pos.x,
            w.units[t].pos.y - w.units[i].pos.y,
        ) < HOP_RANGE
    {
        h::smoke(w, i);
    }
    // The 1.6 s hop window (`:22950-22965`): Advance and run from the threat.
    if now - w.units[i].ninja.hop_start < HOP_TIME {
        set_state(w, i, state::ADVANCE);
        h::hop_flee(w, i, e, dt);
        return;
    }
    if w.units[i].state == state::FLEE {
        let speed = run_speed(w, i);
        let goal = step_move::flee_goal(w, i, e, speed, dt);
        motion::apply(w, i, goal, dt);
        step_move::integrate(w, i, dt);
        return;
    }
    let Some(t) = e else {
        // `h.a(t, i, walkSpeed, 4)` (`:22969`), the port's contact reaction
        // helper, then Idle (`:22970`).
        if crate::sim::contact_reaction::apply(w, i, dt) {
            return;
        }
        set_state(w, i, state::IDLE);
        step_move::brake(w, i, dt);
        step_move::integrate(w, i, dt);
        return;
    };
    let dx = w.units[t].pos.x - w.units[i].pos.x;
    let dy = w.units[t].pos.y - w.units[i].pos.y;
    let dist = h::len(dx, dy).max(0.001);
    let gap = w.units[i].radius + w.units[t].radius;
    let los = line_of_sight(w, i, t);
    if dist > gap + 7.0 {
        // The dash (`:22978-23018`), then the fan (`:23019-23061`) whether or
        // not the dash ran.
        if los
            && now >= w.units[i].ninja.aim_x
            && dist <= h::DASH_RANGE
            && dist - gap >= h::DASH_MIN_GAP
            && h::dash(w, i, t, dx / dist, dy / dist, dist)
        {
            return;
        }
        if los && now >= w.units[i].ninja.aim_y && dist > h::DASH_RANGE && dist <= h::SHURIKEN_RANGE
        {
            super::shuriken_impl::fan(w, i, t, dx, dy, dist);
        }
        set_state(
            w,
            i,
            if dist < h::CHARGE_SWITCH {
                state::CHARGE
            } else {
                state::ADVANCE
            },
        );
        // `y.a` (`:12969-12973`): Advance, walk at runSpeed, face only with LOS.
        set_state(w, i, state::ADVANCE);
        let speed = run_speed(w, i);
        let goal = Vec2 {
            x: dx / dist * speed,
            y: dy / dist * speed,
        };
        motion::apply(w, i, goal, dt);
        step_move::integrate(w, i, dt);
        if los {
            w.units[i].facing = dy.det_atan2(dx);
        }
        return;
    }
    // The melee branch (`:23063-23079`).
    set_state(w, i, state::ENGAGE);
    let heading = w.units[i].facing;
    let face = dy.det_atan2(dx);
    w.units[i].facing = face;
    let mut goal = Vec2 { x: 0.0, y: 0.0 };
    h::spacing(w, i, t, dx, dy, dist, &mut goal);
    if w.units[i].cooldown > 0.0 || h::angle_diff(heading, face).abs() > AIM_TOLERANCE {
        motion::apply(w, i, goal, dt);
        step_move::integrate(w, i, dt);
        return;
    }
    let jitter = w.rng.signed();
    let m = crate::sim::damage::apply(w, t, 16.0 + 3.0 * jitter, i as i32);
    super::blow::push(w, t, dx / dist, dy / dist, 55.0 * m, 0.1 * m);
    super::blow::credit(w, i, t, m);
    if m >= 1.0 {
        let x = w.units[t].pos.x;
        let who = crate::sim::voices::who(&w.units[i]);
        w.sounds
            .emit_source(crate::audio::Sfx::MeleeHit, 1.0, x, w.w, who);
    }
    w.units[i].ninja.sub_state &= !SHURIKEN_MARK;
    w.units[i].stance.attack = 1.0;
    h::melee_cooldown(w, i);
    motion::apply(w, i, goal, dt);
    step_move::integrate(w, i, dt);
}
