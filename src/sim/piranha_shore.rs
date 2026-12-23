//! The Piranha's shore-avoidance helper `Ke` and its clamp `Xe`
//! (`c3e6031.pretty.js:5479-5511`), split from the school helpers to keep each
//! file under the repo cap.

use crate::sim::fmath::Det;
use crate::sim::terrain_cells::TILE;
use crate::sim::world::World;
use crate::types::Vec2;

fn clamp01(t: f32) -> f32 {
    t.clamp(0.0, 1.0)
}

/// Extracted `Ke(t, i, e)` (`:5479-5508`): steer off the shore, scaled by
/// `e` (1 in the Charge arm, 4 in the wander arm). Returns `(x, y, amount)`.
pub(crate) fn shore(w: &World, i: usize, e: f32) -> (f32, f32, f32) {
    let u = &w.units[i];
    let p = u.pos;
    let water = &w.water;
    let speed = u.vel.x.det_hypot(u.vel.y);
    let (lx, hy) = if speed > 1.0 {
        (u.vel.x / speed, u.vel.y / speed)
    } else {
        (u.piranha.heading.det_cos(), u.piranha.heading.det_sin())
    };
    let d = 36.0f32.max(0.8 * speed);
    let f = 0.6f32.det_cos();
    let m = 0.6f32.det_sin();
    let ahead = water.shore_at(Vec2 {
        x: p.x + lx * d,
        y: p.y + hy * d,
    }) as f32;
    let y8 = 0.8 * d;
    let left = water.shore_at(Vec2 {
        x: p.x + (lx * f - hy * m) * y8,
        y: p.y + (hy * f + lx * m) * y8,
    }) as f32;
    let right = water.shore_at(Vec2 {
        x: p.x + (lx * f + hy * m) * y8,
        y: p.y + (hy * f - lx * m) * y8,
    }) as f32;
    let here = water.shore_at(p) as f32;
    let amount = clamp01((e - ahead) / e).max(0.6 * clamp01((e - here) / e));
    if amount <= 0.0 {
        return (0.0, 0.0, amount);
    }
    let s = if left >= right { 1.0 } else { -1.0 };
    let mut mx = -hy * s;
    let mut my = lx * s;
    let gx = water.shore_at(Vec2 {
        x: p.x + TILE,
        y: p.y,
    }) as f32
        - water.shore_at(Vec2 {
            x: p.x - TILE,
            y: p.y,
        }) as f32;
    let gy = water.shore_at(Vec2 {
        x: p.x,
        y: p.y + TILE,
    }) as f32
        - water.shore_at(Vec2 {
            x: p.x,
            y: p.y - TILE,
        }) as f32;
    let g = gx.det_hypot(gy);
    if g > 0.0 {
        mx += (gx / g) * 0.8;
        my += (gy / g) * 0.8;
    }
    if ahead == 0.0 {
        mx -= 0.5 * lx;
        my -= 0.5 * hy;
    }
    let l = {
        let len = mx.det_hypot(my);
        if len == 0.0 { 1.0 } else { len }
    };
    ((mx / l) * 4.0 * amount, (my / l) * 4.0 * amount, amount)
}
