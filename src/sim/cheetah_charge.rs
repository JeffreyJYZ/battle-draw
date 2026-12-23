//! The Cheetah's charge steering `_` (`c3e6031.pretty.js:23368-23410`), its
//! held bite `2` (`:23216-23234`) and its cooldown retreat `S` (`:23235-23253`).

use super::{
    RETREAT_SPEED, SUB_LEAP, contact, max_speed, reset, run_speed, seek, undead_drain, victim,
};
use crate::audio::Sfx;
use crate::sim::fmath::Det;
use crate::sim::motion;
use crate::sim::world::World;
use crate::types::Vec2;

/// Charge steering (`_`): close on the committed victim, maul at contact,
/// leap on a light body at 45..95 px when the aim coin says so.
pub(super) fn charge(w: &mut World, i: usize, dt: f32) {
    let Some(e) = victim(w, i) else {
        reset(w, i);
        crate::sim::step_move::integrate(w, i, dt);
        return;
    };
    if w.time >= w.units[i].cheetah.timer {
        reset(w, i);
        crate::sim::step_move::integrate(w, i, dt);
        return;
    }
    let dx = w.units[e].pos.x - w.units[i].pos.x;
    let dy = w.units[e].pos.y - w.units[i].pos.y;
    let d = dx.det_hypot(dy).max(0.001);
    if d <= w.units[i].radius + w.units[e].radius + 6.0 {
        contact(w, i, e, dx / d, dy / d, false);
        crate::sim::step_move::integrate(w, i, dt);
        return;
    }
    let light = motion::motion_for(w.units[e].def).mass <= 1.5;
    let leap = w.units[i].cheetah.aim_y == 1
        && (45.0..=95.0).contains(&d)
        && light
        && w.units[e].stance.climb <= 0.0
        && crate::sim::giant_attack::line_clear(w, w.units[i].pos, w.units[e].pos);
    if leap {
        leap_at(w, i, e, d, dt);
        return;
    }
    let max = max_speed(w, i);
    let lead = (d / max).min(0.35);
    let gx = dx + w.units[e].vel.x * lead;
    let gy = dy + w.units[e].vel.y * lead;
    let m = gx.det_hypot(gy).max(0.001);
    seek(
        w,
        i,
        Vec2 {
            x: gx / m * max,
            y: gy / m * max,
        },
        dt,
    );
    crate::sim::step_move::integrate(w, i, dt);
}

/// The leap (`:23385-23402`): solve the velocity that meets the target's lead
/// point in `clamp(d/330, 0.22, 0.36)` s, stopping half a target radius short.
fn leap_at(w: &mut World, i: usize, e: usize, d: f32, dt: f32) {
    let time = (d / 330.0).clamp(0.22, 0.36);
    let ox = w.units[e].pos.x + w.units[e].vel.x * time;
    let oy = w.units[e].pos.y + w.units[e].vel.y * time;
    let cx = ox - w.units[i].pos.x;
    let cy = oy - w.units[i].pos.y;
    let dd = cx.det_hypot(cy).max(0.001);
    let f = (dd - 0.5 * w.units[e].radius).max(0.0);
    w.units[i].vel.x = (cx / dd) * f / time;
    w.units[i].vel.y = (cy / dd) * f / time;
    w.units[i].facing = cy.det_atan2(cx);
    w.units[i].cheetah.leaping = true;
    w.units[i].cheetah.sub_state = SUB_LEAP;
    w.units[i].cheetah.hop_start = w.time;
    w.units[i].cheetah.timer = w.time + time;
    crate::sim::step_move::integrate(w, i, dt);
}

/// The held bite (`:23216-23234`): keep the victim stunned and faced, close the
/// gap, and strike every `0.3` s cooldown for 30 fixed damage.
pub(super) fn bite(w: &mut World, i: usize, dt: f32) {
    let Some(e) = victim(w, i) else {
        reset(w, i);
        crate::sim::step_move::integrate(w, i, dt);
        return;
    };
    if w.time >= w.units[i].cheetah.timer {
        reset(w, i);
        crate::sim::step_move::integrate(w, i, dt);
        return;
    }
    let dx = w.units[e].pos.x - w.units[i].pos.x;
    let dy = w.units[e].pos.y - w.units[i].pos.y;
    let d = dx.det_hypot(dy).max(0.001);
    w.units[e].stun = w.units[e].stun.max(0.25);
    w.units[i].facing = dy.det_atan2(dx);
    if d > w.units[i].radius + w.units[e].radius + 2.0 {
        let run = run_speed(w, i);
        seek(
            w,
            i,
            Vec2 {
                x: dx / d * run,
                y: dy / d * run,
            },
            dt,
        );
    } else {
        crate::sim::step_move::brake(w, i, dt);
    }
    if w.units[i].cooldown <= 0.0 {
        let origin = w.units[e].pos;
        let m = crate::sim::damage::apply_blast(
            w,
            e,
            30.0,
            i as i32,
            crate::sim::kill_log::CAUSE_BLOW,
            origin,
        );
        undead_drain(w, i, e, m);
        let x = w.units[e].pos.x;
        w.sounds.emit_source(
            Sfx::MeleeHit,
            0.8,
            x,
            w.w,
            crate::sim::voices::who(&w.units[i]),
        );
        w.units[i].stance.attack = 1.0;
        w.units[i].cooldown = 0.3;
    }
    crate::sim::step_move::integrate(w, i, dt);
}

/// The cooldown retreat (`:23235-23253`): run from the threat vector, or from
/// the target when there is no threat and it is still within 240 px of reach.
pub(super) fn retreat(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    let mut nx = -w.units[i].threat_x;
    let mut ny = -w.units[i].threat_y;
    if nx * nx + ny * ny < 1e-6 {
        let Some(e) = target else {
            return;
        };
        nx = w.units[i].pos.x - w.units[e].pos.x;
        ny = w.units[i].pos.y - w.units[e].pos.y;
        if nx.det_hypot(ny) - w.units[i].radius - w.units[e].radius > 240.0 {
            return;
        }
    }
    let r = nx.det_hypot(ny).max(0.001);
    seek(
        w,
        i,
        Vec2 {
            x: nx / r * RETREAT_SPEED,
            y: ny / r * RETREAT_SPEED,
        },
        dt,
    );
    crate::sim::step_move::integrate(w, i, dt);
}
