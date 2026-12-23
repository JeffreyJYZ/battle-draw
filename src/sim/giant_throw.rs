//! The Giant's throw: sub-state `j = 2` (`c3e6031.pretty.js:21431-21464`,
//! `:21637-21704`), from grabbing a nearby body to launching it.
//!
//! The search opens once a target is `70 + x`..`260` px away, `nextThrow` has
//! come round and the line is clear (`:21637-21645`). It takes the best body
//! within 110 px of the Giant's edge (`:21643-21685`): a Barrel or Frog scores
//! above a light body, and only those two may be farther than 22 px (`:21680`).
//! This port has neither as a unit, so a light enemy is the only candidate.
//! Within 22 px the Giant grabs it (`:21690-21699`), otherwise it walks at it
//! (`:21700-21703`).
//!
//! The hold runs `_ = 0.7 s` while the body rides in front of the Giant
//! (`:21831-21843`), then it is thrown at the target with
//! `l = clamp(dist / 300, 0.45, 1.1)`: velocity along the aim, `vz` solved so the
//! arc comes down on the target's line under `g = 900`, stun `l + 0.4`, and the
//! Giant's `firedAt`/`nextThrow`/cooldown stamped (`:21439-21462`). The landing
//! collision is in [`crate::sim::toss`] (`:11392-11422`).

use crate::sim::fmath::Det;
use crate::sim::giant_swing::{CLUB_REACH, SWING_REACH};
use crate::sim::motion;
use crate::sim::step_move;
use crate::sim::toss;
use crate::sim::world::World;
use crate::types::Vec2;

use super::{PHASE_NONE, PHASE_THROW};

#[path = "giant_throw_pick.rs"]
mod pick;

use pick::best_candidate;
pub use pick::line_clear;

/// Extracted `_ = 0.7` (`:21337`): the throw's wind-up.
pub const THROW_TIME: f32 = 0.7;
/// Extracted `T = 0.35` (`:21339`): how long the pose's follow-through lasts.
pub const FOLLOW: f32 = 0.35;
/// Extracted search reach `110` (`:21685`), grab gap `22` (`:21690`) and the
/// range the throw branch opens at (`:21638-21640`).
pub const QUERY: f32 = 110.0;
pub const CONTACT: f32 = 22.0;
pub const MIN_RANGE: f32 = 70.0;
pub const MAX_RANGE: f32 = 260.0;
/// Extracted `nextThrow` (`:21419`, `:21460`): `5 * range(0.8, 1.2)`.
pub const THROW_WAIT: f32 = 5.0;
/// Extracted `l` clamp and the distance it divides (`:21446-21449`).
pub const ARC_MIN: f32 = 0.45;
pub const ARC_MAX: f32 = 1.1;
pub const ARC_DIST: f32 = 300.0;
/// Extracted post-throw cooldown floor (`:21461`).
pub const THROW_COOLDOWN: f32 = 0.6;
/// The throw branch of the brain (`:21637-21704`). Starts or drives a throw.
pub fn search(w: &mut World, i: usize, target: Option<usize>, dt: f32) -> bool {
    if w.units[i].giant.next_throw == 0.0 {
        // The bundle seeds this at spawn (`init`, `:21419`); spawn carries no
        // RNG here, so the first Giant tick does it.
        w.units[i].giant.next_throw = w.time + THROW_WAIT * w.rng.next_f32();
    }
    // The bundle's Flee arm returns before the throw branch (`:21569`).
    if w.units[i].state == crate::sim::state::FLEE {
        return false;
    }
    let Some(e) = target else {
        return false;
    };
    let (gx, gy, gr, role, due) = {
        let u = &w.units[i];
        (u.pos.x, u.pos.y, u.radius, u.giant.role, u.giant.next_throw)
    };
    let p = w.units[e].pos;
    let dx = p.x - gx;
    let dy = p.y - gy;
    let d = dx.det_hypot(dy).max(0.001);
    let reach =
        gr + w.units[e].radius + 0.8 * (SWING_REACH + if role > 0 { CLUB_REACH } else { 0.0 });
    if !(d > MIN_RANGE + reach && d < MAX_RANGE && w.time >= due) {
        return false;
    }
    if !line_clear(w, Vec2 { x: gx, y: gy }, p) {
        return false;
    }
    let Some(v) = best_candidate(w, i) else {
        return false;
    };
    let vp = w.units[v].pos;
    let vd = (vp.x - gx).det_hypot(vp.y - gy).max(0.001);
    if vd - gr - w.units[v].radius <= CONTACT {
        let g = &mut w.units[i].giant;
        g.phase = PHASE_THROW;
        g.held = Some(v);
        g.timer = w.time + THROW_TIME;
        g.aim = vp;
        // Extracted `c.r(u, e)` (`:21698`): the grabbed body loses its perch.
        w.units[v].hurled = true;
        w.units[v].stance.climb = 0.0;
        return true;
    }
    let speed = crate::sim::defs::UNIT_DEFS[w.units[i].def]
        .walk_speed
        .unwrap_or(60.0);
    let want = Vec2 {
        x: (vp.x - gx) / vd * speed,
        y: (vp.y - gy) / vd * speed,
    };
    motion::apply(w, i, want, dt);
    w.units[i].facing = (vp.y - gy).det_atan2(vp.x - gx);
    step_move::integrate(w, i, dt);
    true
}

