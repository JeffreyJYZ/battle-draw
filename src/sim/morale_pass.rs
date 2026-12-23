//! Extracted `morale` system (`c3e6031.pretty.js:6098-6146`): a whole-unit pass
//! between perception and the brain.
//!
//! It runs only for alive units whose `lastThink` is this tick (`:6104`) and reads
//! the values perception cached: `odds[i]`, `fear[i]`, the cohort casualty ratio
//! and the unit's own hp. The state write is the bundle's `_t.b`
//! (`:11554-11556`): set the state and zero `stateTime`, never touch the timer.

use crate::sim::defs::UNIT_DEFS;
use crate::sim::fear;
use crate::sim::morale;
use crate::sim::state;
use crate::sim::world::World;

/// Integrate morale for every unit that thought this tick, then break or rally it.
pub fn pass(w: &mut World, dt: f32) {
    let tick = w.tick;
    for i in 0..w.units.len() {
        if !w.units[i].alive || w.units[i].last_think != tick {
            continue;
        }
        let block = morale::for_unit(&UNIT_DEFS[w.units[i].def].name);
        let casualty = w.casualty_ratio(w.units[i].cohort);
        let hp_ratio = w.units[i].hp_ratio();
        // `noise` is deliberately absent: the target reads odds, fear, casualty
        // and wound only (`:6110-6116`).
        let target = morale::target(
            &block,
            w.units[i].bravery,
            hp_ratio,
            w.units[i].odds,
            w.units[i].fear,
            casualty,
        );
        let next = morale::step(w.units[i].morale, target, &block, dt);
        w.units[i].morale = next;
        if w.units[i].state != state::FLEE {
            // The break guard asks the brush's dynamic `holdsNerve` (`:6123-6131`);
            // only the Cheetah declares one (`:23349-23352`).
            if morale::breaks(&block, next) && !crate::sim::cheetah::holds_nerve(&w.units[i]) {
                set_state(w, i, state::FLEE);
                let team = w.units[i].team;
                let at = w.units[i].pos;
                // `c.panicFear` over 70 px (`:6133-6138`).
                w.records
                    .fear
                    .splat(team, at.x, at.y, block.panic_fear, fear::PANIC_RADIUS);
            }
        } else if next > block.rally_at && w.units[i].state_time > block.min_flee_time {
            set_state(w, i, state::IDLE);
        }
    }
}

/// The bundle's state helper `_t.b` (`:11554-11556`): a different state resets
/// `stateTime`; the timer is left alone.
fn set_state(w: &mut World, i: usize, s: u8) {
    if w.units[i].state != s {
        w.units[i].state = s;
        w.units[i].state_time = 0.0;
    }
}

#[cfg(test)]
#[path = "morale_brain_tests.rs"]
mod tests;
