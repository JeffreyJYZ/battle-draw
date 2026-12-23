//! The Archer's aim helper `O` (`c3e6031.pretty.js:22418-22427`), its launch
//! closure (`:22361-22402`) and the bow-draw / volley schedule (`:22357-22415`).

use super::{AIM_CLAMP, DRAW_BASE};
use crate::audio::Sfx;
use crate::sim::defs::UNIT_DEFS;
use crate::sim::fmath::Det;
use crate::sim::projectile_def::{
    ARCHER_DAMAGE, ARCHER_DAMAGE_JITTER, ARCHER_SPEED_INTERCEPT, ARCHER_SPEED_SLOPE,
};
use crate::sim::world::{Projectile, World};
use crate::types::Vec2;

/// Extracted `1.7 * 0.85` (`:22400`): the shot's cooldown.
pub const SHOT_COOLDOWN: f32 = 1.7 * 0.85;
/// Extracted `1.3` (`:22376-22377`): the muzzle offset in body radii along aim.
const MUZZLE: f32 = 1.3;
/// Extracted `0.35` (`:22396`): the arrow's arc as a fraction of its travel.
const APEX: f32 = 0.35;
/// Extracted volley numbers (`:22407-22411`): join window and cadence.
const VOLLEY_JOIN: f32 = 0.35;
const VOLLEY_PERIOD: f32 = 1.7;
/// Extracted per-shot draw spread (`:22413`): `rng.range(0.9, 1.15)`.
const DRAW_JITTER: (f32, f32) = (0.9, 1.15);

/// `O` (`:22418-22427`): the target's position led by the arrow's flight time,
/// then clamped to `340 * 1.15` from the shooter. `c` is the current distance.
pub(super) fn lead(w: &World, i: usize, t: usize, c: f32) -> Vec2 {
    let flight = ARCHER_SPEED_INTERCEPT + c * ARCHER_SPEED_SLOPE;
    let tp = w.units[t].pos;
    let tv = w.units[t].vel;
    let mut mx = tp.x + tv.x * flight;
    let mut my = tp.y + tv.y * flight;
    let sp = w.units[i].pos;
    let rx = mx - sp.x;
    let ry = my - sp.y;
    let a = rx.det_hypot(ry);
    if a > AIM_CLAMP {
        mx = sp.x + (rx / a) * AIM_CLAMP;
        my = sp.y + (ry / a) * AIM_CLAMP;
    }
    Vec2 { x: mx, y: my }
}

/// The draw timer, the shot and the volley schedule (`:22357-22415`). It runs
/// after the aim and face writes and before the goal is applied.
pub(super) fn tick(w: &mut World, i: usize) {
    if w.units[i].archer.draw > 0.0 {
        if w.time >= w.units[i].archer.draw {
            w.units[i].archer.draw = 0.0;
            fire(w, i);
        }
        return;
    }
    // `if (u.cooldown[i] > 0) return` (`:22404`).
    if w.units[i].cooldown > 0.0 {
        return;
    }
    // Extracted per-slot phase (`:22405`): `((0.618034 * i) % 1) * 0.2`.
    let j = (0.618034 * i as f32).det_fmod(1.0) * 0.2;
    let g = w.units[i].cohort;
    let grouped = g >= 0 && w.cohorts.get(g as usize).is_some_and(|c| c.size > 1);
    if grouped {
        let (at, ready) = {
            let c = &w.cohorts[g as usize];
            (c.volley_at, c.volley_ready)
        };
        if at - w.time >= VOLLEY_JOIN {
            // Join the volley already scheduled for this cohort.
            w.units[i].archer.draw = at + j;
        } else if w.time >= ready {
            // Start the next volley and reserve its window.
            let at = w.time + DRAW_BASE;
            let c = &mut w.cohorts[g as usize];
            c.volley_at = at;
            c.volley_ready = at + VOLLEY_PERIOD;
            w.units[i].archer.draw = at + j;
        }
    } else {
        w.units[i].archer.draw = w.time + DRAW_BASE * w.rng.range(DRAW_JITTER.0, DRAW_JITTER.1);
    }
    if w.units[i].archer.draw > 0.0 {
        emit(w, i, Sfx::BowDraw);
    }
}

/// The launch closure (`:22361-22402`): a scattered arrow from the drawn
/// muzzle, with the bundle's own damage, arc, alight copy, sound and cooldown.
pub(super) fn fire(w: &mut World, i: usize) {
    let sp = w.units[i].pos;
    let aim = w.units[i].archer.aim;
    let ex = aim.x - sp.x;
    let ey = aim.y - sp.y;
    let o = ex.det_hypot(ey);
    let o = if o == 0.0 { 1.0 } else { o };
    let morale = w.units[i].morale;
    let speed = w.units[i].vel.x.det_hypot(w.units[i].vel.y);
    let walk = UNIT_DEFS[w.units[i].def].walk_speed.unwrap_or(1.0);
    // Extracted scatter radius (`:22367-22372`): `(0.05*dist + 5) *
    // (1 - morale + 1 + speed/walkSpeed)`.
    let scale = 1.0 - morale + 1.0 + speed / walk;
    let scatter = (0.05 * o + 5.0) * scale;
    let h = aim.x + w.rng.tri() * scatter;
    let f = aim.y + w.rng.tri() * scatter;
    let m = w.units[i].radius;
    let v = sp.x + (ex / o) * m * MUZZLE;
    let y = sp.y + (ey / o) * m * MUZZLE;
    // Flight time `k = A + w*S` over the post-scatter travel `w` (`:22378-22379`).
    let dist = (h - v).det_hypot(f - y);
    let k = ARCHER_SPEED_INTERCEPT + dist * ARCHER_SPEED_SLOPE;
    let damage = ARCHER_DAMAGE + ARCHER_DAMAGE_JITTER * w.rng.signed();
    w.projectiles.push(Projectile {
        pos: Vec2 { x: v, y },
        vel: Vec2 {
            x: (h - v) / k,
            y: (f - y) / k,
        },
        damage,
        team: w.units[i].team,
        alive: true,
        life: k,
        max_life: k,
        apex: APEX * dist,
        alight: w.units[i].kindled,
        owner: i as i32,
        penetration: 1.0,
        passed: -1,
        scale: 1.0,
        ..Projectile::default()
    });
    emit(w, i, Sfx::Bow);
    w.units[i].stance.attack = 1.0;
    w.units[i].cooldown = SHOT_COOLDOWN;
    w.stats.shots += 1;
}

/// `t.sounds.emit(kind, u.x[i], u.y[i], 1, u.type[i])`.
fn emit(w: &mut World, i: usize, sfx: Sfx) {
    let pos = w.units[i].pos;
    let who = crate::sim::voices::who(&w.units[i]);
    w.sounds.emit_source(sfx, 1.0, pos.x, w.w, who);
}
