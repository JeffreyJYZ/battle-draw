//! Locomotion: steering a unit's velocity toward its goal under acceleration,
//! deceleration and turn rate.
//!
//! Extracted (`c3e6031.pretty.js:17097-17141`, the holonomic steer `tt`):
//!
//! ```text
//! goal clamped to maxSpeed; dv = goal - vel
//! v = (stun > 0 ? min(accel, K) : accel) * dt       // K = 300
//! if decelGrip < accelGrip && speed > 1:
//!    along dv clamped to [-v*decelGrip, v*accelGrip]
//!    across dv clamped to v*decelGrip
//! else: whole dv clamped to v*accelGrip
//! ```
//!
//! The vehicle steer (`et`, `:17142-17173`) turns at
//! `turnRate/(1 + speed/turnSpeedFalloff)`, approaches
//! `min(goal,maxSpeed)*cos²(angle error)`, scales accel/decel by the oil/ice
//! grip factors and decays the lateral component by `1 - 8*dt*(de/he or 1)`.
//!
//! Neither `tt` nor `et` reads mass; it belongs to toss and hurled impact only
//! (`:11327`, `:11399`). The bundle's separate `face`/`heading` pair has no
//! counterpart here: brains write the drawn angle `facing` directly.

use super::defs::UNIT_DEFS;
use super::world::{Unit, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// Extracted `K` (`c3e6031.pretty.js:16709`): the stunned-acceleration floor.
pub const STUN_ACCEL_FLOOR: f32 = 300.0;
/// Extracted `S` (`:16688`): the default ice grip used by `he`/`de` at `:17009`.
pub const ICE_GRIP_DEFAULT: f32 = 0.2;
/// Extracted `M` (`:16689`): the floor on the iced acceleration factor.
pub const ICE_GRIP_FLOOR: f32 = 0.35;
/// Extracted lateral decay rate in `et` (`:17169`).
pub const LATERAL_DECAY: f32 = 8.0;

/// Per-unit motion constants read from the definition, with the extraction's
/// defaults when a row leaves one null.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub accel: f32,
    pub decel: f32,
    pub turn_rate: f32,
    pub mass: f32,
    pub max_speed: f32,
    pub vehicle: bool,
    /// Extracted `turnSpeedFalloff` (`:17154`): infinite for holonomic defs,
    /// 70 Cavalry (`:15627`), 56.25 Boar (`:22487`), 110 Cheetah (`:23133`).
    pub turn_speed_falloff: f32,
    /// `he` in `tt`/`et`: the oil/ice factor scaling the forward dv budget.
    pub accel_grip: f32,
    /// `de` in `tt`/`et`: the oil/ice factor scaling braking and lateral decay.
    pub decel_grip: f32,
}

pub fn motion_for(def: usize) -> Motion {
    let d = &UNIT_DEFS[def];
    Motion {
        accel: d.accel.unwrap_or(600.0),
        decel: d.decel.unwrap_or(600.0),
        turn_rate: d.turn_rate.unwrap_or(6.0),
        mass: d.mass.unwrap_or(1.0),
        max_speed: d.max_speed.unwrap_or(120.0),
        vehicle: matches!(d.name.as_str(), "Boar" | "Cavalry"),
        turn_speed_falloff: d.turn_speed_falloff.unwrap_or(f32::INFINITY),
        accel_grip: 1.0,
        decel_grip: 1.0,
    }
}

