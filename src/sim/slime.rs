//! The Slime's leap: the extracted hop state, its arc and its landing sound.
//!
//! The Slime is the bundle's hopper (`c3e6031.pretty.js:18734`, `hopper: !0`), so it
//! moves in bursts. `init` seeds `hopStart = -1` and `timer = time + 0.38 * rng.next()`
//! (`:18751-18752`). A grounded slime whose `timer` has come up takes off with
//! `hopStart = time`, `timer = time`, `leaping = 2` and a held velocity
//! `R * (0.85 + 0.15 * L) / O` (`:18974-18979`). While `timer <= hopStart` the brain
//! returns until `time - hopStart >= O` (`:18757-18758`), the body's lift is
//! `4 * E * radius * n * (1 - n)` (`:24300-24305`), and landing zeroes the velocity,
//! emits `Hop` (`:18760-18766`) and rests `(0.38 + 0.35 * rng.next()) * (0.6 + 0.4 * L)`
//! (`:18923-18924`). `O = 0.32` and `E = 0.9` are module 574's exports (`:18697-18698`)
//! and `L = sqrt(1/2)^subState` is the split scale (`:19033-19035`).
//! Only the Slime runs this; every other brush keeps the generic brain.

use super::defs::UNIT_DEFS;
use super::world::{Unit, World};
use crate::audio::Sfx;
use crate::sim::fmath::Det;
use crate::types::Vec2;
use std::f32::consts::TAU;

/// Extracted `O` (`:18698`): the leap's airtime, seconds.
pub const HOP_TIME: f32 = 0.32;
/// Extracted `E` (`:18697`): the peak lift in body radii.
pub const HOP_LIFT: f32 = 0.9;
/// Extracted `_` (`:18699`): the reach of a leap at a target.
pub const HOP_REACH: f32 = 62.0;
/// Extracted idle reach (`:18963`): a leap with nothing to chase.
pub const IDLE_REACH: f32 = 21.7;
/// Extracted `init` spread (`:18752`): the first takeoff waits up to this long.
const FIRST_WAIT: f32 = 0.38;
/// Extracted rest (`:18924`): base and jitter of the wait between leaps.
const REST_BASE: f32 = 0.38;
const REST_JITTER: f32 = 0.35;
/// Extracted minimum reach (`:18949`): `Math.max(8, t)`.
const MIN_REACH: f32 = 8.0;

/// Extracted per-slime hop state: `hopStart[i]`, `leaping[i]` and `timer[i]`
/// (`c3e6031.pretty.js:13402`, `:13333`), plus the published arc.
#[derive(Clone, Copy, Debug)]
pub struct Slime {
    /// `hopStart[i]`: when the current leap left the ground, `-1` before the first.
    pub hop_start: f32,
    /// `leaping[i]`: true while airborne.
    pub leaping: bool,
    /// `timer[i]`: the takeoff deadline while grounded, `hop_start` while airborne.
    /// `-1` means the extracted `init` draw has not run yet.
    pub next_hop: f32,
    /// The leap's held velocity, px/s: `vx`/`vy` set at takeoff (`:18975-18976`).
    pub leap: Vec2,
    /// The published arc height in px, the renderer's `lift` (`:24300-24305`).
    pub lift: f32,
}

impl Default for Slime {
    fn default() -> Self {
        Self {
            hop_start: -1.0,
            leaping: false,
            next_hop: -1.0,
            leap: Vec2 { x: 0.0, y: 0.0 },
            lift: 0.0,
        }
    }
}

fn is_slime(u: &Unit) -> bool {
    UNIT_DEFS[u.def].name == "Slime"
}

/// Extracted `L(t, i) = Math.pow(Math.SQRT1_2, subState[i])` (`:19033-19035`).
pub fn split_scale(u: &Unit) -> f32 {
    std::f32::consts::FRAC_1_SQRT_2.det_powi(i32::from(u.split))
}

/// The extracted lift `elapsed` seconds into a leap (`:24300-24305`):
/// `4 * 0.9 * radius * n * (1 - n)`, zero outside the airtime.
pub fn lift_at(radius: f32, elapsed: f32) -> f32 {
    if elapsed < 0.0 || elapsed >= HOP_TIME {
        return 0.0;
    }
    let n = elapsed / HOP_TIME;
    4.0 * HOP_LIFT * radius * n * (1.0 - n)
}

