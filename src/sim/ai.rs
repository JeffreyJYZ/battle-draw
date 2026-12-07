//! Per-unit AI fields: sight, reaction delay, standoff, hunt range and flock.
//!
//! The reference does **not** run one generic tree. Each definition carries its
//! own `sightRange`, `alertSightRange`, `reactionTime`, `huntRange`,
//! `minDistance`, `drilled` and a `flock` block, and the brains read them
//! (`module466.txt:45-77` for the Soldier; `c3e6031.pretty.js:6155-6200` is the
//! per-unit brain dispatch that consumes them).
//!
//! Extracted behaviour this module owns:
//!
//! - **Sight**: a unit notices an enemy within `sightRange`, or
//!   `alertSightRange` once its cohort is already alert (`:6044`, `R = (blind ?
//!   55 : alert ? alertSightRange : sightRange)`).
//! - **Reaction delay**: a newly sighted target sets `react = reactionTime`
//!   (`:6170-6174`) and the brain spends it standing (`:6175-6177`,
//!   `if (u.react[i] > 0) { u.react[i] -= dt; continue }`).
//! - **Standoff**: a ranged unit holds `minDistance` from its target instead of
//!   walking into contact (`minDistance: 120` for the Soldier, `250` for the
//!   Sniper, `180` for the Mage, `200` for the Archer).
//! - **Hunt range**: how far past sight a unit will keep chasing; `1/0` in the
//!   bundle means it never gives up ([`defs::UNLIMITED`]).
//! - **Flock**: separation (a push out of a neighbour's personal space),
//!   alignment and cohesion toward the cohort average, scaled per state by
//!   `flockByState` (`c3e6031.pretty.js:16902-16941`).

use super::defs::{UNIT_DEFS, UNLIMITED};
use super::world::World;
use crate::types::Vec2;

pub use super::flock::{DEFAULT_SPREAD, SEPARATION_CAP, steer};

/// The sight radius this unit uses right now: the wide one once its cohort is
/// already alerted, the narrow one otherwise (`c3e6031.pretty.js:6044`).
pub fn sight_for(w: &World, i: usize) -> f32 {
    let d = &UNIT_DEFS[w.units[i].def];
    let alert = w.units[i].state != super::state::IDLE && w.units[i].state != super::state::ADVANCE;
    d.sight(alert)
}

/// How far this unit is willing to chase: its sight radius, extended by the
/// declared hunt range. `UNLIMITED` (the bundle's `1/0`) never limits.
pub fn hunt_radius(w: &World, i: usize) -> f32 {
    let sight = sight_for(w, i);
    let hunt = UNIT_DEFS[w.units[i].def].hunt_range;
    if hunt >= UNLIMITED {
        f32::INFINITY
    } else {
        sight.max(hunt)
    }
}

/// The range at which this unit wants to stop closing: its attack reach, or its
/// declared `minDistance` when that is further out.
pub fn standoff_range(w: &World, i: usize) -> f32 {
    let d = &UNIT_DEFS[w.units[i].def];
    let reach = super::step::engage_range(&w.units[i]);
    // `minDistance` is measured between bodies in the bundle (it is compared
    // against the edge-to-edge gap), so the two radii are added back on.
    let standoff = d.min_distance + w.units[i].radius + d.radius;
    reach.max(standoff)
}

/// Extracted reaction bookkeeping (`c3e6031.pretty.js:6155-6177`): a target that
/// changed this tick arms `react` from the unit's `reactionTime`; an unchanged
/// target leaves the countdown running. Returns true while the unit is still
/// standing in its reaction pause, during which it must not steer or attack.
pub fn tick_reaction(w: &mut World, i: usize, target: Option<usize>, dt: f32) -> bool {
    // The previous target lives on the unit's `react` arming, so a changed
    // target is detected by comparing the acquired target with the one the
    // last reaction was armed for.
    if target.is_some() && w.units[i].react_target != target {
        let rt = UNIT_DEFS[w.units[i].def].reaction_time;
        w.units[i].react = rt;
        w.units[i].react_target = target;
    }
    if w.units[i].react > 0.0 {
        w.units[i].react -= dt;
        return true;
    }
    false
}

/// Stop short of the target: given the straight-line goal velocity `want`,
/// return a goal that holds `standoff_range` instead of closing inside it.
/// Beyond the standoff a unit closes normally; inside it a ranged unit backs
/// off, which is what keeps a Soldier at 120 px from what it shoots.
pub fn standoff_goal(w: &World, i: usize, target: usize, want: Vec2) -> Vec2 {
    let d = &UNIT_DEFS[w.units[i].def];
    if d.min_distance <= 0.0 {
        return want;
    }
    let tp = w.units[target].pos;
    let up = w.units[i].pos;
    let dx = tp.x - up.x;
    let dy = tp.y - up.y;
    let dist = (dx * dx + dy * dy).sqrt().max(1e-6);
    let hold = standoff_range(w, i);
    if dist >= hold {
        return want;
    }
    // Inside the hold: step back out along the same line, at the unit's pace.
    let speed = (want.x * want.x + want.y * want.y).sqrt().max(0.0);
    Vec2 {
        x: -dx / dist * speed,
        y: -dy / dist * speed,
    }
}

/// Enemy-to-self strength ratio inside sight, the extracted `odds` (`u.odds[i]`)
/// that the morale formula reads (`c3e6031.pretty.js:6090`). 1.0 when nothing
/// is nearby, so a quiet field carries no morale penalty.
pub fn odds(w: &World, i: usize, target: Option<usize>) -> f32 {
    let Some(t) = target else { return 1.0 };
    let me = w.units[i].strength.max(0.1);
    (w.units[t].strength / me).max(0.0)
}

/// Turn a body toward its target (the extracted `face` write the brains do
/// before a shot, `c3e6031.pretty.js:12900`).
pub fn face_enemy(w: &mut World, i: usize, target: Option<usize>) {
    let Some(t) = target else { return };
    let dx = w.units[t].pos.x - w.units[i].pos.x;
    let dy = w.units[t].pos.y - w.units[i].pos.y;
    if dx.abs() > 1e-3 || dy.abs() > 1e-3 {
        w.units[i].facing = dy.atan2(dx);
    }
}

#[cfg(test)]
#[path = "ai_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "ai_flock_tests.rs"]
mod flock_tests;
