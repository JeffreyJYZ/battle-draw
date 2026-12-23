//! The shared idle-roam helper `A.a` (`c3e6031.pretty.js:13729-13790`,
//! module 510) and Snake's weave helper `O` (`:21038-21053`, module 619).
//!
//! The bundle helper has no wall, water or mine check: it queries same-faction
//! bodies within `reach + own radius`, keeps only the same exact type (and same
//! group when grouped), and sums the unit vectors toward them. On the start of
//! a roam it draws `range(1, 3.5)` and either `atan2(sumY, sumX) + signed*0.6`
//! or `heading + signed*1.3`; on the stop it draws `range(1.5, 5)` scaled by
//! `0.25` when at least two neighbours were found. While roaming it advances
//! `wander += signed * 1.5 * dt` and writes the goal at `speed`.

use crate::sim::fmath::Det;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted `m(t, i, dt, speed, reach)` from module 510 (`:13741-13790`).
/// Returns the goal while roaming; `None` when the body is resting.
pub(super) fn wander(w: &mut World, i: usize, dt: f32, speed: f32, reach: f32) -> Option<Vec2> {
    let time = w.time;
    let until = w.units[i].roam_until;
    if time >= until {
        let start = !w.units[i].roaming;
        let (sx, sy, count) = neighbours(w, i, reach);
        w.units[i].roaming = start;
        if start {
            w.units[i].roam_until = time + w.rng.range(1.0, 3.5);
            w.units[i].wander = if count > 0 {
                sy.det_atan2(sx) + w.rng.signed() * 0.6
            } else {
                w.units[i].facing + 1.3 * w.rng.signed()
            };
        } else {
            let base = w.rng.range(1.5, 5.0);
            let scale = if count >= 2 { 0.25 } else { 1.0 };
            w.units[i].roam_until = time + base * scale;
        }
    }
    if w.units[i].roaming {
        w.units[i].wander += w.rng.signed() * 1.5 * dt;
        let a = w.units[i].wander;
        Some(Vec2 {
            x: a.det_cos() * speed,
            y: a.det_sin() * speed,
        })
    } else {
        None
    }
}

/// Extracted `grid.queryRadius` filter + inner loop (`:13746-13774`): live
/// same-faction bodies within `reach + radius[i]`, same exact def and same
/// cohort when grouped, summed as `(dx/d, dy/d)` toward each neighbour.
fn neighbours(w: &World, i: usize, reach: f32) -> (f32, f32, u32) {
    let me = &w.units[i];
    let limit = reach + me.radius;
    let limit2 = limit * limit;
    let g = me.cohort;
    let mut sx = 0.0f32;
    let mut sy = 0.0f32;
    let mut count = 0u32;
    for j in candidates(w, i, limit) {
        let other = &w.units[j];
        if j == i
            || !other.alive
            || other.team != me.team
            || other.def != me.def
            || (g >= 0 && other.cohort != g)
        {
            continue;
        }
        let dx = me.pos.x - other.pos.x;
        let dy = me.pos.y - other.pos.y;
        let d2 = dx * dx + dy * dy;
        if d2 > limit2 {
            continue;
        }
        let d = d2.sqrt();
        let d = if d == 0.0 { 0.001 } else { d };
        if d > limit {
            continue;
        }
        sx += dx / d;
        sy += dy / d;
        count += 1;
    }
    (sx, sy, count)
}

/// Candidate unit indices in the bundle's row-major cell order, or a full
/// index scan when no spatial grid has been built (unit tests and benches).
fn candidates(w: &World, i: usize, reach: f32) -> Vec<usize> {
    let mut out = Vec::new();
    if w.grid.is_empty() || w.grid_cell <= 0.0 {
        for k in 0..w.units.len() {
            if w.units[k].alive {
                out.push(k);
            }
        }
        return out;
    }
    let p = w.units[i].pos;
    let cols = (w.w / w.grid_cell).ceil() as usize + 1;
    let rows = (w.h / w.grid_cell).ceil() as usize + 1;
    let c0 = ((p.x - reach) / w.grid_cell).floor().max(0.0) as usize;
    let c1 = ((p.x + reach) / w.grid_cell)
        .ceil()
        .min(cols as f32 - 1.0)
        .max(0.0) as usize;
    let r0 = ((p.y - reach) / w.grid_cell).floor().max(0.0) as usize;
    let r1 = ((p.y + reach) / w.grid_cell)
        .ceil()
        .min(rows as f32 - 1.0)
        .max(0.0) as usize;
    for cy in r0..=r1 {
        for cx in c0..=c1 {
            if let Some(cell) = w.grid.get(cy * cols + cx) {
                out.extend_from_slice(cell);
            }
        }
    }
    out
}

/// Extracted Snake `O(t,i,dt)` (`:21038-21047`) plus its `_` rotation
/// (`:21048-21053`): advance the body's travelled distance by current speed,
/// rotate velocity by the clamped weave delta, record the new weave and rotate
/// the goal by it. `h.a` is module 376's `2 * PI` (`:10776`).
pub(super) fn snake_o(w: &mut World, i: usize, dt: f32, mut goal: Vec2) -> Vec2 {
    let u = &mut w.units[i];
    let speed = (u.vel.x * u.vel.x + u.vel.y * u.vel.y).sqrt();
    u.snake_travelled += speed * dt;
    let angle = 0.7
        * ((u.snake_travelled / (12.0 * u.radius)) * std::f32::consts::TAU + 1.7 * i as f32)
            .det_sin();
    let delta = (angle - u.snake_weave).clamp(-0.7, 0.7);
    let (dc, ds) = (delta.det_cos(), delta.det_sin());
    let (vx, vy) = (u.vel.x, u.vel.y);
    u.vel.x = vx * dc - vy * ds;
    u.vel.y = vx * ds + vy * dc;
    u.snake_weave = angle;
    let (gc, gs) = (angle.det_cos(), angle.det_sin());
    let (gx, gy) = (goal.x, goal.y);
    goal.x = gx * gc - gy * gs;
    goal.y = gx * gs + gy * gc;
    goal
}
