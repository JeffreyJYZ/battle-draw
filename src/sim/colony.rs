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
//! Three sources, all prorported from the bundle: the drawn ants it absorbed at
//! seeding, a forager's `0.3` per round trip (`module527.txt:348`), and a corpse
//! hauled home for `Yt.g * mass` (`c3e6031.pretty.js:4419-4428`). The hill body
//! itself is [`super::hill`].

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
    /// Index of the hill body in `World::units`, `col.hill[e]` (`c3e6031:4505`).
    pub hill_unit: Option<usize>,
    /// Extracted `col.alive[e]` (`:4431`, `:4561`): cleared when the hill dies.
    pub alive: bool,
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
    /// Extracted `col.alarmUntil[e]` (`:4641`, `:4649`): while `time < alarm_until`
    /// the colony pours defenders every [`ALARM_POUR`] seconds.
    pub alarm_until: f32,
    /// Extracted `col.nextPour[e]` (`:4657`): the next alarm pour time.
    pub next_pour: f32,
    /// Extracted `col.foe[e]` (`:451`, `:182`): the unit that last hit the hill.
    pub foe: Option<usize>,
    /// Extracted `col.hillHp[e]` (`:4509`, `:4640`): last tick's hill HP.
    pub hill_hp: f32,
    /// Corpse hauls in flight: `(corpse index, ant index)` pairs.
    pub hauls: Vec<(usize, usize)>,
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
            hill_unit: None,
            alive: true,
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
            alarm_until: 0.0,
            next_pour: 0.0,
            foe: None,
            hill_hp: crate::sim::defs_table::HILL_HP,
            hauls: Vec::new(),
        }
    }

    /// A colony a drawing seeded: the extracted `col.create`
    /// (`c3e6031.pretty.js:22075-22110`), which zeroes the reserve.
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

    /// The extracted pour `le` (`c3e6031.pretty.js:4710-4742`): a fresh
    /// `Foraging` ant at the hill, aimed at an extracted forage point.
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
    /// adds the body back to the reserve.
    pub fn absorb(&mut self, soldier: bool) {
        if soldier {
            self.soldiers += 1;
        } else {
            self.workers += 1;
        }
    }
}

/// One colony tick, the extracted pour loop (`c3e6031.pretty.js:4660-4680`):
/// hatch, step the ants already out (foragers and corpse hauls), then pour —
/// under alarm every `0.08` s, with a foe nearby a defender, otherwise a forager.
///
/// The six colony states are all reachable through here: `Home` is the resting
/// default, `Digging` while an ant is expanding the hill, `Defending` while a
/// foe is in range, `Foraging` while out gathering, `Returning` while walking
/// home with food, and `Carrying` while hauling a corpse.
pub fn tick(w: &mut World, colony: &mut Colony) {
    // The hill body is stepped first: a burning or dead hill stops the colony
    // before anything is poured (`c3e6031.pretty.js:4562`, `:4524-4561`).
    super::hill::tick(w, colony);
    if !colony.alive {
        return;
    }
    let indoors = colony.workers + colony.soldiers;
    // Hatch first: the egg cycle is independent of whether a foe is present.
    colony.hatch(w.time, indoors);
    // The ants already out are stepped before anything new is poured: one that
    // arrives banks its food and goes straight back out.
    colony_forage::step_ants(w, colony);
    // Corpse hauls walk their ant to the body and bank it on contact
    // (`module527.txt:263-266`, `c3e6031.pretty.js:4419-4428`).
    super::colony_carry::step(w, colony);
    // Extracted alarm window (`c3e6031.pretty.js:4649-4659`): for the five
    // seconds after the hill is hit the colony pours every `0.08` s, up to its
    // poured width, and returns before the foe or forage arms.
    if w.time < colony.alarm_until {
        super::colony_pour::pour_alarm(w, colony);
        return;
    }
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
