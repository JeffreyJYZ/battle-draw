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
use crate::sim::fmath::Det;
use crate::types::Vec2;

pub use super::flock::{DEFAULT_SPREAD, SEPARATION_CAP, steer};

/// Extracted `B.d` (`c3e6031.pretty.js:11271`): a fully perched body sees 1.2x.
const CLIMB_SIGHT: f32 = 1.2;

/// The sight radius this unit uses right now: the wide one whenever `state != Idle`
/// or its cohort alarm is live, the narrow one otherwise (`c3e6031.pretty.js:6055`).
/// `Advance` is not `Idle`, so it takes the alert radius too, and full climb
/// multiplies the result (`R = ... * (climb ? B.d : 1)`, `:6059`).
pub fn sight_for(w: &World, i: usize) -> f32 {
    let d = &UNIT_DEFS[w.units[i].def];
    let cohort = w.units[i].cohort;
    let alert = w.units[i].state != super::state::IDLE
        || (cohort >= 0
            && w.cohorts
                .get(cohort as usize)
                .is_some_and(|c| c.alert > 0.0));
    // Re-recorded 2026-12-16 with the blind arm (`c3e6031.pretty.js:6056-6059`):
    // `R = (blind ? 55 : alert ? alertSightRange : sightRange) * (climb ? B.d : 1)`.
    // A blind unit keeps the 55 px even while alert, before the climb factor.
    let base = if w.units[i].blind {
        55.0
    } else {
        d.sight(alert)
    };
    if w.units[i].stance.climb >= 1.0 {
        base * CLIMB_SIGHT
    } else {
        base
    }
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

/// The range at which a holds-ground unit wants to stop closing. The bundle
/// measures `minDistance` centre to centre (`c3e6031.pretty.js:12889-12894`,
/// `:12992-12994`), so no radii are added and the weapon reach does not widen it.
pub fn standoff_range(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].min_distance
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
        // The bundle stores one jittered `reactTime[i]` at spawn
        // (`c3e6031.pretty.js:6935`) and arms from it, not from the bare def.
        let rt = w.units[i].react_time;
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
/// The bundle's `z()` (`c3e6031.pretty.js:12976-12995`) is the sole
/// `minDistance` backoff and belongs to the Sniper alone (`:20460`). Other
/// ranged defs follow `F()` (`:12964-12967`): no goal inside `range`, so they
/// stop and fire rather than walking into contact or stepping backwards. Melee
/// defs keep the incoming goal.
pub fn standoff_goal(w: &World, i: usize, target: usize, want: Vec2) -> Vec2 {
    let d = &UNIT_DEFS[w.units[i].def];
    // `F()` and `z()` are the ranged brain's combat movement laws. A routing
    // body uses `It()` instead (`c3e6031.pretty.js:11500-11536`); gating its
    // flee goal with `F()` left a Soldier standing where it should run.
    if w.units[i].state == super::state::FLEE {
        return want;
    }
    let tp = w.units[target].pos;
    let up = w.units[i].pos;
    let dx = tp.x - up.x;
    let dy = tp.y - up.y;
    let dist = (dx * dx + dy * dy).sqrt().max(1e-6);
    // `z()` is the bundle's only backoff, and only the Sniper declares
    // `holdsGround` (`c3e6031.pretty.js:20460`, `:12976-12995`). It measures
    // centre distance against `minDistance`; inside it the unit steps back out.
    if super::step_move::holds_ground(&w.units[i]) {
        let hold = standoff_range(w, i);
        if hold <= 0.0 || dist >= hold {
            return want;
        }
        let speed = (want.x * want.x + want.y * want.y).sqrt().max(0.0);
        return Vec2 {
            x: -dx / dist * speed,
            y: -dy / dist * speed,
        };
    }
    // `F()` (`c3e6031.pretty.js:12964-12967`) writes no goal once a ranged body
    // is inside its `range`: `o <= r || goal = ...walkSpeed*0.6`. Removing the
    // old radii-inflated backoff left these units free to walk into contact,
    // where a muzzle-offset projectile spawns past its target and never lands.
    if let Some(range) = d.attack_range
        && dist <= range
    {
        return Vec2 { x: 0.0, y: 0.0 };
    }
    want
}

/// The four sums `zt` writes on every think (`c3e6031.pretty.js:4382-4385`):
/// the weighted enemy mass inside 110 px, its direction and its total, plus the
/// `odds` ratio the morale formula reads. The flee goal starts from `-x, -y`
/// (`:11504-11505`), so one pass serves both.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Threat {
    /// `threatX`: `sum((dx / v) * R)` over the enemies inside the ring.
    pub x: f32,
    /// `threatY`: the same on the y axis.
    pub y: f32,
    /// `threat`: `sum(R)`, the scalar size of that pull.
    pub total: f32,
    /// `odds`: enemy strength over own side's strength.
    pub odds: f32,
}

