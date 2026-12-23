//! The Cheetah brain's top chain and its target decision
//! (`c3e6031.pretty.js:23193-23333`), split from [`super::cheetah`].

use super::charge_impl::{bite, charge, retreat};
use super::{
    SUB_BITE, SUB_CHARGE, SUB_COOLDOWN, SUB_LEAP, SUB_NONE, run_speed, seek, set_state, steer_to,
    walk_speed,
};
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::world::World;
use crate::types::Vec2;

/// The extracted brain chain: clear the goal, honour a stun and Flee, run the
/// sub-state switch, then the idle wander or the target decision.
pub(super) fn run(w: &mut World, i: usize, target: Option<usize>, _goal: Option<Vec2>, dt: f32) {
    w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };
    w.units[i].pathing = false;
    // The stun arm itself ran in `step::step`; here it only holds the body.
    if w.units[i].stun > 0.0 {
        return;
    }
    if w.units[i].state == state::FLEE {
        let speed = run_speed(w, i);
        let want = crate::sim::step_move::flee_goal(w, i, target, speed, dt);
        seek(w, i, want, dt);
        crate::sim::step_move::integrate(w, i, dt);
        return;
    }
    match w.units[i].cheetah.sub_state {
        SUB_LEAP => {
            // Mid-leap: the velocity set at takeoff carries the body untouched.
            crate::sim::step_move::integrate(w, i, dt);
            return;
        }
        SUB_CHARGE => {
            charge(w, i, dt);
            return;
        }
        SUB_BITE => {
            bite(w, i, dt);
            return;
        }
        SUB_COOLDOWN => {
            if w.time < w.units[i].cheetah.timer {
                retreat(w, i, target, dt);
                return;
            }
            w.units[i].cheetah.sub_state = SUB_NONE;
        }
        _ => {}
    }
    let Some(t) = target else {
        set_state(w, i, state::IDLE);
        match crate::sim::contact_reaction::wander::wander(w, i, dt, walk_speed(w, i), 40.0) {
            Some(want) => seek(w, i, want, dt),
            None => crate::sim::step_move::brake(w, i, dt),
        }
        crate::sim::step_move::integrate(w, i, dt);
        return;
    };
    decide(w, i, t, dt);
}

/// The pounce decision (`:23255-23332`): commit to a charge, or pick Alert
/// (hold, flank or chase) or Advance.
fn decide(w: &mut World, i: usize, t: usize, dt: f32) {
    let dx = w.units[t].pos.x - w.units[i].pos.x;
    let dy = w.units[t].pos.y - w.units[i].pos.y;
    let d = dx.det_hypot(dy).max(0.001);
    let los = crate::sim::giant_attack::line_clear(w, w.units[i].pos, w.units[t].pos);
    let fleeing = w.units[t].state == state::FLEE;
    let hx = w.units[t].facing.det_cos();
    let hy = w.units[t].facing.det_sin();
    // `T`: the target's heading points away from us.
    let away = -(dx * hx + dy * hy) / d <= -0.25;
    // `N`: far enough, not already hunting us, and we are not a long-alerted one.
    let no_commit = !fleeing
        && d > 170.0
        && w.units[t].target != Some(i)
        && !(w.units[i].state == state::ALERT && w.units[i].state_time > 12.0);
    // `P`: the target is closing on us.
    let closing = (w.units[t].vel.x * -dx + w.units[t].vel.y * -dy) / d > 30.0;
    // `I`: we are Alert and it is already close.
    let alert_near = w.units[i].state == state::ALERT && d <= 200.0;
    let crowd = friendly_density(w, t, 60.0) >= 4;
    if los
        && (away || !no_commit || (closing && alert_near))
        && (alert_near || (d <= if fleeing { 380.0 } else { 280.0 } && (fleeing || !crowd)))
    {
        start_charge(w, i, t);
        charge(w, i, dt);
        return;
    }
    if d <= 420.0 {
        set_state(w, i, state::ALERT);
        w.units[i].facing = dy.det_atan2(dx);
        if no_commit && !away && closing {
            crate::sim::step_move::brake(w, i, dt);
            crate::sim::step_move::integrate(w, i, dt);
            return;
        }
        if no_commit && !away {
            // A point 0.7 rad off the direct line, on the target's rear side,
            // 230..315 px out and clamped to the field (`:23316-23327`).
            let e = (-dy).det_atan2(-dx);
            let r = (-hy).det_atan2(-hx);
            let turn = crate::sim::motion::shortest_angle(r - e);
            let m = e + turn.signum() * turn.abs().min(0.7);
            let v = d.clamp(230.0, 315.0);
            let px = (w.units[t].pos.x + m.det_cos() * v).clamp(0.0, w.w);
            let py = (w.units[t].pos.y + m.det_sin() * v).clamp(0.0, w.h);
            steer_to(w, i, px, py, 120.0, dt);
            crate::sim::step_move::integrate(w, i, dt);
            return;
        }
        steer_to(w, i, w.units[t].pos.x, w.units[t].pos.y, 65.0, dt);
        crate::sim::step_move::integrate(w, i, dt);
        return;
    }
    set_state(w, i, state::ADVANCE);
    steer_to(w, i, w.units[t].pos.x, w.units[t].pos.y, 95.0, dt);
    crate::sim::step_move::integrate(w, i, dt);
}

/// Extracted charge entry (`:23297-23306`).
fn start_charge(w: &mut World, i: usize, t: usize) {
    w.units[i].cheetah.sub_state = SUB_CHARGE;
    w.units[i].cheetah.timer = w.time + 3.0;
    w.units[i].cheetah.last_victim = t as i32;
    w.units[i].cheetah.aim_x = w.units[t].generation;
    w.units[i].cheetah.aim_y = if w.rng.next_f32() < 0.35 { 1 } else { 0 };
    set_state(w, i, state::CHARGE);
    let x = w.units[i].pos.x;
    w.sounds.emit_source(
        crate::audio::Sfx::Charge,
        1.0,
        x,
        w.w,
        crate::sim::voices::who(&w.units[i]),
    );
}

/// Same-faction bodies within `reach` of the target, the target included, the
/// bundle's `grid.queryRadius(...) - 1 >= 3` (`:23281-23294`).
fn friendly_density(w: &World, t: usize, reach: f32) -> usize {
    let p = w.units[t].pos;
    let team = w.units[t].team;
    let r2 = reach * reach;
    w.units
        .iter()
        .filter(|u| {
            let dx = u.pos.x - p.x;
            let dy = u.pos.y - p.y;
            u.alive && u.team == team && dx * dx + dy * dy <= r2
        })
        .count()
}
