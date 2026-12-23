//! The colony's reserve: its constructors, the soldier-first spawn pick and the
//! absorb that returns an ant home.
//!
//! Split from [`super::colony`] so the colony loop and its reserve arithmetic
//! stay separate files under the repo's cap.

use super::colony::Colony;
use super::colony_consts::DEFENDING;
use crate::types::Vec2;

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
            plague: 0.0,
            foe: None,
            foe_gen: 0,
            hill_hp: crate::sim::defs_table::HILL_HP,
            hauls: Vec::new(),
            dug: 0.0,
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
