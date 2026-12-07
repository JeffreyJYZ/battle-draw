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

use super::world::World;
use crate::types::Vec2;

pub use super::colony_consts::{
    CARRYING, DEFENDING, DIGGING, EGG_CAP, FOOD_PER_EGG, FORAGING, HATCH_INTERVAL, HOME, LIVE_CAP,
    MAX_ALIVE, RETURNING, SOLDIER_FROM, SOLDIER_SHARE, SPAWN_HOLD, digger_target,
};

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
        Self {
            team,
            hill,
            state: DEFENDING,
            workers: 4,
            soldiers: 2,
            // Extracted: `col.spawning = e + 1` during a spawn; the slot id is
            // stable per colony here so spawned units can be counted.
            spawning: team as i32 + 1,
            spawned: 0,
            next_spawn: 0.0,
            cohort: -1,
            food: 0.0,
            eggs: 0,
            next_hatch: 0.0,
        }
    }

    /// Extracted hatch step (`c3e6031.pretty.js:4579-4589`): spend food on eggs,
    /// and once [`HATCH_INTERVAL`] has passed since the last hatch, turn one egg
    /// into a soldier (at `n >= 16`, up to the 20% share) or a worker.
    ///
    /// Returns `Some(true)` when a soldier hatched, `Some(false)` for a worker,
    /// `None` when nothing hatched this tick.
    pub fn hatch(&mut self, time: f32, indoors: u32) -> Option<bool> {
        while self.food >= FOOD_PER_EGG && indoors + self.eggs < EGG_CAP {
            self.food -= FOOD_PER_EGG;
            self.eggs += 1;
        }
        if self.eggs == 0 {
            self.next_hatch = time + HATCH_INTERVAL;
            return None;
        }
        // A colony that has just laid its first egg has never armed the timer;
        // the reference only ever arms it from the empty branch above or from a
        // hatch, so a fresh `next_hatch` of 0 would fire instantly at time 0.
        if self.next_hatch <= 0.0 {
            self.next_hatch = time + HATCH_INTERVAL;
            return None;
        }
        if time < self.next_hatch {
            return None;
        }
        self.eggs -= 1;
        self.next_hatch = time + HATCH_INTERVAL;
        if indoors >= SOLDIER_FROM
            && (self.soldiers as f32) < SOLDIER_SHARE * (indoors as f32 + 1.0)
        {
            self.soldiers += 1;
            Some(true)
        } else {
            self.workers += 1;
            Some(false)
        }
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
    if enemy_near(w, colony) {
        colony.state = DEFENDING;
        try_spawn(w, colony);
    } else if colony.workers > 0 {
        colony.state = FORAGING;
    } else {
        // Nothing left to for with: the hill sits idle rather than vanishing.
        colony.state = HOME;
    }
}

/// True when an enemy is inside the alarm radius. The extracted alarm window is
/// `col.alarmUntil` (`c3e6031.pretty.js:4652`); here a live foe within 400 px of
/// the hill raises it.
fn enemy_near(w: &World, colony: &Colony) -> bool {
    let enemy = if colony.team == 0 { 1 } else { 0 };
    w.units.iter().any(|u| {
        u.alive && u.team == enemy && {
            let dx = u.pos.x - colony.hill.x;
            let dy = u.pos.y - colony.hill.y;
            dx * dx + dy * dy < 400.0 * 400.0
        }
    })
}

/// True when a unit belongs to `colony` (match by spawn slot).
pub use super::ant::{owns, retreat_on_damage, step_carry, try_spawn};

#[cfg(test)]
#[path = "colony_tests.rs"]
mod tests;
