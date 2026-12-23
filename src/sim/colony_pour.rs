//! The colony's pour: how many ants go out and how often, the extracted
//! `le`/`oe` guards (`c3e6031.pretty.js:4664-4695`), the alarm window
//! (`:4649-4659`) and the corpse claim every pour takes (`:4670-4677`).
//!
//! Split from `colony_forage.rs` so the walk and the budget stay apart: that file
//! owns one ant's trip, this one owns the hill's decision to send it.

use super::ant;
use super::colony::Colony;
use super::colony_consts::{
    ALARM_POUR, CARRY_POUR, CLAIM_DROP, CORPSE_RADIUS, EGG_CAP, FORAGE_OUT_CAP, LIVE_CAP,
};
use super::state;
use super::world::{UnitKind, World};
use crate::sim::fmath::Det;

/// The extracted pour tail (`c3e6031.pretty.js:4669-4696`), after the alarm and
/// foe arms: `nextOut`/worker gate, corpse claim, Digging, then forage.
///
/// `indoors` is the bundle's `c` snapshot from `:4566`, taken before the egg
/// cycle; every gate below reads it as `l => c + Qt` does.
pub(super) fn pour_forager(w: &mut World, colony: &mut Colony, indoors: u32) {
    // `if (v < col.nextOut[e] || 0 === col.workers[e]) return` (`:4669`).
    if w.time < colony.next_spawn || colony.workers == 0 {
        return;
    }
    // A corpse on the ground is worth more than a forage run, and the bundle
    // pours for it before the dig and forage arms (`:4670`).
    if pour_corpse_claim(w, colony) {
        return;
    }
    // Digging comes before foraging (`:4678-4686`): it spends a worker and
    // re-arms `nextOut` on its own cadence.
    if super::colony_dig::pour(w, colony, indoors) {
        return;
    }
    // `Vt[e] < 4 && l + eggs < 40 && Qt[e] < 15` (`:4687`).
    if ant::out_foraging(w, colony) >= FORAGE_OUT_CAP
        || indoors + colony.eggs >= EGG_CAP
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

/// The extracted alarm pour (`c3e6031.pretty.js:4649-4659`):
///
/// ```text
/// if (time < col.alarmUntil[e]) {
///   if (time >= col.nextPour[e]) {
///     for (o = 0, r = max(1, aimY[hill]); o < r && indoors > 0; o++)
///       le(t, e, Defending, o);
///     col.nextPour[e] = time + 0.08;
///   }
///   return;
/// }
/// ```
///
/// `aimY[hill]` is the colony's own width, ported as the hill's `aim.y`.
pub(super) fn pour_alarm(w: &mut World, colony: &mut Colony) {
    if w.time < colony.next_pour {
        return;
    }
    let width = colony
        .hill_unit
        .map_or(1, |i| w.units.get(i).map_or(1, |h| h.aim.y.max(1.0) as u32));
    for _ in 0..width {
        if colony.workers + colony.soldiers == 0 {
            break;
        }
        // `le(t, e, Defending, o)` spends the reserve and stamps the sub-state.
        // The alarm arm has no `Qt[e] < 15` test (`c3:4651-4657`); that cap
        // belongs to the forage and corpse arms (`:4665`, `:4670`).
        let Some(soldier) = colony.pick(true) else {
            break;
        };
        if ant::spawn_ant(w, colony, soldier, state::ANT_DEFENDING).is_none() {
            colony.absorb(soldier);
            break;
        }
    }
    colony.next_pour = w.time + ALARM_POUR;
}

/// The extracted corpse claim (`c3e6031.pretty.js:4670-4677`): a colony with a
/// claimed corpse and room under the live cap pours one ant aimed at it, in the
/// `Carrying` sub-state, and records the haul. It keeps pouring until the body
/// has the `ae` haulers it wants (`:4414-4418`, `:4612-4620`).
///
/// Returns true when an ant was poured for a corpse.
pub(crate) fn pour_corpse_claim(w: &mut World, colony: &mut Colony) -> bool {
    // The extracted corpse pour sits under the same live cap as the forage one,
    // `m >= 0 && Qt[e] < 15` (`c3e6031.pretty.js:4670`).
    if ant::live_ants(w, colony) >= LIVE_CAP {
        return false;
    }
    // Spend the worker first: a claim held for a colony with nothing to send
    // would squat the corpse forever.
    let Some(soldier) = colony.pick(false) else {
        return false;
    };
    // A body this colony already claims keeps receiving ants until it has its
    // extracted hauler count; otherwise scan for a fresh one.
    let corpse = match haul::understaffed(w, colony) {
        Some(c) => c,
        None => match claim_target(w, colony) {
            Some(c) => c,
            None => {
                colony.absorb(soldier);
                return false;
            }
        },
    };
    let Some(idx) = ant::spawn_ant(w, colony, soldier, state::ANT_CARRYING) else {
        colony.absorb(soldier);
        w.units[corpse].corpse = super::corpse::Corpse::default();
        return false;
    };
    // `:4672-4674`: the corpse index lands in `aimX`, its spawn time in `aimY`.
    w.units[idx].aim = w.units[corpse].pos;
    w.units[idx].haul = Some(corpse);
    let spawn = w.units[corpse].corpse.claimed_at;
    w.units[idx].forage_timer = spawn;
    colony.hauls.push((corpse, idx));
    let jitter = w.rng.range(0.6, 1.4);
    colony.next_spawn = w.time + CARRY_POUR * jitter;
    true
}

#[path = "colony_haul.rs"]
mod haul;

#[cfg(test)]
#[path = "colony_pour_tests.rs"]
mod tests;

/// The corpse this colony may claim right now: a dead, uneaten body within
/// [`CORPSE_RADIUS`] that no colony already holds, the extracted claim scan
/// (`c3e6031.pretty.js:4597-4620`). A claim older than [`CLAIM_DROP`] is dropped
/// and its body released first (`:4604-4610`).
pub(crate) fn claim_target(w: &mut World, colony: &Colony) -> Option<usize> {
    // Stale claims release their corpse, the `letLie` arm at `:4604-4610`.
    for u in w.units.iter_mut() {
        if u.corpse.claimed_by != 0 && !u.corpse.eaten && w.time - u.corpse.claimed_at > CLAIM_DROP
        {
            u.corpse = super::corpse::Corpse::default();
        }
    }
    let hill = colony.hill;
    let mut best: Option<(usize, f32)> = None;
    for (i, u) in w.units.iter().enumerate() {
        if u.alive || !u.corpse.claimable() {
            continue;
        }
        // Extracted `ne(t, s)` (`c3e6031.pretty.js:4400-4409`): a colony never
        // eats its own kind — ants, soldier ants, zombie ants and hills are all
        // skipped by the claim scan (`:6717`).
        if matches!(
            u.kind,
            UnitKind::Ant | UnitKind::SoldierAnt | UnitKind::AntHill
        ) {
            continue;
        }
        let d = (u.pos.x - hill.x).det_hypot(u.pos.y - hill.y);
        if d > CORPSE_RADIUS {
            continue;
        }
        if best.is_none_or(|(_, bd)| d < bd) {
            best = Some((i, d));
        }
    }
    let (i, _) = best?;
    w.units[i].corpse.claimed_by = colony.spawning;
    w.units[i].corpse.claimed_at = w.time;
    Some(i)
}
