//! Locomotion: steering a unit's velocity toward its goal under acceleration,
//! deceleration, turn rate and mass.
//!
//! Extracted (`c3e6031.pretty.js:17099-17140`, the holonomic steer `tt`):
//!
//! ```text
//! dv = want - vel                          // vector to the desired velocity
//! a  = min(def.accel, K) * dt              // K = small floor while stunned
//! if want < maxSpeed: clamp dv along vel .. and across it to a*maxSpeed
//! else if |dv| > a*maxSpeed: dv *= a*maxSpeed/|dv|
//! vel += dv
//! heading += turnRate * dt toward face
//! ```
//!
//! The vehicle steer (`et`, `17141-17175`) instead accelerates along the
//! heading: `accel` forward, `decel` faster than acceleration, and `turnRate`
//! scaled by `turnSpeedFalloff`. Both are ported; which one a unit takes comes
//! from `locomotion`, reconstructed from the per-unit `turnSpeedFalloff`
//! (`INFINITY` = holonomic, a number = vehicle).
//!
//! Mass enters the extraction's trample (`17106`, `11327`) and the extract's
//! own effect on speed is `1/sqrt(mass)` for a thrown body; for locomotion the
//! extracted per-unit `accel`/`decel` tables already carry mass's effect (a
//! Giant's 220 against a Ninja's 1200), so mass is applied here as an extra
//! divisor so a same-accel, heavier unit still accelerates slower.

use super::defs::UNIT_DEFS;
use super::world::{Unit, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// Extracted: the least acceleration a stunned unit gets while it coasts
/// (`c3e6031.pretty.js:17106`, `Math.min(t.accel, K)`; `K` is a small constant).
pub const STUN_ACCEL_FLOOR: f32 = 120.0;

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
}

pub fn motion_for(def: usize) -> Motion {
    let d = &UNIT_DEFS[def];
    Motion {
        accel: d.accel.unwrap_or(600.0),
        decel: d.decel.unwrap_or(600.0),
        turn_rate: d.turn_rate.unwrap_or(6.0),
        mass: d.mass.unwrap_or(1.0),
        max_speed: d.max_speed.unwrap_or(120.0),
        // Reconstructed from the extraction's `locomotion`: a boar, a cavalry
        // mount and a barrel are the `Vehicle` rows (`REPORT.md` / unit-stats);
        // everything else steers holonomically.
        vehicle: matches!(d.name.as_str(), "Boar" | "Cavalry"),
    }
}

/// Steer `u` toward `want` (a goal velocity). `dt` is the fixed sim step.
/// Speed is capped at `motion.max_speed`, and acceleration is divided by the
/// unit's mass so a heavier unit reaches the same goal no faster than a light
/// one with the same `accel` (`1/sqrt(mass)`, the extraction's own mass
/// scaling at `c3e6031.pretty.js:11327`).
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
    // Mass damps how fast the velocity can change; a heavy body turns its speed
    // into a new direction slowly.
    let scale = 1.0 / m.mass.max(0.1).sqrt();
    let max_dv = if dv > 1e-6 { base * scale * dt } else { 0.0 };
    if dv > max_dv {
        u.vel.x += dx * max_dv / dv;
        u.vel.y += dy * max_dv / dv;
    } else {
        u.vel.x = wx;
        u.vel.y = wy;
    }
}

/// Vehicle steer (`c3e6031.pretty.js:17141-17175`): speed along the heading,
/// `decel` on braking, heading turned at `turn_rate`.
pub fn steer_vehicle(u: &mut Unit, want: Vec2, m: &Motion, dt: f32) {
    let target = (want.x * want.x + want.y * want.y).sqrt().min(m.max_speed);
    let heading = (u.vel.y).det_atan2(u.vel.x);
    let want_heading = if target > 1e-3 {
        want.y.det_atan2(want.x)
    } else {
        heading
    };
    let diff = shortest_angle(want_heading - heading);
    let turn = m.turn_rate * dt;
    let turned = heading + diff.clamp(-turn, turn);
    let along = u.vel.x * turned.det_cos() + u.vel.y * turned.det_sin();
    let across = u.vel.y * turned.det_cos() - u.vel.x * turned.det_sin();
    let desired = target * (diff.det_cos()).max(0.0);
    let along = if desired > along {
        (along + m.accel * dt).min(desired)
    } else {
        (along - m.decel * dt).max(desired)
    };
    let across = across * (1.0 - 8.0 * dt).max(0.0);
    u.vel.x = turned.det_cos() * along - turned.det_sin() * across;
    u.vel.y = turned.det_sin() * along + turned.det_cos() * across;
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

/// Move a unit one step under its motion constants, using the `goal` velocity
/// its state produced.
pub fn apply(w: &mut World, i: usize, goal: Vec2, dt: f32) {
    let m = motion_for(w.units[i].def);
    if m.vehicle {
        steer_vehicle(&mut w.units[i], goal, &m, dt);
    } else {
        steer(&mut w.units[i], goal, &m, dt);
    }
}

#[cfg(test)]
#[path = "motion_tests.rs"]
mod tests;
