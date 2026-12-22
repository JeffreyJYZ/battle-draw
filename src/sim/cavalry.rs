//! Cavalry's own extracted brain (`c3e6031.pretty.js:15664-15769`).
//!
//! Cavalry is an `Animal` with a bespoke brain, not the generic ranged brain in
//! [`super::state`]. It never enters `Alert` at all: it `Advance`s outside the
//! charge band, `Charge`s inside it (with a 380 px hysteresis once charging),
//! tramples above `minSpeed`, and only `Engage`s when wet. The generic
//! six-state machine is kept for every other unit; this module maps Cavalry's
//! answer onto it and owns the Charge goal, hold timer and strike.

use super::defs::UNIT_DEFS;
use super::state;
use super::world::{Unit, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// Extracted `N` (`:15575`): the Charge goal speed and the lead-vector scale.
/// It is the trample profile's `fullSpeed` too (`:331`), so it is read from one
/// home rather than repeated.
pub const FULL_SPEED: f32 = super::specials::CAVALRY_FULL_SPEED;
/// Extracted `P.minSpeed` (`:15578`): below this the Charge does not trample.
pub const MIN_SPEED: f32 = super::specials::CAVALRY_MIN_SPEED;
/// Extracted `!m && d > 240` (`:15744`): the distance a non-charging Cavalry
/// switches from Advance to Charge.
pub const CHARGE_RANGE: f32 = 240.0;
/// Extracted `d > 380` (`:15744`): while already charging it keeps the Charge
/// up to the sight range, a hysteresis the `m` flag creates.
pub const CHARGE_KEEP: f32 = 380.0;
/// Extracted `Math.min(d / N, 0.4)` (`:15757`): how far ahead the lead goal
/// looks, capped at 0.4 s of the target's travel.
pub const LEAD_MAX: f32 = 0.4;
/// Extracted `0.8` (`:15766`): the trample hold's base seconds.
pub const HOLD_BASE: f32 = 0.8;
/// Extracted `t.rng.range(0.8, 1.25)` (`:15766`): the trample hold's jitter.
pub const HOLD_JITTER: (f32, f32) = (0.8, 1.25);
/// Extracted `u.radius[i] + u.radius[n] + 10` (`:15768`): the close-range
/// strike reach inside the Charge.
pub const CONTACT_PAD: f32 = 10.0;
/// Extracted `u.radius[i] + u.radius[n] + 8` (`:15733`): the wet Engage's
/// melee reach, two px tighter than the Charge's.
pub const ENGAGE_PAD: f32 = 8.0;

/// The state Cavalry's brain would set, given the generic machine's answer.
///
/// Order follows the brain: burn first (`:15675-15690`), then water
/// (`:15729-15731`), then `Advance`/`Charge` (`:15744-15756`). `Alert` never
/// comes out of it, which is the fix for the port's braking Cavalry: the
/// generic machine produced `Alert` for a unit the bundle keeps walking.
pub fn next_state(cur: u8, next: u8, dist: f32, wet: bool, burning: bool) -> u8 {
    if burning || next == state::FLEE {
        return state::FLEE;
    }
    if wet && dist <= CHARGE_KEEP {
        return state::ENGAGE;
    }
    if cur == state::CHARGE && dist <= CHARGE_KEEP {
        return state::CHARGE;
    }
    if dist <= CHARGE_RANGE {
        return state::CHARGE;
    }
    state::ADVANCE
}

/// The heading the vehicle steer would have: its velocity angle, or the drawn
/// `facing` when it is at rest. This port keeps one angle (`facing`), so the
/// bundle's separate `heading` is read off the velocity.
fn heading_of(u: &Unit) -> f32 {
    if u.vel.x.det_hypot(u.vel.y) > 1e-3 {
        u.vel.y.det_atan2(u.vel.x)
    } else {
        u.facing
    }
}

/// The Charge goal (`:15756-15766`): while the trample hold runs, straight along
/// the heading at `N`; otherwise a lead pursuit at `N`, aiming where the target
/// will be `min(d/N, 0.4)` s from now.
pub fn charge_goal(w: &World, i: usize, t: usize) -> Vec2 {
    let u = &w.units[i];
    if u.sub_state != 0 && w.time < u.timer {
        let h = heading_of(u);
        return Vec2 {
            x: h.det_cos() * FULL_SPEED,
            y: h.det_sin() * FULL_SPEED,
        };
    }
    let tp = w.units[t].pos;
    let dx = tp.x - u.pos.x;
    let dy = tp.y - u.pos.y;
    let d = dx.det_hypot(dy).max(0.001);
    let lead = (d / FULL_SPEED).min(LEAD_MAX);
    let x = dx + w.units[t].vel.x * lead;
    let y = dy + w.units[t].vel.y * lead;
    let a = x.det_hypot(y).max(0.001);
    Vec2 {
        x: x / a * FULL_SPEED,
        y: y / a * FULL_SPEED,
    }
}

/// The Charge's strike half (`:15763-15769`): a trample at speed arms the hold
/// timer, and a slow or wet charger at contact lands one melee blow instead.
pub fn strike(w: &mut World, i: usize, target: Option<usize>) {
    if w.units[i].sub_state != 0 && w.time >= w.units[i].timer {
        w.units[i].sub_state = 0;
    }
    if w.units[i].stun > 0.0 {
        return;
    }
    let wet = super::damage::wet(w, i);
    let speed = w.units[i].vel.x.det_hypot(w.units[i].vel.y);
    if speed >= MIN_SPEED && !wet {
        let hits = super::trample::run(w, i);
        if hits > 0 && w.units[i].sub_state == 0 {
            w.units[i].sub_state = 1;
            w.units[i].timer = w.time + HOLD_BASE * w.rng.range(HOLD_JITTER.0, HOLD_JITTER.1);
        }
        return;
    }
    if w.units[i].cooldown > 0.0 {
        return;
    }
    melee(w, i, target, CONTACT_PAD);
}

/// The wet Engage (`:15729-15743`): the bundle walks at `walkSpeed` and, at
/// `radius + radius + 8`, lands the ordinary targeted melee `X` (`:15888`),
/// never the radial trample. A live hold still wins, because the brain's hold
/// branch returns before it reaches Engage (`:15701-15720`).
pub fn engage(w: &mut World, i: usize, target: Option<usize>) {
    if w.units[i].stun > 0.0 {
        return;
    }
    if w.units[i].sub_state != 0 {
        if w.time < w.units[i].timer {
            return;
        }
        w.units[i].sub_state = 0;
    }
    // Extracted `u.cooldown[i] <= 0 && X(...)` (`:15742`): `X` sets the
    // cooldown at `:15896`, so a wet Engage lands one blow per cooldown.
    if w.units[i].cooldown > 0.0 {
        return;
    }
    melee(w, i, target, ENGAGE_PAD);
}

/// One targeted blow at `radius + radius + pad`, shared by the Charge's slow or
/// wet fallback and the wet Engage.
fn melee(w: &mut World, i: usize, target: Option<usize>, pad: f32) {
    let Some(t) = target else { return };
    let dx = w.units[t].pos.x - w.units[i].pos.x;
    let dy = w.units[t].pos.y - w.units[i].pos.y;
    let d = dx.det_hypot(dy);
    if d > w.units[i].radius + w.units[t].radius + pad {
        return;
    }
    let def = &UNIT_DEFS[w.units[i].def];
    let base = def.damage_per_hit.unwrap_or(0.0);
    let cd = def.attack_cooldown_s.unwrap_or(1.0);
    if base <= 0.0 || !w.units[t].alive {
        return;
    }
    w.units[i].stance.attack = 1.0;
    super::damage::apply(w, t, base, i as i32);
    w.units[i].cooldown = cd;
    let who = super::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::MeleeHit, 1.0, w.units[i].pos.x, w.w, who);
}

#[cfg(test)]
#[path = "cavalry_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cavalry_strike_tests.rs"]
mod strike_tests;

#[cfg(test)]
#[path = "cavalry_followup_tests.rs"]
mod followup_tests;
