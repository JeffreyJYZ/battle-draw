//! Where a colony comes into being, and where its hill stands.
//!
//! Extracted (`module527.txt:127-153`, the Ant's `init`): a drawn ant looks for a
//! colony of its own team inside 150 px and joins it, and creates one at its own
//! position when none is close enough. That is the **only** place a colony is
//! made; nothing seeds one per team, so a battle with no ant drawn has none.
//!
//! The hill itself is a prop the colony later emits: its scouting phase scores 18
//! candidate spots and spawns one `Y.e.AntHill` (`c3e6031.pretty.js:4488-4509`,
//! `:4501`), and **every later read identifies that hill by its unit type**,
//! `u.type[n] === Y.e.AntHill` (`:17181`, the `nt` proximity test; `:6740`,
//! `:3871`). The ant-hill *brush* is `unpaintable` (`module527.txt:414`) and the
//! palette filters those out (`c3e6031.pretty.js:9737`), so a player can never
//! paint a hill; the drawn ant is what a hill needs.
//!
//! This port therefore stands the hill where the drawn ants were drawn, and the
//! drawn ants are the colony's first reserve.

use super::defs::UNIT_DEFS;
use super::world::Unit;
use crate::types::Vec2;

/// Extracted colony join radius, `n = 150` (`module527.txt:139`): an ant joins a
/// colony of its team this close, or starts one.
pub const JOIN_RADIUS: f32 = 150.0;

/// One colony site: where its hill stands, and the ants drawn around it, split
/// the way the absorb buckets them (`module527.txt:345-347`).
#[derive(Clone, Debug, Default)]
pub struct Seed {
    pub hill: Vec2,
    pub workers: u32,
    pub soldiers: u32,
}

/// True when a definition is one of the two ant bodies a colony owns
/// (`Y.e.Ant`, `Y.e.SoldierAnt`).
pub fn is_ant(def: usize) -> bool {
    UNIT_DEFS
        .get(def)
        .is_some_and(|d| matches!(d.name.as_str(), "Ant" | "SoldierAnt"))
}

/// True when `def` is the soldier half of [`is_ant`], which the absorb counts as
/// a soldier rather than a worker (`module527.txt:345-347`).
pub fn is_soldier_ant(def: usize) -> bool {
    UNIT_DEFS.get(def).is_some_and(|d| d.name == "SoldierAnt")
}

/// Seed the colonies of one team from the ants it was drawn with, in spawn order,
/// the way `Ant.init` walks them: join the first colony within [`JOIN_RADIUS`],
/// else start one here.
pub fn seed(units: &[Unit], team: u8) -> Vec<Seed> {
    let mut out: Vec<Seed> = Vec::new();
    for u in units.iter().filter(|u| u.team == team && is_ant(u.def)) {
        let joined = out.iter_mut().find(|s| {
            let dx = s.hill.x - u.pos.x;
            let dy = s.hill.y - u.pos.y;
            dx * dx + dy * dy < JOIN_RADIUS * JOIN_RADIUS
        });
        let soldier = is_soldier_ant(u.def);
        match joined {
            Some(s) if soldier => s.soldiers += 1,
            Some(s) => s.workers += 1,
            None => out.push(Seed {
                hill: u.pos,
                workers: u32::from(!soldier),
                soldiers: u32::from(soldier),
            }),
        }
    }
    out
}

#[cfg(test)]
#[path = "colony_hill_tests.rs"]
mod tests;
