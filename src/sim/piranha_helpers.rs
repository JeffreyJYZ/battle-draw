//! The Piranha's school helpers `Ye`/`Ke` and the shore clamp `Xe`
//! (`c3e6031.pretty.js:5437-5513`), plus the shared reads its brain uses.
//!
//! `Ye` is separation from same-brush neighbours plus, off the target arms,
//! alignment and cohesion. `Ke` is the shore avoidance that steers away from
//! water's edge, scaled by how close the body is. Both walk the unit grid in
//! the bundle's `queryRadius` order and honour its 24-slot scratch cap.

use crate::sim::fmath::Det;
use crate::sim::world::World;
use crate::types::Vec2;

#[path = "piranha_shore.rs"]
mod shore_impl;
pub(super) use shore_impl::shore;

/// Which faction mask a query passes, the bundle's `r` argument: `x.e[me]`
/// for an enemy search, `1 << me` for a same-faction school.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mask {
    Hostile,
    SameTeam,
}

/// Extracted `d.b` (`:11554-11556`): write a state and reset its clock only on
/// a change, never touching the timer.
pub(super) fn set_state(w: &mut World, i: usize, s: u8) {
    if w.units[i].state != s {
        w.units[i].state = s;
        w.units[i].state_time = 0.0;
    }
}

pub(super) fn walk(w: &World, i: usize) -> f32 {
    crate::sim::defs::UNIT_DEFS[w.units[i].def]
        .walk_speed
        .unwrap_or(60.0)
}

pub(super) fn run_speed(w: &World, i: usize) -> f32 {
    crate::sim::defs::UNIT_DEFS[w.units[i].def]
        .run_speed
        .unwrap_or(100.0)
}

/// The steering every brain goal goes through: flock, then motion, then the
/// position step (`yt.c` after the brain).
pub(super) fn move_goal(w: &mut World, i: usize, goal: Vec2, dt: f32) {
    let goal = crate::sim::ai::steer(w, i, goal);
    crate::sim::motion::apply(w, i, goal, dt);
    crate::sim::step_move::integrate(w, i, dt);
}

/// Extracted `grid.queryRadius(units, x, y, radius, mask, out, cap)`
/// (`:3434-3464`): cells row-major from the top-left, items in insertion order,
/// dead bodies skipped, at most `cap` results. A world with no grid yet walks
/// the units in index order instead.
pub(super) fn query(
    w: &World,
    me: usize,
    centre: Vec2,
    radius: f32,
    mask: Mask,
    cap: usize,
) -> Vec<usize> {
    let mut out = Vec::with_capacity(cap);
    let team = w.units[me].team;
    let passes = |u: &crate::sim::unit::Unit| match mask {
        Mask::Hostile => u.team != team,
        Mask::SameTeam => u.team == team,
    };
    let r2 = radius * radius;
    if w.grid.is_empty() {
        for (j, u) in w.units.iter().enumerate() {
            if !u.alive || !passes(u) {
                continue;
            }
            let dx = u.pos.x - centre.x;
            let dy = u.pos.y - centre.y;
            if dx * dx + dy * dy <= r2 {
                out.push(j);
                if out.len() >= cap {
                    break;
                }
            }
        }
        return out;
    }
    let cols = (w.w / w.grid_cell).ceil() as usize + 1;
    let rows = (w.h / w.grid_cell).ceil() as usize + 1;
    let c0 = ((centre.x - radius) / w.grid_cell).floor().max(0.0) as usize;
    let c1 = ((centre.x + radius) / w.grid_cell)
        .ceil()
        .min(cols as f32 - 1.0) as usize;
    let r0 = ((centre.y - radius) / w.grid_cell).floor().max(0.0) as usize;
    let r1 = ((centre.y + radius) / w.grid_cell)
        .ceil()
        .min(rows as f32 - 1.0) as usize;
    for cy in r0..=r1 {
        for cx in c0..=c1 {
            let idx = cy * cols + cx;
            let Some(cell) = w.grid.get(idx) else {
                continue;
            };
            for &j in cell {
                let u = &w.units[j];
                if !u.alive || !passes(u) {
                    continue;
                }
                let dx = u.pos.x - centre.x;
                let dy = u.pos.y - centre.y;
                if dx * dx + dy * dy <= r2 {
                    out.push(j);
                    if out.len() >= cap {
                        return out;
                    }
                }
            }
        }
    }
    out
}

/// Extracted `Ye(t, i, e)` (`:5437-5477`): the school pair.
/// `avoid` is the bundle's `e`: when true only separation is summed; when
/// false alignment and cohesion follow the average neighbour.
pub(super) fn school(w: &World, i: usize, avoid: bool) -> (f32, f32) {
    let p = w.units[i].pos;
    let near = query(w, i, p, 75.0, Mask::SameTeam, 24);
    let (mut sep_x, mut sep_y) = (0.0f32, 0.0f32);
    let (mut align_x, mut align_y) = (0.0f32, 0.0f32);
    let (mut mid_x, mut mid_y) = (0.0f32, 0.0f32);
    let mut count = 0u32;
    for e in near {
        if e == i || w.units[e].def != w.units[i].def {
            continue;
        }
        let dx = p.x - w.units[e].pos.x;
        let dy = p.y - w.units[e].pos.y;
        let d = dx.det_hypot(dy);
        if d < 13.0 && d > 0.001 {
            let s = (13.0 - d) / 13.0;
            sep_x += (dx / d) * s;
            sep_y += (dy / d) * s;
        }
        let v = w.units[e].vel.x.det_hypot(w.units[e].vel.y);
        if v > 1.0 {
            align_x += w.units[e].vel.x / v;
            align_y += w.units[e].vel.y / v;
        }
        mid_x += w.units[e].pos.x;
        mid_y += w.units[e].pos.y;
        count += 1;
    }
    let (mut qx, mut qy) = (1.8 * sep_x, 1.8 * sep_y);
    if count > 0 && !avoid {
        let a = align_x.det_hypot(align_y);
        if a > 0.001 {
            qx += align_x / a;
            qy += align_y / a;
        }
        let n = count as f32;
        let ex = mid_x / n - p.x;
        let ey = mid_y / n - p.y;
        let e = ex.det_hypot(ey);
        if e > 0.001 {
            let s = 1.1 * (e / 75.0).min(1.0);
            qx += (ex / e) * s;
            qy += (ey / e) * s;
        }
    }
    (qx, qy)
}
