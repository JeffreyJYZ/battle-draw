//! The Dragon's rear kick, and the crowd count both its abilities read.
//!
//! Extracted from the Dragon's brain (`c3e6031.pretty.js:1705-1752`,
//! `:1816-1822`, `:1870-1906`):
//!
//! - the kick opens when its spell is ready and the crowd within `2.6` radii
//!   has three bodies with two of them behind the Dragon's heading
//!   (`:1816-1822`, `:1870-1906`; "behind" is a dot under `0.35`);
//! - it runs `F = 0.9 s`, holding the body in Engage and facing its heading
//!   (`:1705-1709`); `0.45 s` in, it hits every grounded enemy within `2.6`
//!   radii and `2.2` radians of straight back: 40 damage, then a toss at
//!   `200 * m` both ways for `m` the shield multiplier, one `Trample` at 2.5
//!   and four dust puffs behind the tail (`:1712-1750`).

use crate::sim::dust::DustKind;
use crate::sim::fmath::Det;
use crate::sim::motion;
use crate::sim::state;
use crate::sim::step_move;
use crate::sim::world::World;
use crate::sim::{damage, toss, voices};
use std::f32::consts::PI;
use std::f32::consts::TAU;

/// Extracted `2.6` (`:1714`, `:1792`): the kick's reach in body radii.
pub const KICK_REACH: f32 = 2.6;
/// Extracted `2.2` (`:1732`): the kick only hits within this angle of straight back.
pub const KICK_ARC: f32 = 2.2;
/// Extracted `:1734`: 40 base damage.
pub const KICK_DAMAGE: f32 = 40.0;
/// Extracted `:1736`: the toss speed and lift are `200 * m`.
pub const KICK_TOSS: f32 = 200.0;
/// Extracted `:1738`: the kick's `Trample` is at 2.5.
pub const KICK_TRAMPLE: f32 = 2.5;
/// Extracted `U` on spell 1 (`:1821`): `4 + F` seconds, jittered `0.85..1.15`.
pub const KICK_COOLDOWN: f32 = 4.0;
/// Extracted `:1739-1749`: four dust puffs of size 1.2 behind the tail.
pub const KICK_PUFFS: usize = 4;
pub const KICK_PUFF_SIZE: f32 = 1.2;

/// What the crowd count over a reach found (`Z`, `:1870-1906`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Crowd {
    /// Enemies inside the reach.
    pub total: u32,
    /// Those behind the heading (`dot < 0.35`).
    pub behind: u32,
    /// Their centre, or the Dragon itself when the crowd is empty.
    pub cx: f32,
    pub cy: f32,
}

/// Extracted `Z(t, i, e)` (`:1870-1906`): enemies within `reach` of the body,
/// grounded and alive, with the count of those behind it.
pub fn crowd(w: &World, i: usize, reach: f32) -> Crowd {
    let (x, y, heading, team) = {
        let u = &w.units[i];
        (u.pos.x, u.pos.y, u.facing, u.team)
    };
    let (hx, hy) = (heading.det_cos(), heading.det_sin());
    let mut c = Crowd {
        cx: x,
        cy: y,
        ..Crowd::default()
    };
    let (mut sx, mut sy) = (0.0f32, 0.0f32);
    for (k, u) in w.units.iter().enumerate() {
        if k == i || !u.alive || u.team == team || u.hp <= 0.0 {
            continue;
        }
        let (dx, dy) = (u.pos.x - x, u.pos.y - y);
        let d = dx.det_hypot(dy).max(0.001);
        // Extracted `:1892-1894`: out of reach or airborne is skipped.
        if d > reach + u.radius || u.z > 0.0 {
            continue;
        }
        c.total += 1;
        sx += u.pos.x;
        sy += u.pos.y;
        if (dx * hx + dy * hy) / d < 0.35 {
            c.behind += 1;
        }
    }
    if c.total > 0 {
        c.cx = sx / c.total as f32;
        c.cy = sy / c.total as f32;
    }
    c
}

/// Start the kick when its trigger fires. Returns whether it did.
pub fn trigger(w: &mut World, i: usize, target: Option<usize>) -> bool {
    if w.time < w.units[i].dragon.kick_ready || target.is_none() {
        return false;
    }
    let c = crowd(w, i, KICK_REACH * w.units[i].radius);
    if c.total < 3 || c.behind < 2 {
        return false;
    }
    let ready = w.time + (KICK_COOLDOWN + super::KICK_TIME) * w.rng.range(0.85, 1.15);
    let d = &mut w.units[i].dragon;
    d.phase = super::PHASE_KICK;
    d.timer = w.time + super::KICK_TIME;
    d.fired = false;
    d.kick_ready = ready;
    true
}

/// One tick of the kick: the body is held in Engage, the blow fires once at
/// `timer - 0.45` and the phase clears at the timer.
pub fn run(w: &mut World, i: usize, dt: f32) {
    let time = w.time;
    w.units[i].state = state::ENGAGE;
    if !w.units[i].dragon.fired && time >= w.units[i].dragon.timer - super::KICK_LEAD {
        w.units[i].dragon.fired = true;
        kick(w, i);
    }
    if time >= w.units[i].dragon.timer {
        w.units[i].dragon.phase = super::PHASE_NONE;
    }
    step_move::brake(w, i, dt);
    step_move::integrate(w, i, dt);
}

/// Extracted `:1712-1750`: the blow itself.
fn kick(w: &mut World, i: usize) {
    let (x, y, radius, heading, team) = {
        let u = &w.units[i];
        (u.pos.x, u.pos.y, u.radius, u.facing, u.team)
    };
    let reach = KICK_REACH * radius;
    let back = heading + PI;
    for j in 0..w.units.len() {
        if j == i || !w.units[j].alive || w.units[j].hp <= 0.0 || w.units[j].team == team {
            continue;
        }
        let (dx, dy) = (w.units[j].pos.x - x, w.units[j].pos.y - y);
        let d = dx.det_hypot(dy).max(0.001);
        // Extracted `:1730-1733`: reach, ground and the rear arc.
        if d > reach + w.units[j].radius || w.units[j].z > 0.0 {
            continue;
        }
        if motion::shortest_angle(back - dy.det_atan2(dx)).abs() > KICK_ARC {
            continue;
        }
        // Extracted `:1734-1736`: the resolved perch target takes the 40, and
        // the body that was hit is tossed. This port's perch keeps the same
        // unit index, so the resolve is the identity.
        let m = damage::apply(w, j, KICK_DAMAGE, i as i32);
        if w.units[j].hp > 0.0 {
            toss::toss(w, j, dx / d, dy / d, KICK_TOSS * m, KICK_TOSS * m);
        }
    }
    let who = voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::Trample, KICK_TRAMPLE, x, w.w, who);
    for _ in 0..KICK_PUFFS {
        let px = x - heading.det_cos() * radius * 2.0 + 12.0 * w.rng.signed();
        let py = y + 8.0 * w.rng.signed();
        let a = w.rng.next_f32() * TAU;
        w.dust.add(px, py, a, KICK_PUFF_SIZE, DustKind::Dust);
    }
}
