//! The Alligator's carry hook (`c3e6031.pretty.js:2186-2217`): hold a jawed
//! victim at the snout, maul it, and release it with a sideways toss. Runs at
//! the bundle's pre-stun call (`:6166-6168`), like the Cheetah's and Ninja's.

use super::{
    BUNDLE_DT, CARRY_DAMAGE, CARRY_STUN, CARRY_Z, RELEASE_SPEED, RELEASE_Z, SNOUT, WOBBLE,
    WOBBLE_RATE,
};
use crate::sim::fmath::Det;
use crate::sim::world::World;

pub(super) fn run(w: &mut World, i: usize) {
    if w.units[i].alligator.jaws == 0 {
        return;
    }
    let e = victim(w, i);
    let gone = match e {
        None => true,
        Some(e) => w.units[e].hp <= 0.0,
    };
    if gone || w.units[i].hp <= 0.0 || w.time >= w.units[i].alligator.jaws_until {
        release(w, i, e);
        return;
    }
    if let Some(e) = e {
        hold(w, i, e);
    }
}

/// Extracted `_` (`:2366-2369`): `jaws - 1` while that body is alive and its
/// generation still matches the one grabbed.
fn victim(w: &World, i: usize) -> Option<usize> {
    let j = w.units[i].alligator.jaws - 1;
    if j < 0 {
        return None;
    }
    let e = j as usize;
    let u = w.units.get(e)?;
    (u.alive && u.generation == w.units[i].alligator.jaws_gen).then_some(e)
}

/// Extracted release (`:2191-2199`): clear the jaws, and for a still-resolved
/// victim drop the hurled flag and toss it 70 sideways, at least 1 px up.
fn release(w: &mut World, i: usize, e: Option<usize>) {
    w.units[i].alligator.jaws = 0;
    let Some(e) = e else {
        return;
    };
    w.units[e].hurled = false;
    let n = if w.rng.next_f32() < 0.5 { 1.0 } else { -1.0 };
    let h = w.units[i].facing;
    w.units[e].vel.x = RELEASE_SPEED * -h.det_sin() * n;
    w.units[e].vel.y = RELEASE_SPEED * h.det_cos() * n;
    w.units[e].z = w.units[e].z.max(RELEASE_Z);
}

/// Extracted hold (`:2200-2216`): pin the victim to the snout with a wobble,
/// inherit the attacker's velocity, flatten z and spin, stun, then maul.
fn hold(w: &mut World, i: usize, e: usize) {
    let h = w.units[i].facing;
    let n = if h.det_cos() >= 0.0 { 1.0 } else { -1.0 };
    let o = w.units[i].radius;
    let wobble = WOBBLE * (WOBBLE_RATE * w.time + i as f32).det_sin();
    let (xi, yi, vx, vy) = (
        w.units[i].pos.x,
        w.units[i].pos.y,
        w.units[i].vel.x,
        w.units[i].vel.y,
    );
    let v = &mut w.units[e];
    v.pos.x = xi + n * o * SNOUT + wobble;
    v.pos.y = yi + 1.0;
    v.vel.x = vx;
    v.vel.y = vy;
    v.z = CARRY_Z * o;
    v.vz = 0.0;
    v.anim.fx.spin = 0.0;
    v.stun = v.stun.max(CARRY_STUN);
    // No `pz` field: this port keeps one z, so the bundle's `pz = z` has
    // nothing to write; the renderer interpolates nothing here.
    crate::sim::damage::apply(w, e, CARRY_DAMAGE * BUNDLE_DT, i as i32);
}
