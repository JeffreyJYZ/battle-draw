//! The Slime's whole-body squash, the bundle's `gt` hop factor.
//!
//! In the pose pass a hopper multiplies `gt` by its hop terms (`c3e6031.pretty.js:24102-24108`):
//! in the air `1 - 0.12 sin(pi e)`, and on the ground an anticipation pulse
//! `1 + 0.12 V(1 - (timer - time) / 0.14)` plus a landing pulse
//! `1 + 0.22 V(1 - (t - hop) / 0.16)` once it has hopped, `V` the unit clamp. The draw pass then
//! scales the quad by it: `x * gt`, `y / gt` (`:26205-26227`). The port stores one factor per unit
//! so the field can hand it to the renderer with the rest of the motion row.

use super::{Effects, UNIT_SLOTS};
use crate::sim::slime::HOP_TIME;
use crate::sim::world::World;

/// The in-air squash depth, `0.12` (`:24103`).
pub const AIR: f32 = 0.12;
/// The landing pulse's height, `0.22` (`:24108`).
pub const LAND: f32 = 0.22;
/// The anticipation pulse's window, seconds (`:24107`).
pub const PRE: f32 = 0.14;
/// The landing pulse's window, seconds (`:24108`).
pub const POST: f32 = 0.16;

fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

/// The pre-leap coil, `1 + 0.12 V(1 - (timer - time) / 0.14)` (`:24107`): the body flattens
/// and widens over the last [`PRE`] seconds before takeoff, growing linearly to [`AIR`] at the
/// deadline. Identical to the rest factor `1` outside that window.
pub fn coil(time: f32, timer: f32) -> f32 {
    1.0 + AIR * clamp01(1.0 - (timer - time) / PRE)
}

/// The bundle's `gt` hop factor at `time`: `hop_start` is when the leap left the ground and
/// `timer` its takeoff deadline (`next_hop`). `1` at rest, under it in the air, over it on the
/// landing and anticipation pulses.
pub fn hop_squash(time: f32, hop_start: f32, timer: f32) -> f32 {
    let t = time - hop_start;
    if timer <= hop_start && (0.0..HOP_TIME).contains(&t) {
        return 1.0 - AIR * (std::f32::consts::PI * t / HOP_TIME).sin();
    }
    let pre = coil(time, timer);
    if hop_start > 0.0 {
        pre + LAND * clamp01(1.0 - (t - HOP_TIME) / POST)
    } else {
        pre
    }
}

/// Fill each unit's squash from its hop state. A unit that has never hopped (`hop_start` and
/// `next_hop` both negative, every non-Slime) is exactly at rest.
pub(super) fn update(e: &mut Effects, w: &World) {
    let n = w.units.len().min(UNIT_SLOTS);
    for i in 0..n {
        let s = &w.units[i].slime;
        e.squash[i] = if s.hop_start < 0.0 && s.next_hop < 0.0 {
            1.0
        } else {
            hop_squash(w.time, s.hop_start, s.next_hop)
        };
    }
    for v in e.squash[n..].iter_mut() {
        *v = 1.0;
    }
}

#[cfg(test)]
#[path = "squash_tests.rs"]
mod tests;
