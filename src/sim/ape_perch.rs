//! The Ape's perch arm (`c3e6031.pretty.js:17806-17937`): give the tree up
//! when a foe crowds it, drop after a long hold, and leap onto a nearby enemy
//! once it is up in the canopy.

use super::{LEAP_UP, SUB_LAND, clear_perch};
use crate::sim::fmath::Det;
use crate::sim::world::World;

/// Extracted `at` (`:17806-17937`). Returns true while the perch owns the body.
/// The climbing/descending ramp itself is the stance pass's; this port adds the
/// leap and the give-up clock the pass does not carry.
pub(super) fn check(w: &mut World, i: usize, target: Option<usize>, dt: f32) -> bool {
    let _ = dt;
    if w.units[i].stance.perch == 0 {
        return false;
    }
    if w.units[i].stance.climb < 1.0 {
        return true;
    }
    if w.units[i].timer <= 0.0 {
        w.units[i].timer = w.time;
    }
    let held = w.time - w.units[i].timer;
    if (target.is_some() && held > 6.0) || held > 25.0 {
        // `timer = -1` starts the descent; the pass descends once perch is 0.
        w.units[i].timer = -1.0;
        w.units[i].stance.perch = 0;
        return true;
    }
    if let Some(e) = nearby(w, i) {
        leap(w, i, e);
    }
    true
}

/// Extracted `:17881-17911`: the nearest live ground enemy within
/// `45 + own radius + its radius`, props and climbers skipped.
fn nearby(w: &World, i: usize) -> Option<usize> {
    let p = w.units[i].pos;
    let mut best = None;
    let mut best_d = f32::INFINITY;
    for (k, o) in w.units.iter().enumerate() {
        if k == i
            || o.hp <= 0.0
            || o.airborne()
            || o.stance.climb > 0.0
            || o.is_prop()
            || o.team == w.units[i].team
        {
            continue;
        }
        let gap = (o.pos.x - p.x).det_hypot(o.pos.y - p.y) - w.units[i].radius - o.radius;
        if gap < 45.0 && gap < best_d {
            best_d = gap;
            best = Some(k);
        }
    }
    best
}

/// Extracted `:17912-17933`: a ballistic intercept at the target, entered as
/// the landing sub-state so the touchdown slams.
fn leap(w: &mut World, i: usize, e: usize) {
    let climb = w.units[i].stance.climb;
    let z = 23.0 * climb;
    let g = crate::sim::toss::GRAVITY;
    let air = (LEAP_UP + (14400.0 + 2.0 * g * z).sqrt()) / g;
    let (x, y) = (w.units[i].pos.x, w.units[i].pos.y);
    let lx = w.units[e].pos.x + w.units[e].vel.x * air - x;
    let ly = w.units[e].pos.y + w.units[e].vel.y * air - y;
    clear_perch(w, i);
    w.units[i].z = z;
    w.units[i].vz = LEAP_UP;
    w.units[i].vel.x = lx / air;
    w.units[i].vel.y = ly / air;
    w.units[i].facing = ly.det_atan2(lx);
    w.units[i].sub_state = SUB_LAND;
    w.units[i].ape.victim = e as i32;
    w.units[i].ape.aim_gen = w.units[e].generation;
    w.units[i].target = Some(e);
    w.units[i].conceal.target_gen = w.units[e].generation;
    let who = crate::sim::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::ChestBeat, 0.6, x, w.w, who);
}