/// The extracted rest after a landing, `(0.38 + 0.35 r) * (0.6 + 0.4 L)` (`:18924`).
pub fn rest(r: f32, scale: f32) -> f32 {
    (REST_BASE + REST_JITTER * r) * (0.6 + 0.4 * scale)
}

/// One tick of the leap, run before the generic brain: it owns the takeoff, the
/// arc and the landing, and [`super::step_move`] gives a leaping Slime its leap
/// velocity instead of a state goal. A non-Slime is untouched.
pub fn tick(w: &mut World, i: usize, target: Option<usize>) {
    if !w.units[i].alive || !is_slime(&w.units[i]) {
        return;
    }
    let time = w.time;
    if w.units[i].slime.next_hop < 0.0 {
        // Extracted `init` (`:18752`): the first takeoff is up to 0.38 s out.
        let r = w.rng.next_f32();
        w.units[i].slime.next_hop = time + FIRST_WAIT * r;
        return;
    }
    if w.units[i].slime.leaping {
        let elapsed = time - w.units[i].slime.hop_start;
        if elapsed >= HOP_TIME {
            land(w, i);
        } else {
            w.units[i].slime.lift = lift_at(w.units[i].radius, elapsed);
        }
        return;
    }
    if w.units[i].stun > 0.0 || time < w.units[i].slime.next_hop {
        return;
    }
    take_off(w, i, target);
}

/// While a Slime is airborne its leap owns the body: hold the leap velocity and
/// integrate it. Returns true when it did, so the caller skips the state goal.
pub fn steers(w: &mut World, i: usize, dt: f32) -> bool {
    if !w.units[i].slime.leaping {
        return false;
    }
    w.units[i].vel = w.units[i].slime.leap;
    super::step_move::integrate(w, i, dt);
    true
}

/// Extracted landing (`:18759-18924`): clear the leap, emit `Hop`, then rest.
fn land(w: &mut World, i: usize) {
    let time = w.time;
    let scale = split_scale(&w.units[i]);
    let r = w.rng.next_f32();
    w.units[i].slime.leaping = false;
    w.units[i].slime.lift = 0.0;
    w.units[i].slime.leap = Vec2 { x: 0.0, y: 0.0 };
    w.units[i].vel = Vec2 { x: 0.0, y: 0.0 };
    w.units[i].slime.next_hop = time + rest(r, scale);
    // Extracted sound (`:18760-18766`): `Hop` at `radius / look.radius`.
    let size = w.units[i].radius / UNIT_DEFS[w.units[i].def].radius.max(1e-6);
    let who = super::voices::who(&w.units[i]);
    let x = w.units[i].pos.x;
    let width = w.w;
    w.sounds.emit_source(Sfx::Hop, size, x, width, who);
}

/// Extracted takeoff (`:18974-18979`): hold `R * (0.85 + 0.15 L) / O` for `O`.
fn take_off(w: &mut World, i: usize, target: Option<usize>) {
    let time = w.time;
    let scale = split_scale(&w.units[i]);
    let (dir, reach) = goal(w, i, target);
    let speed = reach * (0.85 + 0.15 * scale) / HOP_TIME;
    let leap = Vec2 {
        x: dir.x * speed,
        y: dir.y * speed,
    };
    let s = &mut w.units[i].slime;
    s.hop_start = time;
    s.next_hop = time;
    s.leaping = true;
    s.leap = leap;
    s.lift = 0.0;
    w.units[i].vel = leap;
}

/// The leap's direction and reach: at a target `min(62, max(8, distance))`
/// (`:18948-18949`), else a random heading at 21.7 (`:18960-18964`).
fn goal(w: &mut World, i: usize, target: Option<usize>) -> (Vec2, f32) {
    if let Some(t) = target {
        let dx = w.units[t].pos.x - w.units[i].pos.x;
        let dy = w.units[t].pos.y - w.units[i].pos.y;
        let d = dx.det_hypot(dy);
        if d > 1e-3 {
            return (
                Vec2 {
                    x: dx / d,
                    y: dy / d,
                },
                d.clamp(MIN_REACH, HOP_REACH),
            );
        }
    }
    let a = w.rng.next_f32() * TAU;
    (
        Vec2 {
            x: a.det_cos(),
            y: a.det_sin(),
        },
        IDLE_REACH,
    )
}

#[cfg(test)]
#[path = "slime_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "slime_bench.rs"]
mod bench;
