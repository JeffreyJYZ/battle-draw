//! Roman `y` (`c3e6031.pretty.js:11893-11902`) and its two call sites
//! (`:5676` targetless drilled Charge, `:5711` ungrouped fallback).
//!
//! `y` has no reaction-time gate: a fresh contact (`contactAge < memory`)
//! wins, else held intel (`1 === hasIntel[g]`), else the target body's raw
//! position (not lane-projected). Contact and intel points are projected by
//! `v` ([`lane_point`]) exactly as `m` does.
//!
//! Both call sites write the movement goal directly at the brain's speed.
//! `ye.c` (`:11827-11848`) calls `nav.direction` when walls or mine-triggering
//! bodies make it eligible (after a mine block clears `los`); this port has no
//! nav grid (PARITY.md), so it always takes the straight normalised goal and
//! leaves `pathing` false, as the bundle does when `nav.direction` refuses.

use super::super::cohort_intel::lane_point;
use super::super::defs::UNIT_DEFS;
use super::super::state;
use super::super::world::World;
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// `y`'s memory argument at both Roman call sites (`:5676`, `:5711`).
pub const MEMORY: f32 = 5.0;
/// The fallback's strict 24 px deadband (`:5715`, `E.d(l, h) < 24`).
pub const DEADBAND: f32 = 24.0;

/// Extracted `y` (`:11893-11902`): fresh contact, else intel, else the target
/// body's raw position; `None` when all three arms decline.
pub fn point(w: &World, i: usize, target: Option<usize>, memory: f32) -> Option<Vec2> {
    let u = &w.units[i];
    let g = u.cohort;
    if g >= 0
        && let Some(c) = w.cohorts.get(g as usize)
    {
        if c.contact_age < memory {
            return Some(lane_point(w, i, g as usize, c.contact_x, c.contact_y));
        }
        if c.has_intel {
            return Some(lane_point(w, i, g as usize, c.intel_x, c.intel_y));
        }
    }
    target.and_then(|t| w.units.get(t).map(|t| t.pos))
}

/// The bundle's `c = g >= 0 && 1 === drilled[g]` (`:5615`) with this port's
/// per-def `drilled` flag and an existing cohort.
pub fn drilled(w: &World, i: usize) -> bool {
    let u = &w.units[i];
    u.cohort >= 0 && UNIT_DEFS[u.def].drilled && w.cohorts.get(u.cohort as usize).is_some()
}

/// The drilled charging branch's gate (`:5663`, `c && 1 === charging[g]`).
pub fn charging(w: &World, i: usize) -> bool {
    drilled(w, i) && w.cohorts[w.units[i].cohort as usize].charging
}

/// The fallback's gate (`:5710`): a drilled brush whose `c` is false, which
/// in this port is an ungrouped Roman (only the Roman declares `drilled`).
pub fn ungrouped(w: &World, i: usize) -> bool {
    UNIT_DEFS[w.units[i].def].drilled && !drilled(w, i)
}

/// `ye.c`'s direct-goal path (`:11844-11847`): normalise toward `p` at
/// `speed`, with a zero vector normalised by `1` as in the bundle.
fn approach(w: &World, i: usize, p: Vec2, speed: f32) -> Vec2 {
    let u = &w.units[i];
    let dx = p.x - u.pos.x;
    let dy = p.y - u.pos.y;
    let len = (dx * dx + dy * dy).sqrt();
    let len = if len == 0.0 { 1.0 } else { len };
    Vec2 {
        x: dx / len * speed,
        y: dy / len * speed,
    }
}

/// Targetless drilled Charge (`:5676`): `y(t, i, -1, 5, en)` then
/// `ye.c(t, i, en[0], en[1], runSpeed, false)`.
pub fn charge_goal(w: &World, i: usize) -> Option<Vec2> {
    if !charging(w, i) {
        return None;
    }
    let p = point(w, i, None, MEMORY)?;
    let speed = UNIT_DEFS[w.units[i].def].run_speed.unwrap_or(100.0);
    Some(approach(w, i, p, speed))
}

/// Outcome of the ungrouped fallback (`:5711-5726`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fallback {
    Idle,
    Advance { face: f32, want: Vec2 },
}

/// Ungrouped Roman fallback: `!y` is `Idle`; a returned point strictly inside
/// 24 px is `Idle`; otherwise `Advance`, face the point and walk at
/// `walkSpeed`.
pub fn fallback(w: &World, i: usize, target: Option<usize>) -> Fallback {
    let Some(p) = point(w, i, target, MEMORY) else {
        return Fallback::Idle;
    };
    let u = &w.units[i];
    let dx = p.x - u.pos.x;
    let dy = p.y - u.pos.y;
    if dx * dx + dy * dy < DEADBAND * DEADBAND {
        return Fallback::Idle;
    }
    let speed = UNIT_DEFS[u.def].walk_speed.unwrap_or(60.0);
    Fallback::Advance {
        face: dy.det_atan2(dx),
        want: approach(w, i, p, speed),
    }
}

/// The bundle's `_t.b` state write (`module 401 r`, `:11554-11556`): only a
/// change resets time.
pub fn set_state(w: &mut World, i: usize, s: u8) {
    if w.units[i].state != s {
        w.units[i].state = s;
        w.units[i].state_time = 0.0;
        w.units[i].timer = state::entry_timer(s, w.time);
    }
}

#[cfg(test)]
#[path = "roman_reaction_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "roman_fallback_tests.rs"]
mod fallback_tests;
