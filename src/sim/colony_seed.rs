//! Seeding a battle's colonies from the drawing, the extracted `Ant.init`
//! (`module527.txt:127-153`): one colony per cluster of drawn ants, its hill on
//! the first ant of the cluster.
//!
//! The cluster's ants are then **absorbed**, the bundle's own arrival
//! (`module527.txt:341-352`): they leave the field and become the hill's reserve,
//! split into workers and soldiers the way the absorb buckets them (`:345-347`).
//! That is the same colony one walk-home later, so a hill starts with the
//! population its drawing implies instead of an empty reserve that must wait a
//! full lap before it can pour anything.
//!
//! A team that drew no ant gets no colony, so a battle with no ant drawn has no
//! hill, no foragers and no eggs.

use super::colony::Colony;
use super::colony_hill;
use super::state;
use super::world::World;

pub fn seed_world(w: &mut World) -> Vec<Colony> {
    let mut colonies: Vec<Colony> = Vec::new();
    let mut claimed: Vec<bool> = vec![false; w.units.len()];
    for team in 0..2u8 {
        for s in colony_hill::seed(&w.units, team) {
            let cohort = team as i32;
            // The extracted `col.spawning = e + 1` (`:4716`), one slot per hill.
            let slot = colonies.len() as i32 + 1;
            // Claim the cluster: the extracted `init` walks the same radius and
            // stamps `u.colony[i] = e + 1` (`:151`).
            for (i, u) in w.units.iter_mut().enumerate() {
                if claimed.get(i).copied().unwrap_or(true)
                    || u.team != team
                    || !colony_hill::is_ant(u.def)
                {
                    continue;
                }
                let (dx, dy) = (u.pos.x - s.hill.x, u.pos.y - s.hill.y);
                if dx * dx + dy * dy <= colony_hill::JOIN_RADIUS * colony_hill::JOIN_RADIUS {
                    claimed[i] = true;
                    u.colony = slot;
                    u.sub_state = state::ANT_HOME;
                    u.aim = s.hill;
                    if cohort >= 0 {
                        u.cohort = cohort;
                    }
                }
            }
            let mut col = Colony::seeded(team, s.hill, slot, cohort);
            col.workers = s.workers;
            col.soldiers = s.soldiers;
            // The colony emits its own hill body (`c3e6031.pretty.js:4501`), a real
            // unit that can be shot and burned and whose death stops the colony
            // (`:4562`). `col.hill[i]` is its index, `col.hillHp` its max.
            let hi = super::hill::spawn_hill(w, s.hill, team, slot);
            col.hill_unit = Some(hi);
            colonies.push(col);
        }
    }
    // The absorbed ants leave the field. A slot the colony owns is reused by its
    // next pour (the extracted free list, `c3e6031.pretty.js:6907`), so nothing is
    // lost and no live body is ever freed underneath the death pass.
    for (i, u) in w.units.iter_mut().enumerate() {
        if claimed.get(i).copied().unwrap_or(false) && !u.is_prop() {
            u.alive = false;
            // Absorbed, not killed: nothing is left for another colony to eat.
            u.corpse.gone = true;
        }
    }
    colonies
}

#[cfg(test)]
#[path = "colony_seed_tests.rs"]
mod tests;
