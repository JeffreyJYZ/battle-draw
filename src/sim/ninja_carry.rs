//! Extracted `O.carry` (`c3e6031.pretty.js:22843-22909`): halfway through the
//! dash it sweeps the corridor it just crossed and bites up to two bodies, then
//! lands at `M` seconds, keeping a fifth of its speed.

use super::blow::{credit, push};
use super::helpers::SWEEP_AT;
use super::{COOLDOWN, DASH_TIME, SHURIKEN_MARK};
use crate::sim::dust::DustKind;
use crate::sim::world::World;
use crate::types::Vec2;

pub(super) fn run(w: &mut World, i: usize) {
    if !w.units[i].ninja.leaping {
        return;
    }
    let elapsed = w.time - w.units[i].ninja.timer;
    if w.units[i].ninja.sub_state & 2 == 0 && elapsed >= SWEEP_AT {
        w.units[i].ninja.sub_state |= 2;
        sweep(w, i);
    }
    if elapsed < DASH_TIME {
        return;
    }
    w.units[i].ninja.leaping = false;
    w.units[i].vel.x *= 0.2;
    w.units[i].vel.y *= 0.2;
    w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };
    let (x, y, h) = (w.units[i].pos.x, w.units[i].pos.y, w.units[i].facing);
    w.dust.add(x, y, h, 0.6, DustKind::Dust);
}

/// The corridor bite (`:22850-22902`). The bundle queries its spatial grid
/// with a faction mask; this port walks every body in index order, which is
/// deterministic and yields the same set.
fn sweep(w: &mut World, i: usize) {
    let (hx, hy) = (w.units[i].ninja.home_x, w.units[i].ninja.home_y);
    let ox = hx + w.units[i].vel.x * DASH_TIME;
    let oy = hy + w.units[i].vel.y * DASH_TIME;
    let h = ox - hx;
    let d = oy - hy;
    let f2 = h * h + d * d;
    let f2 = if f2 == 0.0 { 1e-6 } else { f2 };
    let v = f2.sqrt();
    let team = w.units[i].team;
    let mut hits = 0;
    for c in 0..w.units.len() {
        if hits >= 2 {
            break;
        }
        if c == i || !w.units[c].alive || w.units[c].hp <= 0.0 || w.units[c].z > 0.0 {
            continue;
        }
        if w.units[c].team == team {
            continue;
        }
        let (cx, cy, cr) = (w.units[c].pos.x, w.units[c].pos.y, w.units[c].radius);
        let along = (((cx - hx) * h + (cy - hy) * d) / f2).clamp(0.0, 1.0);
        let px = cx - hx - h * along;
        let py = cy - hy - d * along;
        let reach = cr + 0.5 * w.units[i].radius + 6.0;
        if px * px + py * py > reach * reach {
            continue;
        }
        let m = crate::sim::damage::apply(w, c, 16.0, i as i32);
        let side = if px * d - py * h >= 0.0 { 1.0 } else { -1.0 };
        push(
            w,
            c,
            (-d / v) * side * 0.6 + (h / v) * 0.4,
            (h / v) * side * 0.6 + (d / v) * 0.4,
            70.0 * m,
            0.25 * m,
        );
        credit(w, i, c, m);
        if m >= 1.0 {
            let who = crate::sim::voices::who(&w.units[i]);
            w.sounds
                .emit_source(crate::audio::Sfx::MeleeHit, 1.2, cx, w.w, who);
        }
        w.dust.add(cx, cy, d.atan2(h), 0.6, DustKind::Spark);
        hits += 1;
    }
    w.units[i].ninja.sub_state &= !SHURIKEN_MARK;
    w.units[i].stance.attack = 1.0;
    w.units[i].cooldown = w.units[i].cooldown.max(COOLDOWN);
}