/// Steer `u` toward `want` with `tt`'s dv clamp shape. There is no mass
/// divisor: the bundle's steer never reads mass.
pub fn steer(u: &mut Unit, want: Vec2, m: &Motion, dt: f32) {
    let speed = (want.x * want.x + want.y * want.y).sqrt();
    let (wx, wy) = if speed > m.max_speed {
        (want.x * m.max_speed / speed, want.y * m.max_speed / speed)
    } else {
        (want.x, want.y)
    };
    let dx = wx - u.vel.x;
    let dy = wy - u.vel.y;
    let dv = (dx * dx + dy * dy).sqrt();
    let base = if u.stun > 0.0 {
        m.accel.min(STUN_ACCEL_FLOOR)
    } else {
        m.accel
    };
    let v = base * dt;
    let cur = (u.vel.x * u.vel.x + u.vel.y * u.vel.y).sqrt();
    if m.decel_grip < m.accel_grip && cur > 1.0 {
        // `c3:17108-17119`: split dv along and across the current velocity.
        let (ux, uy) = (u.vel.x / cur, u.vel.y / cur);
        let along = dx * ux + dy * uy;
        let (ax, ay) = (dx - along * ux, dy - along * uy);
        let along = if along > 0.0 {
            along.min(v * m.accel_grip)
        } else {
            along.max(-v * m.decel_grip)
        };
        let across = (ax * ax + ay * ay).sqrt();
        let limit = v * m.decel_grip;
        if across > limit {
            u.vel.x += along * ux + ax * limit / across;
            u.vel.y += along * uy + ay * limit / across;
        } else {
            u.vel.x += along * ux + ax;
            u.vel.y += along * uy + ay;
        }
    } else {
        let limit = v * m.accel_grip;
        if dv > limit {
            u.vel.x += dx * limit / dv;
            u.vel.y += dy * limit / dv;
        } else {
            u.vel.x = wx;
            u.vel.y = wy;
        }
    }
}

/// Vehicle steer `et` (`c3e6031.pretty.js:17142-17173`). Returns the heading
/// the bundle writes to `u.heading[i]` so a test can read the turn law without
/// a second angle field on this port's one-angle `Unit`.
pub fn steer_vehicle(u: &mut Unit, want: Vec2, m: &Motion, dt: f32) -> f32 {
    let (hx, hy) = (u.vel.x, u.vel.y);
    let speed = (hx * hx + hy * hy).sqrt();
    let mut heading = hy.det_atan2(hx);
    let goal = (want.x * want.x + want.y * want.y).sqrt();
    let mut target = 0.0;
    if goal > 1.0 {
        let want_heading = want.y.det_atan2(want.x);
        let turn = m.turn_rate / (1.0 + speed / m.turn_speed_falloff);
        heading += shortest_angle(want_heading - heading).clamp(-turn * dt, turn * dt);
        let cos = shortest_angle(heading - want_heading).det_cos();
        if cos > 0.0 {
            target = goal.min(m.max_speed) * cos * cos;
        }
    }
    let (w, x) = (heading.det_cos(), heading.det_sin());
    let mut along = hx * w + hy * x;
    let mut across = hy * w - hx * x;
    let delta = target - along;
    along += if delta > 0.0 {
        delta.min(m.accel * m.accel_grip * dt)
    } else {
        delta.max(-m.decel * m.decel_grip * dt)
    };
    let lateral = if m.decel_grip < m.accel_grip {
        m.decel_grip / m.accel_grip
    } else {
        1.0
    };
    across *= (1.0 - LATERAL_DECAY * dt * lateral).max(0.0);
    u.vel.x = w * along - x * across;
    u.vel.y = x * along + w * across;
    heading
}

/// Clamp an angle into [-PI, PI].
pub fn shortest_angle(a: f32) -> f32 {
    let mut x = a;
    while x > std::f32::consts::PI {
        x -= std::f32::consts::TAU;
    }
    while x < -std::f32::consts::PI {
        x += std::f32::consts::TAU;
    }
    x
}

/// Map the bundle's oil/ice grip factors from the state this sim has. It has a
/// live ice field (`World::ice`) but no oil field, and `UnitDef` carries no
/// `iceGrip`, so the oil factor stays 1 and ice uses `S = 0.2` / `M = 0.35`.
fn grip_for(w: &World, i: usize) -> (f32, f32) {
    let u = &w.units[i];
    let def = &UNIT_DEFS[u.def];
    let aquatic = def.name == "Piranha";
    if w.ice.cells() > 0 && !u.is_prop() && !aquatic && w.ice.hp_at(u.pos) > 0.0 {
        (ICE_GRIP_FLOOR, ICE_GRIP_DEFAULT)
    } else {
        (1.0, 1.0)
    }
}

/// Move a unit one step under its motion constants, using the `goal` velocity
/// its state produced.
pub fn apply(w: &mut World, i: usize, goal: Vec2, dt: f32) {
    let mut m = motion_for(w.units[i].def);
    (m.accel_grip, m.decel_grip) = grip_for(w, i);
    if m.vehicle {
        steer_vehicle(&mut w.units[i], goal, &m, dt);
    } else {
        steer(&mut w.units[i], goal, &m, dt);
    }
}

#[cfg(test)]
#[path = "motion_tests.rs"]
mod tests;
