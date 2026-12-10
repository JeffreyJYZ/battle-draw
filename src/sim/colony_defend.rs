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
use super::state;
use super::world::{Unit, World};
use crate::sim::fmath::Det;

/// Extracted `T = 3` (`module527.txt:75`): the timer a defending ant takes,
/// `u.timer[i] = t.time + T` (`:195`).
pub const DEFEND_HOLD: f32 = 3.0;
/// Extracted adjacency reach (`module527.txt:191`): a foe whose edge is within
/// this many px of the ant's edge arms its defence.
pub const ADJACENT_REACH: f32 = 30.0;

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
