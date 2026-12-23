//! The per-unit sway spring, the bundle's `v_spring.x`: what lags when a body
//! starts, stops, turns or is hit.
//!
//! Extracted from the unit draw pass (`c3e6031.pretty.js:26178-26198`):
//!
//! ```text
//! if (hitAt[i] > seenHit[i]) { seenHit = hitAt; swayV -= hitDx * hitPow * 9 * 1.5 }
//! swayV -= 0.045 * (vx[i] - lastVx[i]);  lastVx = vx[i]
//! Ge(sway, swayV, i, sin(2 * stridePhase) * strideSize * 0.12, 90, 6, frameDt)
//! sway = clamp(sway, -0.9, 0.9)
//! ```
//!
//! and `Ge` is a semi-implicit Euler spring in at most eight sub-steps of at
//! most `1/120` s (`:25163-25168`):
//!
//! ```text
//! n = min(8, ceil(dt / (1/120)));  c = dt / n
//! repeat n: v += (k * (target - x) - d * v) * c;  x += v * c
//! ```
//!
//! The port keeps the spring exactly: the same constants, the same sub-stepping,
//! the same ±0.9 clamp. What feeds it is adapted where the bundle reads data this
//! sim does not carry: `strideSize` has no gait table here, so the gait target is
//! weighted by the unit's speed over its walk speed, and the walk phase advances
//! from speed over a fixed stride in body radii (the catalogue's gait strides are
//! not in this port). Both are documented at their constants.

use super::defs::UNIT_DEFS;
use super::world::Unit;
use crate::sim::fmath::Det;
use std::f32::consts::TAU;

/// Spring stiffness, `90` (`c3e6031.pretty.js:26194`).
pub const STIFFNESS: f32 = 90.0;
/// Spring damping, `6` (`:26195`).
pub const DAMPING: f32 = 6.0;
/// The extracted clamp, `±0.9` (`:26198`).
pub const LIMIT: f32 = 0.9;
/// The velocity-change kick, `0.045` (`:26187`): a start, a stop or a turn.
pub const TURN_KICK: f32 = 0.045;
/// The hit kick, `9 * 1.5` (`:26183`), times the blow's direction and power.
pub const HIT_KICK: f32 = 13.5;
/// The gait target's amplitude, `0.12` (`:26193`).
pub const GAIT: f32 = 0.12;
/// The footfall amplitude gate, `st >= 0.35` (`:23963`).
pub const FOOTFALL_AMP: f32 = 0.35;
/// Body radii travelled per full walk cycle. The bundle divides by each
/// brush's own `look.gait.stride`; this port carries no gait block, so one
/// figure stands in and the phase stays a consistent 2PI cycle.
pub const STRIDE_RADII: f32 = 3.0;
/// The longest spring sub-step, `1/120` s (`:25164`).
pub const SUB_STEP: f32 = 1.0 / 120.0;
/// At most this many sub-steps per tick (`:25164`).
pub const MAX_SUB_STEPS: f32 = 8.0;

/// One sway tick: velocity kick, walk phase, gait target, spring, clamp.
pub fn step(u: &mut Unit, dt: f32) {
    step_march(u, dt, None);
}

/// One sway tick with the bundle's marching stride override
/// (`c3e6031.pretty.js:23934-23940`): when `march_clock` is `Some`, a marching
/// drilled body's phase is forced to `clock * walkSpeed / (stride * radius) *
/// 2PI` instead of advancing by distance travelled.
pub fn step_march(u: &mut Unit, dt: f32, march_clock: Option<f32>) {
    // Start, stop and turn: the body's x velocity changed since last tick.
    u.anim.sway_v -= TURN_KICK * (u.vel.x - u.anim.last_vx);
    u.anim.last_vx = u.vel.x;
    advance_phase(u, dt, march_clock);
    integrate_sway(u, dt);
}

/// The walk cycle and footfall gate (`:23934-23968`), split from the spring so
/// the `Jt` step can run between the phase advance and the sway integration.
pub fn advance_phase(u: &mut Unit, dt: f32, march_clock: Option<f32>) {
    // The walk cycle advances with distance travelled, `phase += dist / stride * 2PI`
    // (`:23944-23948`); speed * dt is that distance for a body moving at `vel`.
    let speed = u.vel.x.det_hypot(u.vel.y);
    let stride = STRIDE_RADII * u.radius.max(1.0);
    let before = u.anim.walk_phase;
    let walk = UNIT_DEFS[u.def].walk_speed.unwrap_or(60.0).max(1.0);
    u.anim.walk_phase = match march_clock {
        Some(clock) => (clock * walk / stride * TAU) % TAU,
        None => (before + speed * dt / stride * TAU) % TAU,
    };
    let amp = (speed / walk).min(1.0);
    // Extracted footfall gate (`:23962-23968`): the phase wrapped past a full
    // cycle, the gait has real amplitude, the body is fast enough, and it is not
    // stunned. The step-sound pass consumes this, once per unit per frame.
    u.anim.footfall = u.anim.walk_phase < before
        && amp >= FOOTFALL_AMP
        && speed - 8.0 >= FOOTFALL_AMP * walk * 0.6
        && u.stun <= 0.0;
}

/// The sway target `sin(2 * stridePhase) * strideSize * 0.12` (`:26193`),
/// integrated with the extracted 90/6 spring and clamped to +-0.9.
pub fn integrate_sway(u: &mut Unit, dt: f32) {
    let target = (2.0 * u.anim.walk_phase).det_sin() * u.anim.stride_size * GAIT;
    integrate(&mut u.anim.sway, &mut u.anim.sway_v, target, dt);
    u.anim.sway = u.anim.sway.clamp(-LIMIT, LIMIT);
}

/// The extracted `Ge` spring integrator (`c3e6031.pretty.js:25163-25168`): at
/// most [`MAX_SUB_STEPS`] semi-implicit Euler steps of at most [`SUB_STEP`].
pub fn integrate(x: &mut f32, v: &mut f32, target: f32, dt: f32) {
    if dt <= 0.0 {
        return;
    }
    let n = (dt / SUB_STEP).ceil().min(MAX_SUB_STEPS);
    let c = dt / n;
    for _ in 0..n as u32 {
        *v += (STIFFNESS * (target - *x) - DAMPING * *v) * c;
        *x += *v * c;
    }
}

/// The hit kick, `swayV -= hitDx * hitPow * 9 * 1.5` (`:26183`). `dir_x` is the
/// blow's direction along x (-1..1) and `pow` how hard it landed (0..1).
pub fn kick_hit(u: &mut Unit, dir_x: f32, pow: f32) {
    u.anim.sway_v -= dir_x * pow * HIT_KICK;
}

#[cfg(test)]
#[path = "sway_tests.rs"]
mod tests;
