//! Colony behaviour, ported from SIM-EXTRACTION.md §3 and the extracted ant
//! brain (`module527.txt`).
//!
//! Spawn rule as extracted:
//! ```text
//! spawn(colony, state):
//!   if state==Defending and soldiers>0: type=SoldierAnt; soldiers--
//!   else: if workers==0: return -1; type=Ant; workers--
//!   spawn at hill position; subState=state; timer=now+SPAWN_HOLD
//! ```
//!
//! The ant carries a six-value `subState` (`O` in `module527.txt:65-71`):
//! `Home, Digging, Defending, Foraging, Returning, Carrying`. `Carrying` is the
//! retreat-on-damage path: an ant whose `subState` is the mid-strike marker (`2`)
//! and which takes at least `0.3 * maxHp` in a single blow retreats
//! (`c3e6031.pretty.js:23353-23356`), and its strike sets that marker.
//!
//! # How a colony is fed
//!
//! The bundle's colony starts with **nothing** (`c3e6031.pretty.js:22090-22096`
//! zeroes `workers`, `soldiers`, `food`, `eggs`). It is fed by its own ants
//! walking home: an ant that comes within 5 px of the hill is absorbed
//! (`module527.txt:341-352`) and adds one to `workers`, and one that arrives as
//! `Returning` also banks `0.3` food (`:348`). A colony therefore only ever
//! grows from ants that exist, which for a fresh battle means the ants the
//! drawing placed — they attach at `Ant.init` (`:151`) and walk in.

use super::ant;
use super::colony_forage;
use super::world::World;
use crate::types::Vec2;

pub use super::colony_consts::{
    CARRYING, DEFENDING, DIGGING, EGG_CAP, FOOD_PER_EGG, FORAGE_OUT_CAP, FORAGING, HATCH_INTERVAL,
    HOME, LIVE_CAP, MAX_ALIVE, RETURNING, SOLDIER_FROM, SOLDIER_SHARE, SPAWN_HOLD, digger_target,
};
use super::state;

#[derive(Clone, Debug)]
pub struct Colony {
    pub team: u8,
    pub hill: Vec2,
    pub state: u8,
    pub workers: u32,
    pub soldiers: u32,
    pub spawning: i32,
    pub spawned: u32,
    pub next_spawn: f32,
    /// Cohort id this colony's ants join (the extracted spawn passes its group).
    pub cohort: i32,
    /// Extracted `col.food[e]`: food the colony has gathered. Each egg costs
    /// [`FOOD_PER_EGG`] (`c3e6031.pretty.js:4580`).
    pub food: f32,
    /// Extracted `col.eggs[e]`: eggs waiting to hatch (`:4580`).
    pub eggs: u32,
    /// Extracted `col.nextHatch[e]`: the time the next egg hatches (`:4585`).
    pub next_hatch: f32,
}

impl Colony {
    pub fn new(team: u8, hill: Vec2) -> Self {
        Self::at(team, hill, team as i32 + 1)
    }

    /// A colony at `hill` whose ants carry the spawn slot `slot`, the extracted
    /// `col.spawning = e + 1` (`:4716`). Every colony in a battle needs its own,
    /// so an ant can be matched back to the hill that poured it.
    pub fn at(team: u8, hill: Vec2, slot: i32) -> Self {
        Self {
            team,
            hill,
            state: DEFENDING,
            workers: 4,
            soldiers: 2,
            spawning: slot,
            spawned: 0,
            next_spawn: 0.0,
            cohort: -1,
            food: 0.0,
            eggs: 0,
            next_hatch: 0.0,
        }
    }

    /// A colony a drawing seeded: the extracted `col.create`
    /// (`c3e6031.pretty.js:22075-22110`), which zeroes the whole reserve. The
    /// drawing's own ants are absorbed into it at setup (see [`seed_world`]).
    pub fn seeded(team: u8, hill: Vec2, slot: i32, cohort: i32) -> Self {
        let mut c = Self::at(team, hill, slot);
        c.cohort = cohort;
        c
    }

    /// Food a returning forager brings home (`c3e6031.pretty.js:4577`,
    /// `col.food[e] += 0.3`).
    pub const RETURN_FOOD: f32 = 0.3;

    /// Extracted spawn: `true` from Defending uses a soldier when one is left,
    /// otherwise a worker; `false` (not defending) is a worker only.
    pub fn pick(&mut self, defending: bool) -> Option<bool> {
        if defending && self.soldiers > 0 {
            self.soldiers -= 1;
            Some(true)
        } else if self.workers > 0 {
            self.workers -= 1;
            Some(false)
        } else {
            None
        }
    }

    /// The extracted pour, `le` (`c3e6031.pretty.js:4710-4742`): a fresh
    /// `Foraging` ant at the hill, aimed at an extracted forage point. The
    /// caller has already spent the worker via [`Colony::pick`].
    pub fn pour_forager(&mut self, w: &mut World) -> Option<usize> {
        let point = colony_forage::pick_point(w, self.hill);
        let idx = ant::spawn_ant(w, self, false, state::ANT_FORAGING)?;
        colony_forage::send_out(&mut w.units[idx], point, w.time);
        // Extracted `col.nextOut[e] = v + 1.6 * rng.range(0.6, 1.4)` (`:4695`).
        let jitter = w.rng.range(0.6, 1.4);
        self.next_spawn = w.time + colony_consts::POUR_INTERVAL * jitter;
        Some(idx)
    }

    /// One ant came home: the extracted absorb (`module527.txt:342-352`), which
    /// adds the body back to the reserve. Kept for the reserve accounting a
    /// caller may want; the colony loop feeds its reserve from hatches instead
    /// (see [`tick`]).
    pub fn absorb(&mut self, soldier: bool) {
        if soldier {
            self.soldiers += 1;
        } else {
            self.workers += 1;
        }
    }
}

/// One colony tick, the extracted pour loop (`c3e6031.pretty.js:4660-4680`):
///
/// - under alarm, pour up to `aimY` defenders every 0.08 s;
/// - with a foe nearby, keep pouring defenders while `Qt < 15`;
/// - otherwise hatch from the egg backlog, dig up to
///   `A = min(15, 2 + floor(indoors/3))`, and send foragers out.
///
/// The six colony states are all reachable through here: `Home` is the resting
/// default, `Digging` while an ant is expanding the hill, `Defending` while a
/// foe is in range, `Foraging` while out gathering, `Returning` while walking
/// home with food, and `Carrying` while hauling a corpse.
pub fn tick(w: &mut World, colony: &mut Colony) {
    let indoors = colony.workers + colony.soldiers;
    // Hatch first: the egg cycle is independent of whether a foe is present.
    colony.hatch(w.time, indoors);
    // The ants already out are stepped before anything new is poured: one that
    // arrives banks its food and goes straight back out.
    colony_forage::step_ants(w, colony);
    if colony_forage::enemy_near(w, colony) {
        colony.state = DEFENDING;
        try_spawn(w, colony);
    } else if colony.workers > 0 || ant::live_ants(w, colony) > 0 {
        colony.state = FORAGING;
        super::colony_pour::pour_forager(w, colony);
    } else {
        // Nothing left to for with: the hill sits idle rather than vanishing.
        colony.state = HOME;
    }
}

/// True when a unit belongs to `colony` (match by spawn slot).
pub use super::ant::{owns, retreat_on_damage, step_carry, try_spawn};

use super::colony_consts;

#[cfg(test)]
#[path = "colony_tests.rs"]
mod tests;
