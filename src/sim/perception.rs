//! Extracted `perception` system (`c3e6031.pretty.js:6008-6096`): the think-tick
//! scan that acquires a target and caches the sampled fields the later phases read.
//!
//! Only units with `nextThink <= tick` run (`:6040`); the rest keep everything from
//! their last scan, so `fear`, `noise`, `threatX/Y/total` and `odds` are stale by
//! design between thinks, exactly as the bundle's typed arrays are.

use crate::sim::ai;
use crate::sim::battle::{THINK_JITTER_TICKS, THINK_MIN_TICKS};
use crate::sim::formation::formation_sync;
use crate::sim::world::World;

/// Run the perception phase and return this tick's target per unit index.
pub fn pass(w: &mut World) -> Vec<Option<usize>> {
    let tick = w.tick;
    let n = w.units.len();
    let mut targets: Vec<Option<usize>> = vec![None; n];
    for (i, slot) in targets.iter_mut().enumerate() {
        if !w.units[i].alive {
            continue;
        }
        if w.units[i].next_think > tick {
            // Keep the last sighting; do not re-chase or resample every tick.
            if let Some(t) = w.units[i].target {
                if t < n && w.units[t].alive {
                    *slot = Some(t);
                } else {
                    w.units[i].target = None;
                }
            }
            continue;
        }
        w.units[i].last_think = tick;
        let wait = THINK_MIN_TICKS + w.rng.next_u64() % THINK_JITTER_TICKS;
        w.units[i].next_think = tick + wait;
        let target = super::acquire(w, i);
        w.units[i].target = target;
        w.units[i].conceal.target_gen = target.map_or(0, |t| w.units[t].generation);
        *slot = target;
        formation_sync::report_target_contact(w, i, target);
        // Extracted `zt` (`:4340-4386`) runs on the same think tick, before the
        // fear and noise samples (`:6089-6093`). A far field zeroes it itself.
        let threat = ai::threat(w, i);
        let team = w.units[i].team;
        let at = w.units[i].pos;
        let fear = w.records.fear.sample(team, at.x, at.y);
        let noise = w.records.fear.sample_noise(at.x, at.y);
        let u = &mut w.units[i];
        u.threat_x = threat.x;
        u.threat_y = threat.y;
        u.threat = threat.total;
        u.odds = threat.odds;
        u.fear = fear;
        u.noise = noise;
    }
    targets
}

#[cfg(test)]
#[path = "perception_tests.rs"]
mod tests;
