//! The colony's pour: how many ants go out and how often, the extracted
//! `le`/`oe` guards (`c3e6031.pretty.js:4664-4695`).
//!
//! Split from `colony_forage.rs` so the walk and the budget stay apart: that file
//! owns one ant's trip, this one owns the hill's decision to send it.

use super::ant;
use super::colony::Colony;
use super::colony_consts::{EGG_CAP, FORAGE_OUT_CAP, LIVE_CAP};
use super::world::World;

/// The extracted forage pour (`c3e6031.pretty.js:4687-4695`), guarded by
/// `Vt[e] < 4 && l + eggs < 40 && Qt[e] < 15`: spend a worker on a fresh forager
/// aimed at a random point 60-300 px out, then wait
/// `1.6 * rng.range(0.6, 1.4)` before the next.
pub(super) fn pour_forager(w: &mut World, colony: &mut Colony) {
    if w.time < colony.next_spawn {
        return;
    }
    if ant::out_foraging(w, colony) >= FORAGE_OUT_CAP
        || colony.workers + colony.soldiers + colony.eggs >= EGG_CAP
        || ant::live_ants(w, colony) >= LIVE_CAP
    {
        return;
    }
    // `le` spends a worker, or returns -1 when there is none (`:4714`).
    if colony.pick(false).is_none() {
        return;
    }
    if colony.pour_forager(w).is_none() {
        // The live cap refused the spawn, so give the worker back.
        colony.workers += 1;
    }
}