/// The extracted `zt` sums (`c3e6031.pretty.js:4340-4386`), ported whole.
///
/// Every body inside `k = 110` px is weighted by `strength * (1 - v / k)`, with
/// `v >= 110` skipped (`m >= 12100`). There is no prop test: `zt` walks the
/// faction mask and the hill is an ordinary body in it (`:4356-4381`), so a
/// hill feeds `threat`/`odds` like any other unit. Self is skipped, the unit's own strength
/// seeds the denominator, and allies add to it too — a surrounded survivor is
/// not judged alone. Only enemies feed the directional sums, and a body closing
/// on the unit faster than 20 px/s is worth more: `R = j * (1 + min(T, 150) /
/// 150)` with `T = -(vx*dx + vy*dy) / v` (`:4376-4377`).
///
/// The radius matters on its own: a unit with nothing nearby has `odds == 0`,
/// so a quiet field carries no morale penalty. Reading the target's strength
/// regardless of distance left "bad odds" permanently latched, so a routed unit
/// could never reach the morale target it needs to rally (`:6141-6143`).
pub fn threat(w: &World, i: usize) -> Threat {
    /// Extracted `k` (`:4350`): the radius the strength sums read.
    const RADIUS: f32 = 110.0;
    /// `m >= 12100` (`:4368`): the squared radius compared with `>=`, not `>`.
    const RADIUS2: f32 = RADIUS * RADIUS;
    /// `T > 20` (`:4377`): a closing body above this speed is boosted.
    const CLOSING: f32 = 20.0;
    /// `min(T, 150) / 150` (`:4377`): the boost's cap.
    const CLOSING_CAP: f32 = 150.0;
    let p = w.units[i].pos;
    let team = w.units[i].team;
    let mut own = w.units[i].strength.max(0.1);
    let mut foe = 0.0f32;
    let mut x = 0.0f32;
    let mut y = 0.0f32;
    let mut total = 0.0f32;
    for (j, u) in w.units.iter().enumerate() {
        if j == i || !u.alive {
            continue;
        }
        let dx = u.pos.x - p.x;
        let dy = u.pos.y - p.y;
        let d2 = dx * dx + dy * dy;
        if d2 >= RADIUS2 {
            continue;
        }
        let v = d2.sqrt();
        let weight = u.strength * (1.0 - v / RADIUS);
        if u.team == team {
            own += weight;
            continue;
        }
        foe += weight;
        if v < 0.001 {
            // A body on top of this one has no direction to add (`:4375`).
            continue;
        }
        let closing = -(u.vel.x * dx + u.vel.y * dy) / v;
        let r = if closing > CLOSING {
            weight * (1.0 + closing.min(CLOSING_CAP) / CLOSING_CAP)
        } else {
            weight
        };
        x += (dx / v) * r;
        y += (dy / v) * r;
        total += r;
    }
    Threat {
        x,
        y,
        total,
        odds: (foe / own.max(0.1)).max(0.0),
    }
}

/// The extracted `odds` the morale formula reads: the enemy-to-own strength
/// ratio half of [`threat`].
pub fn odds(w: &World, i: usize, _target: Option<usize>) -> f32 {
    threat(w, i).odds
}

/// Turn a body toward its target (the extracted `face` write the brains do
/// before a shot, `c3e6031.pretty.js:12900`).
pub fn face_enemy(w: &mut World, i: usize, target: Option<usize>) {
    let Some(t) = target else { return };
    // The Grenadier brain writes its own face from the smoothed cluster aim
    // (`c3e6031.pretty.js:5024`), and its launch gate and muzzle read the body's
    // heading before that write (`:5038`, `:5054-5058`). A generic lead-at-target
    // write here would overwrite the heading the gate is meant to measure.
    // The Archer's brain does the same from its own smoothed aim
    // (`:22353-22354`).
    if matches!(
        UNIT_DEFS[w.units[i].def].name.as_str(),
        "Grenadier" | "Archer"
    ) {
        return;
    }
    let dx = w.units[t].pos.x - w.units[i].pos.x;
    let dy = w.units[t].pos.y - w.units[i].pos.y;
    // Unconditional, as the bundle writes it (`u.face[i] = Math.atan2(c, o)`):
    // two bodies exactly coincident give `atan2(0, 0) == 0`, so the unit turns
    // to face 0 rather than keeping a stale heading. Skipping the write left a
    // unit whose target stood on top of it unable to satisfy any aim gate
    // (`giant_start::start`'s `AIM_TOLERANCE`, the projectile `aimTolerance`),
    // so the pair stood in Engage at distance 0 and never struck.
    // Extracted `:12903-12906`: the Engage branch writes the heading from the
    // *lead* aim, `atan2(dy + vy*m, dx + vx*m)` with `m = d / projectileSpeed`,
    // and the shot's aim gate then compares that same heading. Facing the plain
    // position instead left the gate unsatisfiable for a moving target.
    let flight = match super::defs::UNIT_DEFS[w.units[i].def].projectile.as_ref() {
        Some(p) => {
            let d = dx.det_hypot(dy);
            d / p.speed_at(d.max(1.0)).max(1.0)
        }
        None => 0.0,
    };
    w.units[i].facing = (dy + w.units[t].vel.y * flight).det_atan2(dx + w.units[t].vel.x * flight);
}

#[cfg(test)]
#[path = "ai_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "ai_threat_tests.rs"]
mod threat_tests;

#[cfg(test)]
#[path = "ai_bundle_tests.rs"]
mod bundle_tests;

#[cfg(test)]
#[path = "ai_flock_tests.rs"]
mod flock_tests;
