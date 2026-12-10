//! The Dragon's flight: the wind-up, the airborne hold and the circling.
//!
//! Extracted from the Dragon's brain (`c3e6031.pretty.js:1563-1655`):
//!
//! - the wind-up runs 0.6 s, lifting the body on `D * e²` to `D = 45` while it
//!   flies at its aim at walk speed (`:1571-1585`);
//! - the airborne hold keeps `z = D`; role 2/3 circle the target at full speed
//!   while correcting toward a 110 px ring, and when their hang timer ends they
//!   re-aim at `2.5` radii from it and become role 0 (`:1587-1623`);
//! - roles 0/1 chase the aim at `min(maxSpeed, 2.5 * gap)` and start the
//!   descent once within 20 px of it (`:1624-1648`).
//!
//! The descent and landing are [`super::landing`].

use super::{LEAP_HEIGHT, MELEE_REACH, WINDUP};
use crate::sim::fmath::Det;
use crate::sim::motion;
use crate::sim::step_move;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted `3.2` on a circling leap (`:1583`): the airborne hold.
pub const HANG: f32 = 3.2;
/// Extracted `110` (`:1602`): the radius a circling leap holds from its target.
const CIRCLE_HOLD: f32 = 110.0;

/// One tick of a leap phase. The caller runs it only while
/// [`Dragon::in_leap`](super::Dragon::in_leap).
pub fn run(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    let goal = match w.units[i].dragon.phase {
        super::PHASE_WINDUP => wind_up(w, i),
        super::PHASE_AIR => air(w, i, target),
        super::PHASE_DESCEND => super::landing::descend(w, i),
        _ => None,
    };
    if let Some(g) = goal {
        motion::apply(w, i, g, dt);
    }
    step_move::integrate(w, i, dt);
}

/// Extracted `:1571-1585`: `z = D * e²` over the 0.6 s wind-up, flying at the
/// aim at walk speed; at the end a circling leap raises its hang timer.
fn wind_up(w: &mut World, i: usize) -> Option<Vec2> {
    let time = w.time;
    let remaining = (w.units[i].dragon.timer - time).max(0.0);
    let e = 1.0 - remaining / WINDUP;
    w.units[i].z = LEAP_HEIGHT * e * e;
    w.units[i].vz = 0.0;
    let aim = w.units[i].aim;
    let p = w.units[i].pos;
    let (dx, dy) = (aim.x - p.x, aim.y - p.y);
    let h = dx.det_hypot(dy).max(0.001);
    w.units[i].facing = dy.det_atan2(dx);
    if time >= w.units[i].dragon.timer {
        w.units[i].dragon.phase = super::PHASE_AIR;
        if w.units[i].dragon.role >= 2 {
            let hang = HANG * w.rng.range(0.85, 1.15);
            w.units[i].dragon.timer = time + hang;
        }
    }
    let walk = walk_speed(w, i);
    Some(Vec2 {
        x: dx / h * walk,
        y: dy / h * walk,
    })
}

/// Extracted `:1587-1649`: held at `z = D`; role 2/3 circle the target until
/// the hang timer, then re-aim at `2.5` radii from it; roles 0/1 chase the aim
/// and descend once within 20 px of it.
fn air(w: &mut World, i: usize, target: Option<usize>) -> Option<Vec2> {
    let time = w.time;
    w.units[i].z = LEAP_HEIGHT;
    w.units[i].vz = 0.0;
    let aim = w.units[i].aim;
    let p = w.units[i].pos;
    let (dx, dy) = (aim.x - p.x, aim.y - p.y);
    let h = dx.det_hypot(dy).max(0.001);
    let max = motion::motion_for(w.units[i].def).max_speed;
    let role = w.units[i].dragon.role;
    let circling = role == 2 || role == 3;
    let goal = if circling {
        let (tx, ty) = match target {
            Some(e) => (w.units[e].pos.x, w.units[e].pos.y),
            None => (aim.x, aim.y),
        };
        let (cx, cy) = (p.x - tx, p.y - ty);
        let ch = cx.det_hypot(cy).max(0.001);
        let side = if role == 2 { 1.0 } else { -1.0 };
        // Tangential flight at full speed plus a radial correction toward the
        // 110 px ring (`:1600-1603`).
        let radial = (2.5 * (CIRCLE_HOLD - ch)).clamp(-max, max);
        let vx = (-cy / ch) * side * max + (cx / ch) * radial;
        let vy = (cx / ch) * side * max + (cy / ch) * radial;
        let norm = vx.det_hypot(vy).max(0.001);
        let (vx, vy) = (vx / norm * max, vy / norm * max);
        w.units[i].facing = vy.det_atan2(vx);
        if time >= w.units[i].dragon.timer {
            let reach = w.units[i].radius * MELEE_REACH + target.map_or(0.0, |e| w.units[e].radius);
            let (r, ww, hh) = {
                let u = &w.units[i];
                (u.radius, w.w, w.h)
            };
            let a = &mut w.units[i].aim;
            a.x = (tx + (cx / ch) * reach).clamp(r, ww - r);
            a.y = (ty + (cy / ch) * reach).clamp(r, hh - r);
            w.units[i].dragon.role = 0;
        }
        Vec2 { x: vx, y: vy }
    } else {
        let speed = (2.5 * h).min(max);
        Vec2 {
            x: dx / h * speed,
            y: dy / h * speed,
        }
    };
    // Extracted `:1642-1648`: within 20 px it starts the descent.
    if !circling && h < 20.0 {
        w.units[i].dragon.phase = super::PHASE_DESCEND;
        w.units[i].dragon.timer = time + super::DESCEND_TIME;
        // Extracted `:1647` emits `Descend` at 3; this port's Sfx has no Descend.
    }
    Some(goal)
}

/// The Dragon's walk speed, `walkSpeed` in its block (`:1453`).
fn walk_speed(w: &World, i: usize) -> f32 {
    crate::sim::defs::UNIT_DEFS[w.units[i].def]
        .walk_speed
        .unwrap_or(60.0)
}
