//! The colony ant's defence arm, the extracted brain (`module527.txt:177-198`).
//!
//! A colony keeps one remembered foe (`col.foe`, with `col.foeGen`), recorded by
//! `onDamaged` (`:445-452`) and dropped once it is stale (`:177-182`). An ant of
//! that colony drops what it is doing and defends when its sighted foe is near
//! the hill, adjacent to itself, equal to that remembered foe, or when it is
//! already defending (`:183-198`).
//!
//! Split from `colony.rs` so the loop stays a loop and this arm stays readable.

use super::ant;
use super::colony::Colony;
use super::colony_consts::{ANT_ARM, SCOUT_ARM};
use super::hill::ALARM_ON_DAMAGE;
use super::state;
use super::world::{Unit, World};
use crate::sim::fmath::Det;

/// Extracted `T = 3` (`module527.txt:75`): the timer a defending ant takes,
/// `u.timer[i] = t.time + T` (`:195`).
pub const DEFEND_HOLD: f32 = 3.0;
/// Extracted adjacency reach (`module527.txt:191`): a foe whose edge is within
/// this many px of the ant's edge arms its defence.
pub const ADJACENT_REACH: f32 = 30.0;

/// Extracted `L = 60` (`module527.txt:374`), added to `M = 110` in the ant's
/// `onDamaged` ring: a hit on an ant within 170 px of the colony centre arms it.
pub const ANT_DAMAGE_NEAR: f32 = 60.0;
/// The full `M + L` ring (`module527.txt:367`).
pub const ANT_DAMAGE_ARM: f32 = ANT_ARM + ANT_DAMAGE_NEAR;

/// Extracted arming reach around the hill,
/// `M + (settled ? hill.radius : 40)` (`c3e6031.pretty.js:14818-14819`),
/// `M = 110` (`module527.txt:63`). A colony with no hill yet arms at 110 + 40.
pub fn arm_reach(w: &World, colony: &Colony) -> f32 {
    colony
        .hill_unit
        .and_then(|i| w.units.get(i))
        .map_or(ANT_ARM + SCOUT_ARM, |h| ANT_ARM + h.radius)
}

/// The extracted `r` (`module527.txt:185-186`): a foe is within the hill's reach.
pub fn near_hill(w: &World, colony: &Colony, u: &Unit) -> bool {
    (u.pos.x - colony.hill.x).det_hypot(u.pos.y - colony.hill.y) - u.radius < arm_reach(w, colony)
}

/// The extracted `c` (`module527.txt:188-191`): two bodies' edges are within
/// [`ADJACENT_REACH`].
pub fn adjacent(a: &Unit, b: &Unit) -> bool {
    (a.pos.x - b.pos.x).det_hypot(a.pos.y - b.pos.y) - a.radius - b.radius < ADJACENT_REACH
}

/// The ant `onDamaged` hook (`module527.txt:356-371`): a known attacker that
/// hits an ant inside [`ANT_DAMAGE_ARM`] of the colony centre, or an ant already
/// defending, arms the 5 s alarm and becomes the remembered foe. The hill need
/// not be hit. A colony with no living hill is `Scouting`, not `Settled`
/// (`c3e6031.pretty.js:22029`, `:4504`), so it ignores the hook.
///
/// `damage::apply` stamps the attacker on the ant's `last_attacker`; the colony
/// tick consumes it once, the way the hill's own hook consumes its stamp
/// (`hill.rs:98-105`). The retreat trigger still runs in the damage applier.
pub fn on_ant_damaged(w: &World, colony: &mut Colony, i: usize, attacker: i32) {
    if attacker < 0 || !colony.alive {
        return;
    }
    let Ok(a) = usize::try_from(attacker) else {
        return;
    };
    let Some(foe) = w.units.get(a) else { return };
    let ant = &w.units[i];
    if !ant::owns(ant, colony) || !ant.alive {
        return;
    }
    let settled = colony
        .hill_unit
        .and_then(|h| w.units.get(h))
        .is_some_and(|h| h.alive && h.hp > 0.0);
    if !settled {
        return;
    }
    let d = (ant.pos.x - colony.hill.x).det_hypot(ant.pos.y - colony.hill.y);
    if d >= ANT_DAMAGE_ARM && ant.sub_state != state::ANT_DEFENDING {
        return;
    }
    colony.alarm_until = w.time + ALARM_ON_DAMAGE;
    colony.foe = Some(a);
    colony.foe_gen = foe.generation;
}

/// Arm every ant this colony owns against the foe it is looking at. Runs after
/// the unit step, the way the extracted brain runs inside the unit update.
pub fn arm(w: &mut World, colony: &Colony) {
    let remembered = colony.foe;
    for i in 0..w.units.len() {
        let u = &w.units[i];
        if !u.alive || !ant::owns(u, colony) {
            continue;
        }
        let Some(e) = u.target else { continue };
        if e >= w.units.len() || !w.units[e].alive {
            continue;
        }
        let foe = &w.units[e];
        let armed = near_hill(w, colony, foe)
            || adjacent(u, foe)
            || remembered == Some(e)
            || u.sub_state == state::ANT_DEFENDING;
        if armed {
            let u = &mut w.units[i];
            u.sub_state = state::ANT_DEFENDING;
            u.timer = w.time + DEFEND_HOLD;
            u.target = Some(e);
        }
    }
}

#[cfg(test)]
#[path = "colony_defend_tests.rs"]
mod tests;
