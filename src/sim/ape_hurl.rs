//! The Ape's hurl of a light body (`c3e6031.pretty.js:17677-17770`): the
//! eligibility `Q`, the pick with barrel preference, the approach `$`, the hold
//! `et` and the launch `nt`.

use super::{HURL_TIME, SUB_HURL_HOLD, clear_perch, is_current, move_goal, set_state};
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted `Q(t,i,e)` (`:17677-17691`): a live, ground-bound, un-hurled body
/// that is a Barrel, or a light enemy non-prop under 0.8 mass.
fn eligible(w: &World, i: usize, e: usize) -> bool {
    let o = &w.units[e];
    if o.hp <= 0.0 || o.hurled || o.airborne() || o.stance.climb > 0.0 {
        return false;
    }
    let name = &crate::sim::defs::UNIT_DEFS[o.def].name;
    name == "Barrel"
        || (!o.is_prop()
            && o.team != w.units[i].team
            && crate::sim::motion::motion_for(o.def).mass < 0.8)
}

/// Extracted pick (`:17599-17625`): best score `(Barrel ? 2 : 0) - 0.01 * gap`
/// among bodies whose edge gap is at most 90 px.
pub(super) fn pick(w: &World, i: usize) -> Option<usize> {
    let p = w.units[i].pos;
    let reach = w.units[i].radius + 90.0;
    let mut best = None;
    let mut best_score = f32::NEG_INFINITY;
    for e in 0..w.units.len() {
        if e == i || !eligible(w, i, e) {
            continue;
        }
        let q = w.units[e].pos;
        let d = (q.x - p.x).det_hypot(q.y - p.y);
        if d > reach {
            continue;
        }
        let gap = d - w.units[i].radius - w.units[e].radius;
        if gap > 90.0 {
            continue;
        }
        let barrel = if crate::sim::defs::UNIT_DEFS[w.units[e].def].name == "Barrel" {
            2.0
        } else {
            0.0
        };
        let score = barrel - 0.01 * gap;
        if score > best_score {
            best_score = score;
            best = Some(e);
        }
    }
    best
}

/// Extracted `$` (`:17692-17712`): walk the victim down, then start the hold.
pub(super) fn aim(w: &mut World, i: usize, target: Option<usize>, dt: f32) -> bool {
    let v = w.units[i].ape.victim;
    if target.is_none()
        || !is_current(w, v, w.units[i].ape.aim_gen)
        || !eligible(w, i, v as usize)
        || super::enemy_near(w, i, 60.0, Some(v as usize))
    {
        w.units[i].sub_state = 0;
        return false;
    }
    let e = v as usize;
    let dx = w.units[e].pos.x - w.units[i].pos.x;
    let dy = w.units[e].pos.y - w.units[i].pos.y;
    let d = dx.det_hypot(dy).max(0.001);
    if d > w.units[i].radius + w.units[e].radius + 4.0 {
        set_state(w, i, state::ADVANCE);
        let speed = super::run_speed(w, i);
        let goal = Vec2 {
            x: (dx / d) * speed,
            y: (dy / d) * speed,
        };
        w.units[i].facing = dy.det_atan2(dx);
        move_goal(w, i, goal, dt);
        return true;
    }
    w.units[i].sub_state = SUB_HURL_HOLD;
    w.units[i].timer = w.time + HURL_TIME;
    w.units[e].hurled = true;
    clear_perch(w, e);
    hold_arm(w, i, target, dt);
    true
}

/// Extracted `tt` (`:17713-17718`): the held victim, if the slot is current.
fn held(w: &World, i: usize) -> i32 {
    if w.units[i].sub_state != SUB_HURL_HOLD {
        return -1;
    }
    let v = w.units[i].ape.victim;
    if is_current(w, v, w.units[i].ape.aim_gen) && w.units[v as usize].hurled {
        v
    } else {
        -1
    }
}

/// Extracted `et` (`:17719-17764`): pin the victim in front, raise the arc,
/// then launch on the timer. Returns whether the brain should stop.
pub(super) fn hold_arm(w: &mut World, i: usize, target: Option<usize>, dt: f32) -> bool {
    let v = held(w, i);
    if v < 0
        || w.units[i].airborne()
        || w.units[i].hp <= 0.0
        || target.is_none()
        || w.units[i].stun > 0.6
    {
        cancel(w, i);
        return false;
    }
    let e = target.unwrap();
    let (x, y, r, heading, gvx, gvy) = {
        let u = &w.units[i];
        (u.pos.x, u.pos.y, u.radius, u.facing, u.vel.x, u.vel.y)
    };
    set_state(w, i, state::ENGAGE);
    w.units[i].facing = (w.units[e].pos.y - y).det_atan2(w.units[e].pos.x - x);
    let progress = (1.0 - (w.units[i].timer - w.time) / HURL_TIME).min(1.0);
    let vi = v as usize;
    {
        let u = &mut w.units[vi];
        u.pos.x = x + heading.det_cos() * r * 0.2;
        u.pos.y = y - 1.0;
        u.vel.x = gvx;
        u.vel.y = gvy;
        u.z = 3.1 * r * (1.6 * progress).min(1.0);
        u.vz = 0.0;
        u.anim.fx.spin = 0.0;
        u.stun = u.stun.max(0.3);
    }
    if w.time >= w.units[i].timer {
        launch(w, i, vi, e);
    }
    super::hold(w, i, dt);
    true
}

/// Extracted launch (`:17743-17761`): aim the victim at the target with a
/// clamped lead, solve its arc, and stamp the Ape's clocks.
fn launch(w: &mut World, i: usize, v: usize, e: usize) {
    let who = crate::sim::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::Throw, 1.5, w.units[i].pos.x, w.w, who);
    w.units[i].sub_state = 0;
    let o = w.units[v].pos.x - w.units[e].pos.x;
    let c = w.units[v].pos.y - w.units[e].pos.y;
    let l = ((o).det_hypot(c) / 280.0).clamp(0.4, 1.0);
    let h = o + w.units[v].vel.x * l;
    let f = c + w.units[v].vel.y * l;
    let time = w.time;
    {
        let u = &mut w.units[v];
        u.vel.x = h / l;
        u.vel.y = f / l;
        u.vz = (0.5 * crate::sim::toss::GRAVITY * l * l - u.z) / l;
        u.stun = u.stun.max(l + 0.4);
    }
    crate::sim::anim::fx::arm_throw(&mut w.units[v], h, l, time);
    w.units[i].fired_at = time;
    w.units[i].ape.next_throw = time + 4.0 * w.rng.range(0.8, 1.2);
    w.units[i].cooldown = w.units[i].cooldown.max(0.5);
}

/// Extracted `nt` (`:17765-17770`): drop the hold, leaving the victim at least
/// 1 px up so gravity brings it down.
pub(super) fn cancel(w: &mut World, i: usize) {
    let v = held(w, i);
    w.units[i].sub_state = 0;
    if v < 0 {
        return;
    }
    let vi = v as usize;
    w.units[vi].hurled = false;
    w.units[vi].z = w.units[vi].z.max(1.0);
}
