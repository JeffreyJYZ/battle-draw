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
    /// Extracted `col.plague[e]` (`c3e6031.pretty.js:4427`, `:4590`): seconds of
    /// colony-wide infection left after a sick corpse was eaten. Poured ants
    /// catch it on a 50% roll while it runs (`:4739`).
    pub plague: f32,
    /// Extracted `col.foe[e]` (`:451`, `:182`): the unit that last hit the hill.
    pub foe: Option<usize>,
    /// Extracted `col.foeGen[e]` (`:451`, `:182`): the generation the foe slot
    /// held when it was remembered, so a reused slot is not mistaken for it.
    pub foe_gen: u32,
    /// Extracted `col.hillHp[e]` (`:4509`, `:4640`): last tick's hill HP.
    pub hill_hp: f32,
    /// Corpse hauls in flight: `(corpse index, ant index)` pairs.
    pub hauls: Vec<(usize, usize)>,
    /// Extracted `col.dug[e]` (`c3e6031.pretty.js:4569`, `:22043`): excavation
    /// fed by `Digging` ants. The hill's size is floored by `sqrt(dug / 16)`,
    /// so this is the only source of colony growth. Started at zero and never
    /// reset, exactly as the bundle's colony constructor is its only writer.
    pub dug: f32,
}

impl Colony {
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
    // Every ant's `onDamaged` hook (`module527.txt:356-371`) runs as the blow
    // lands; the applier stamps the attacker and this tick consumes it once,
    // the same hand-off the hill uses (`hill.rs:98-105`). A hit on an ant near
    // the hill arms the alarm and records the foe even when the hill survives.
    for i in 0..w.units.len() {
        if !w.units[i].alive || !ant::owns(&w.units[i], colony) {
            continue;
        }
        let attacker = w.units[i].last_attacker;
        if attacker < 0 {
            continue;
        }
        w.units[i].last_attacker = -1;
        super::colony_defend::on_ant_damaged(w, colony, i, attacker);
    }
    // The extracted foe read (`module527.txt:177-198`): a remembered foe is
    // dropped once it is gone or too far, and while it is current every
    // defender charges it even when its own sight would not reach.
    let foe = super::hill::foe_target(w, colony);
    if foe.is_none() {
        colony.foe = None;
    }
    if let Some(f) = foe {
        for u in w.units.iter_mut() {
            if u.alive && u.colony == colony.spawning && u.sub_state == state::ANT_DEFENDING {
                u.target = Some(f);
            }
        }
    }
    // The extracted ant brain's defence arm (`module527.txt:183-198`): a foe
    // near the hill, adjacent to an ant, the remembered foe, or an ant already
    // defending all drop the sub-state into `Defending`.
    super::colony_defend::arm(w, colony);
    // Hatch first: the egg cycle is independent of whether a foe is present.
    colony.hatch(w.time, indoors);
    // Extracted `col.plague[e] > 0 && (col.plague[e] -= 1/60)` (`:4590`), right
    // after the hatch and before the corpse scan.
    colony.plague = (colony.plague - 1.0 / 60.0).max(0.0);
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
        // `indoors` is the pre-hatch snapshot, the bundle's `c` read at
        // `:4566` before the egg cycle at `:4580`; the pour's own gates all
        // read that same `c`.
        super::colony_pour::pour_forager(w, colony, indoors);
    } else {
        // Nothing left to for with: the hill sits idle rather than vanishing.
        colony.state = HOME;
    }
}

/// True when a unit belongs to `colony` (match by spawn slot).
pub use super::ant::{owns, step_carry, try_spawn};

use super::colony_consts;

#[cfg(test)]
#[path = "colony_tests.rs"]
mod tests;
