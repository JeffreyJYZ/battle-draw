//! The Piranha's wet brain (`c3e6031.pretty.js:5296-5434`): the target search
//! with its victim lock, the contact bite, the Charge chase, the frozen-prey
//! seek and the schooling wander.

use super::ENGAGE_PAD;
use super::FULL_HP_RANGE;
use super::SCAN_CAP;
use super::SEARCH_RADIUS;
use super::helpers::{Mask, move_goal, query, run_speed, school, set_state, shore, walk};
use crate::sim::damage;
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::world::World;
use crate::types::Vec2;

pub(super) fn run(w: &mut World, i: usize, dt: f32) {
    // `(u.goalX[i] = 0, u.goalY[i] = 0, u.face[i] = NaN)` (`:5258-5260`): the
    // goal is cleared; the face write has no counterpart for NaN here, so a
    // branch that writes no angle leaves `facing` as it was.
    w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };
    if !damage::wet(w, i) {
        super::stranded_impl::run(w, i, dt);
        move_goal(w, i, Vec2 { x: 0.0, y: 0.0 }, dt);
        return;
    }
    // `u.timer[i] = 0` (`:5296`) on every wet tick.
    w.units[i].timer = 0.0;
    if w.units[i].stun > 0.0 {
        w.units[i].facing = w.units[i].piranha.heading;
        move_goal(w, i, Vec2 { x: 0.0, y: 0.0 }, dt);
        return;
    }
    let e = choose_target(w, i);
    let (nx, ny, speed);
    if e >= 0 {
        let e = e as usize;
        let dx = w.units[e].pos.x - w.units[i].pos.x;
        let dy = w.units[e].pos.y - w.units[i].pos.y;
        let d = {
            let len = dx.det_hypot(dy);
            if len == 0.0 { 0.001 } else { len }
        };
        if d <= w.units[i].radius + w.units[e].radius + ENGAGE_PAD {
            set_state(w, i, state::ENGAGE);
            w.units[i].facing = dy.det_atan2(dx);
            if w.units[i].cooldown <= 0.0 {
                super::bite_impl::run(w, i, e);
            }
            // Engaging keeps a half-walk goal toward the victim (`:5369-5370`).
            let s = walk(w, i) * 0.5;
            move_goal(
                w,
                i,
                Vec2 {
                    x: (dx / d) * s,
                    y: (dy / d) * s,
                },
                dt,
            );
            return;
        }
        set_state(w, i, state::CHARGE);
        let (sx, sy) = school(w, i, true);
        let (kx, ky, _) = shore(w, i, 1.0);
        nx = dx / d + sx + kx;
        ny = dy / d + sy + ky;
        speed = run_speed(w, i);
    } else if let Some(s) = frozen_prey(w, i) {
        set_state(w, i, state::ADVANCE);
        let (sx, sy) = school(w, i, true);
        let a = (w.units[i].pos.y - w.units[s].pos.y)
            .det_atan2(w.units[i].pos.x - w.units[s].pos.x)
            + 0.9;
        nx = w.units[s].pos.x + 14.0 * a.det_cos() - w.units[i].pos.x + 10.0 * sx;
        ny = w.units[s].pos.y + 14.0 * a.det_sin() - w.units[i].pos.y + 10.0 * sy;
        speed = 1.3 * walk(w, i);
    } else {
        set_state(w, i, state::ADVANCE);
        let (sx, sy) = school(w, i, false);
        w.units[i].wander += 3.0 * w.rng.signed() * dt;
        let l = w.units[i].vel.x.det_hypot(w.units[i].vel.y);
        let (hx, hy) = if l > 1.0 {
            (w.units[i].vel.x / l, w.units[i].vel.y / l)
        } else {
            (
                w.units[i].piranha.heading.det_cos(),
                w.units[i].piranha.heading.det_sin(),
            )
        };
        let (kx, ky, k) = shore(w, i, 4.0);
        let damp = 1.0 - 0.8 * k;
        let wander = w.units[i].wander;
        nx = (hx + sx + 0.35 * wander.det_cos()) * damp + kx;
        ny = (hy + sy + 0.35 * wander.det_sin()) * damp + ky;
        speed = walk(w, i)
            * (1.0 + 0.25 * (0.7 * w.time + 1.7 * i as f32).det_sin())
            * (1.0 - 0.35 * k);
    }
    let g = {
        let len = nx.det_hypot(ny);
        if len == 0.0 { 0.001 } else { len }
    };
    move_goal(
        w,
        i,
        Vec2 {
            x: (nx / g) * speed,
            y: (ny / g) * speed,
        },
        dt,
    );
}

/// The victim lock and search (`:5298-5333`): keep a live, wet, same-generation
/// victim unless this is a six-tick rescan; otherwise take the nearest wet enemy
/// inside its gate.
fn choose_target(w: &mut World, i: usize) -> i32 {
    let last = w.units[i].piranha.last_victim;
    let held = last >= 0 && {
        let n = last as usize;
        n < w.units.len()
            && w.units[n].alive
            && w.units[n].generation == w.units[i].piranha.aim_gen
            && damage::wet(w, n)
    };
    if held && !(w.tick + i as u64).is_multiple_of(6) {
        return last;
    }
    let p = w.units[i].pos;
    let near = query(w, i, p, SEARCH_RADIUS, Mask::Hostile, SCAN_CAP);
    let mut best = -1i32;
    let mut best_d = f32::INFINITY;
    for n in near {
        if w.units[n].hp <= 0.0 || !damage::wet(w, n) {
            continue;
        }
        let d = (w.units[n].pos.x - p.x).det_hypot(w.units[n].pos.y - p.y);
        let gate = if w.units[n].hp < w.units[n].max_hp {
            SEARCH_RADIUS
        } else {
            FULL_HP_RANGE
        };
        if d > gate || d >= best_d {
            continue;
        }
        best = n as i32;
        best_d = d;
    }
    w.units[i].piranha.last_victim = best;
    if best >= 0 {
        w.units[i].piranha.aim_gen = w.units[best as usize].generation;
    }
    best
}

/// The frozen-prey arm (`:5377-5407`): with ice on the map, the nearest living
/// grounded enemy frozen on this Piranha's own pond within 220.
fn frozen_prey(w: &mut World, i: usize) -> Option<usize> {
    if w.ice.cells() == 0 {
        return None;
    }
    let pond = w.water.pond_at(w.units[i].pos);
    let p = w.units[i].pos;
    let near = query(w, i, p, 220.0, Mask::Hostile, SCAN_CAP);
    let mut best = -1i32;
    let mut best_d = f32::INFINITY;
    for n in near {
        let u = &w.units[n];
        if u.hp <= 0.0
            || u.z > 0.0
            || !w.ice.frozen_at(u.pos, &w.water)
            || w.water.pond_at(u.pos) != pond
        {
            continue;
        }
        let d = (u.pos.x - p.x).det_hypot(u.pos.y - p.y);
        if d < best_d {
            best_d = d;
            best = n as i32;
        }
    }
    w.units[i].piranha.last_victim = best;
    if best >= 0 {
        w.units[i].piranha.aim_gen = w.units[best as usize].generation;
    }
    if best >= 0 { Some(best as usize) } else { None }
}
