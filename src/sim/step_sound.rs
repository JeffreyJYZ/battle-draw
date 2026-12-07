//! Footsteps: the extracted footfall cadence and the per-brush step voice.
//!
//! The bundle's `footsteps` (`c3e6031.pretty.js:8375-8497`) is fed the units whose
//! walk phase crossed a footfall that frame (`:23962-23968`, set on
//! [`super::anim::Anim::footfall`] by [`super::sway`]) and turns the list into one
//! step voice per unit, throttled by a smoothed rate `stepsDue` (`:8394-8400`,
//! `:8494-8496`) capped at 24 starts a second (`:8398`).
//!
//! The Slime's `Hop` is not a footstep: it is the landing of its leap, emitted by
//! [`super::slime`] (`:18760-18766`).

use super::defs::UNIT_DEFS;
use super::world::{Unit, World};
use crate::audio::{Brush, Sfx};

/// Extracted cap on step starts per second, `Math.min(this.stepsDue, 24)` (`:8398`).
const STEP_RATE_MAX: f32 = 24.0;

/// One frame of footsteps, after every unit has stepped.
///
/// The reference's `stepsDue` is an exponential average (1 s time constant) of
/// the footfall rate, and each footfall unit then starts with probability
/// `min(stepsDue, 24) / stepsDue` (`:8398-8400`, `:8455`). The thinning draw is a
/// hash of (unit, tick), not the shared sim rng: a cosmetic coin must never
/// perturb the battle stream (the same reason [`super::stance`] hashes).
pub fn tick(w: &mut World, dt: f32) {
    let dt = dt.max(0.001);
    let mut heard = 0u32;
    for u in &w.units {
        if u.anim.footfall && eligible(u) {
            heard += 1;
        }
    }
    // Extracted smoothing (`:8494-8496`): `R = 1 - exp(-dt / 1)`.
    let r = 1.0 - (-dt).exp();
    w.steps_due += (heard as f32 / dt - w.steps_due) * r;
    let rate = w.steps_due.min(STEP_RATE_MAX);
    let chance = if w.steps_due > 0.0 {
        rate / w.steps_due
    } else {
        1.0
    };
    for i in 0..w.units.len() {
        if !w.units[i].anim.footfall || !eligible(&w.units[i]) {
            continue;
        }
        if super::stance::hash01(i, w.tick) >= chance {
            continue;
        }
        let speed = w.units[i].vel.x.hypot(w.units[i].vel.y);
        let run = UNIT_DEFS[w.units[i].def]
            .run_speed
            .unwrap_or(120.0)
            .max(1.0);
        // Extracted gait loudness `O(N, runSpeed)` (`:7395-7397`).
        let loud = 0.3 + 0.7 * (speed / run).min(1.0).powf(1.5);
        // Extracted crowd gain `(1 + m / 8) ^ -0.25` (`:8400`).
        let crowd = (1.0 + rate / 8.0).powf(-0.25);
        let mut who = super::voices::who(&w.units[i]);
        who.wet = super::stance::in_water(w, i);
        let x = w.units[i].pos.x;
        let width = w.w;
        w.sounds.emit_source(Sfx::Step, loud * crowd, x, width, who);
    }
    // Slime hop: the reference's Slime brain emits Hop when a leap lands
    // (`c3e6031.pretty.js:18760-18766`). This port has no leap state, so the
    // slime's locomotion cycle, the same footfall phase footsteps read, is the
    // cadence; its size is the radius ratio the reference passes (`:18764`).
    for i in 0..w.units.len() {
        if !w.units[i].anim.footfall || !hop_eligible(&w.units[i]) {
            continue;
        }
        let size = w.units[i].radius / UNIT_DEFS[w.units[i].def].radius.max(1e-6);
        w.sounds.emit_source(
            Sfx::Hop,
            size,
            w.units[i].pos.x,
            w.w,
            super::voices::who(&w.units[i]),
        );
    }
}

/// A living slime on the ground: only the Slime names `slime-hop` (`:7491-7494`).
fn hop_eligible(u: &Unit) -> bool {
    u.alive && u.z <= 0.0 && Brush::from_name(&UNIT_DEFS[u.def].name) == Brush::Slime
}

/// Extracted eligibility (`:8402-8414`): a living body on the ground whose brush
/// has a step buffer. People count except a Cavalry or Ninja, plus rats, the
/// heavy brushes, the mounted, apes and cheetahs; everything else is silent.
fn eligible(u: &Unit) -> bool {
    if !u.alive || u.z > 0.0 || u.stance.climb > 0.0 {
        return false;
    }
    let brush = Brush::from_name(&UNIT_DEFS[u.def].name);
    let people = brush.people() && !matches!(brush, Brush::Cavalry | Brush::Ninja);
    people
        || brush == Brush::Rat
        || matches!(brush, Brush::Giant | Brush::Boar | Brush::Dragon)
        || matches!(brush, Brush::Cavalry | Brush::Horse | Brush::ApeCavalry)
        || brush == Brush::Ape
        || brush == Brush::Cheetah
}

#[cfg(test)]
#[path = "step_sound_tests.rs"]
mod tests;