/// One tick of the hold (`:21831-21843`), then the launch (`:21439-21462`).
pub fn run(w: &mut World, i: usize, target: Option<usize>, dt: f32) -> bool {
    let Some(v) = w.units[i].giant.held else {
        w.units[i].giant.phase = PHASE_NONE;
        return false;
    };
    let valid = v < w.units.len()
        && w.units[v].alive
        && w.units[v].hp > 0.0
        && w.units[v].hurled
        && target.is_some();
    if !valid {
        release(w, v);
        w.units[i].giant.phase = PHASE_NONE;
        w.units[i].giant.held = None;
        return false;
    }
    let e = target.unwrap();
    let (gx, gy, gr, heading) = {
        let u = &w.units[i];
        (u.pos.x, u.pos.y, u.radius, u.facing)
    };
    let tp = w.units[e].pos;
    w.units[i].facing = (tp.y - gy).det_atan2(tp.x - gx);
    // The carry (`:21835-21843`): the body rides in front of the Giant, on the
    // rising arc, sharing its velocity, stunned.
    let progress = (1.0 - (w.units[i].giant.timer - w.time) / THROW_TIME).clamp(0.0, 1.0);
    let (gvx, gvy) = {
        let g = &w.units[i];
        (g.vel.x, g.vel.y)
    };
    {
        let u = &mut w.units[v];
        u.pos.x = gx + heading.det_cos() * gr * 0.15;
        u.pos.y = gy - 1.0;
        u.vel.x = gvx;
        u.vel.y = gvy;
        u.z = 2.85 * gr * (1.4 * progress).min(1.0);
        u.vz = 0.0;
        u.stun = u.stun.max(0.3);
    }
    if w.time < w.units[i].giant.timer {
        step_move::brake(w, i, dt);
        step_move::integrate(w, i, dt);
        return true;
    }
    launch(w, i, v, e);
    step_move::brake(w, i, dt);
    step_move::integrate(w, i, dt);
    true
}

/// The launch itself (`:21439-21462`, `Throw` emitted at `c3:21441`), from the aim point to the body.
fn launch(w: &mut World, i: usize, v: usize, e: usize) {
    let who = crate::sim::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::Throw, 2.0, w.units[i].pos.x, w.w, who);
    let o = w.units[e].pos.x - w.units[v].pos.x;
    let r = w.units[e].pos.y - w.units[v].pos.y;
    let l = (o.det_hypot(r) / ARC_DIST).clamp(ARC_MIN, ARC_MAX);
    let d = o + w.units[e].vel.x * l;
    let f = r + w.units[e].vel.y * l;
    {
        let u = &mut w.units[v];
        u.vel.x = d / l;
        u.vel.y = f / l;
        // `vz = (0.5 * g * l^2 - z) / l`: the arc that lands `l` seconds out.
        u.vz = (0.5 * toss::GRAVITY * l * l - u.z) / l;
        u.stun = u.stun.max(l + 0.4);
        crate::sim::anim::fx::arm_throw(u, d, l, w.time);
    }
    let next = w.time + THROW_WAIT * w.rng.range(0.8, 1.2);
    let g = &mut w.units[i].giant;
    g.phase = PHASE_NONE;
    g.held = None;
    g.fired_at = w.time;
    g.next_throw = next;
    w.units[i].cooldown = w.units[i].cooldown.max(THROW_COOLDOWN);
}

/// `Y` (`:21880-21888`) for a lost throw: clear the flag and leave the body at
/// least 1 px up, so gravity brings it down.
fn release(w: &mut World, v: usize) {
    if v >= w.units.len() {
        return;
    }
    w.units[v].hurled = false;
    w.units[v].z = w.units[v].z.max(1.0);
}
