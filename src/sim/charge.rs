//! The drilled cohort's Charge, the emitter the Roman gate rows need.
//!
//! The reference runs this inside each drilled unit's brain
//! (`c3e6031.pretty.js:5615-5630`): the first tick a drilled body is inside
//! 90 px of its target the cohort emits `Charge` once, at the cohort's centre,
//! with the cohort's own live size. Routing turns a Roman at `size >= 3` into
//! `roman-charge` and adds `roman-charge-crowd` at `>= 11`
//! (`route::arms::charge`).

use super::defs::UNIT_DEFS;
use super::world::World;

/// Extracted `d < 90` (`c3e6031.pretty.js:5621`): the range at which a drilled
/// cohort starts its charge. [`super::world::World::sync_cohorts`] reads the
/// same ring to drop the flag once the cohort is out of contact.
pub const CHARGE_RANGE: f32 = 90.0;

/// Extracted drilled charge (`c3e6031.pretty.js:5615-5630`): a drilled body
/// that first closes inside [`CHARGE_RANGE`] makes its cohort emit `Charge`
/// once, at the cohort centroid and the cohort's live size. Any other brush is
/// ignored, so only a Roman cohort reaches the `roman-charge` arms.
pub fn drilled(w: &mut World, i: usize, dist: Option<f32>) {
    if !UNIT_DEFS[w.units[i].def].drilled {
        return;
    }
    let Some(d) = dist else { return };
    if d >= CHARGE_RANGE {
        return;
    }
    let cohort = w.units[i].cohort;
    if cohort < 0 {
        return;
    }
    let g = cohort as usize;
    let Some(c) = w.cohorts.get(g) else { return };
    if c.charging || c.size == 0 {
        return;
    }
    let size = c.size as f32;
    let (cx, cy) = centre(w, g);
    w.cohorts[g].charging = true;
    let who = super::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::Charge, size, cx, w.w, who);
}

/// The live cohort's centroid, the reference's `groups.cx/cy` (`:5626-5627`).
fn centre(w: &World, g: usize) -> (f32, f32) {
    let mut sx = 0.0;
    let mut sy = 0.0;
    let mut n = 0u32;
    for u in w.units.iter().filter(|u| u.alive && u.cohort == g as i32) {
        sx += u.pos.x;
        sy += u.pos.y;
        n += 1;
    }
    if n == 0 {
        (w.w * 0.5, w.h * 0.5)
    } else {
        (sx / n as f32, sy / n as f32)
    }
}

#[cfg(test)]
#[path = "charge_tests.rs"]
mod tests;
