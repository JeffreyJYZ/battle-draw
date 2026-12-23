//! The Cheetah's movement and victim helpers (`c3e6031.pretty.js:23358-23410`,
//! `:11827-11848`), split from [`super::cheetah`] so each file stays small.

use crate::sim::defs::UNIT_DEFS;
use crate::sim::fmath::Det;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted `O` (`:23358-23367`): the committed victim, if it is still the
/// same body (alive, same generation, hp above zero).
pub(crate) fn victim(w: &World, i: usize) -> Option<usize> {
    let e = w.units[i].cheetah.last_victim;
    if e < 0 {
        return None;
    }
    let e = e as usize;
    if e < w.units.len()
        && w.units[e].alive
        && w.units[e].generation == w.units[i].cheetah.aim_x
        && w.units[e].hp > 0.0
    {
        Some(e)
    } else {
        None
    }
}

/// Extracted `h.c` (`:11827-11848`): set the goal toward a point at `speed`.
/// The bundle's wall/nav redirect has no counterpart here (no nav grid), so the
/// straight-line goal is what this port writes, as the shared movement does.
pub(crate) fn steer_to(w: &mut World, i: usize, x: f32, y: f32, speed: f32, dt: f32) {
    let p = w.units[i].pos;
    let dx = x - p.x;
    let dy = y - p.y;
    let d = dx.det_hypot(dy).max(1e-6);
    seek(
        w,
        i,
        Vec2 {
            x: dx / d * speed,
            y: dy / d * speed,
        },
        dt,
    );
}

/// A goal velocity through the shared flock steer and motion applier, the
/// distant cousin of the bundle's steering pass.
pub(crate) fn seek(w: &mut World, i: usize, want: Vec2, dt: f32) {
    let goal = crate::sim::ai::steer(w, i, want);
    crate::sim::motion::apply(w, i, goal, dt);
}

/// Extracted `E.walkSpeed` for this body, the idle wander's speed.
pub(crate) fn walk_speed(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].walk_speed.unwrap_or(60.0)
}

/// Extracted `E.runSpeed` for this body.
pub(crate) fn run_speed(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].run_speed.unwrap_or(100.0)
}

/// The def's `maxSpeed`, the module's `x` (`:23108`, `:23129`).
pub(crate) fn max_speed(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def]
        .max_speed
        .unwrap_or(super::MAX_SPEED)
}
