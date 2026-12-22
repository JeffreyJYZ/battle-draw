//! Per-tick update, the win watch and the result. Setup is in
//! [`super::battle_setup`]; the bands are in [`super::result`].

use super::colony::{self, Colony};
use super::defs::UNIT_DEFS;
use super::specials_apply;
use super::step;
use super::world::World;
use crate::types::Vec2;

pub enum Mode {
    Normal,
    Team,
}

pub struct Battle {
    pub world: World,
    pub mode: Mode,
    pub done: bool,
    pub winner: Option<u8>,
    pub duration: f32,
    pub colonies: Vec<Colony>,
    /// Extracted `sim.holding` (`:6169`, `:6690`): while false the sim is frozen
    /// and the watch does not run (`:10446`).
    pub started: bool,
    /// Extracted `overSince` (`:10452`): when a side first reached zero.
    pub over_since: Option<f32>,
    /// The `fielded[0] && fielded[1]` guard (`:10449-10451`).
    pub fielded: [bool; 2],
    /// Starting counts for the result's surviving-strength ratio (`:9938`).
    pub start_counts: [u32; 2],
}

pub use super::result::{
    Band, DECISIVE_RATIO, PYRRHIC_RATIO, THINK_JITTER_TICKS, THINK_MIN_TICKS, WIN_GRACE,
};

impl Battle {
    /// Extracted `holding` gate (`:6169`, `:6690`): a held world does not advance.
    pub fn tick(&mut self, dt: f32) {
        if self.done {
            return;
        }
        if !self.started {
            // Held team units still clamp to their half (`:17044-17049`).
            self.clamp_held_to_team_half();
            return;
        }
        self.duration += dt;
        let w = &mut self.world;
        w.tick += 1;
        w.time += dt;
        w.rebuild_grid();
        // Cohort passes before perception: Boar alarm decay (`:2918-2919`)
        // and the Hunt scan's enemy-centroid intel (`:5844-5868`).
        w.decay_cohort_alerts(dt);
        super::cohort_intel::pass(w);
        // Field decay (`:6844`): fear halves every 4 s.
        w.records.fear.decay(dt);

        // Perception cadence (`:6040-6043`): re-scan only on `nextThink`, then
        // wait `4 + rng.int(5)` ticks (`:10859-10860`).
        let tick = w.tick;
        let n = w.units.len();
        let mut targets: Vec<Option<usize>> = vec![None; n];
        for (i, slot) in targets.iter_mut().enumerate() {
            if !w.units[i].alive {
                continue;
            }
            if w.units[i].next_think <= tick {
                w.units[i].last_think = tick;
                let wait = THINK_MIN_TICKS + w.rng.next_u64() % THINK_JITTER_TICKS;
                w.units[i].next_think = tick + wait;
                *slot = step::acquire(w, i);
                w.units[i].target = *slot;
            } else {
                // Keep the last sighting; do not re-chase every tick.
                if let Some(t) = w.units[i].target {
                    if t < n && w.units[t].alive {
                        *slot = Some(t);
                    } else {
                        w.units[i].target = None;
                    }
                }
            }
        }
        // Enemy centroids, the fallback goal when nothing is in local range.
        let goal = [w.team_centroid(1), w.team_centroid(0)];
        for i in 0..n {
            if !w.units[i].alive {
                continue;
            }
            // Hunt intel replaces the team centroid when no local target is
            // visible (`:5864-5866`).
            let cohort = w.units[i].cohort;
            let g = if cohort >= 0
                && UNIT_DEFS[w.units[i].def].hunt_range > 0.0
                && w.cohorts.get(cohort as usize).is_some_and(|c| c.has_intel)
            {
                let c = &w.cohorts[cohort as usize];
                Some(Vec2 {
                    x: c.intel_x,
                    y: c.intel_y,
                })
            } else {
                goal[(w.units[i].team as usize) % 2]
            };
            super::slime::tick(w, i, targets[i]);
            step::step(w, i, targets[i], g, dt);
        }
        // Stance after the brain: `prone`/`climb` come from this tick's state
        // (`:20515`, `:17806`), not last tick's.
        for (i, &target) in targets.iter().enumerate().take(n) {
            if w.units[i].alive {
                super::stance::tick(w, i, target, dt);
            }
        }
        // Footsteps: the footfalls the walk phase set this tick, at the
        // reference's smoothed cadence (`c3e6031.pretty.js:8375-8497`).
        super::step_sound::tick(w, dt);

        for c in &mut self.colonies {
            colony::tick(w, c);
        }
        // Extracted plague system pass (`c3e6031.pretty.js:12488`, registered as
        // the `plague` system beside morale and the brains).
        super::fire::tick(w, dt);
        super::plague::tick(w, dt);
        super::terrain_hazards::apply(w);
        // The water pass's taint half (`c3e6031.pretty.js:819`, `:907-911`):
        // spread on the 30-tick cadence, stamp from plague bodies, and let
        // tainted water infect who stands in it.
        super::water_taint::tick(w, dt);
        // The water pass's live-body half (`c3e6031.pretty.js:856-922`): steam
        // off the burning, a drowning hill's splash and a fast body's wake.
        super::water_life::tick(w, dt);
        // The water surface's height field steps on the battle clock, after the
        // fluid pass has queued this tick's splats.
        w.water.step_ripple(dt);
        super::projectile_step::projectile_hits(w, dt);
        self.lifecycle(dt);
        self.sample(dt);
        // `watchRound` is team-only (`c3e6031.pretty.js:10446`); `check_win`
        // carries the same gate for direct callers.
        if matches!(self.mode, Mode::Team) {
            self.check_win();
        }
    }

    /// Extracted lifecycle (`c3e6031.pretty.js:6600-6660`): infection ticks,
    /// corpses rise as zombies, deaths run their `onDeath`, and the Boar heals
    /// in water. Terrain props are not units, so a barrel's blast is its own
    /// hazard pass.
    fn lifecycle(&mut self, dt: f32) {
        let w = &mut self.world;
        for i in 0..w.units.len() {
            if !w.units[i].alive {
                continue;
            }
            if w.units[i].infection.is_finite() {
                w.units[i].infection = (w.units[i].infection - dt).max(0.0);
            }
            specials_apply::water_heal(w, i, dt);
            // The Slime's `onDamaged` split (`c3:18982`) runs only on a fresh,
            // nonlethal blow. `hit_at` is stamped by every damage application,
            // so a hit this tick is the same trigger without a second hook.
            if w.time - w.units[i].hit_at < 1.0 / 60.0 * 1.5 {
                specials_apply::split_slime(w, i);
            }
        }
        // Corpses: an infected body rises; a fresh death with a special runs it.
        let n = w.units.len();
        for i in 0..n {
            if w.units[i].alive {
                continue;
            }
            // Bundle `onDeath` fires before the infection raise (`c3:6622-6624`
            // before `:6639`), so an infected corpse still drops its grenade.
            if w.units[i].infection > 0.0 {
                specials_apply::raise_if_infected(w, i);
            }
            if !w.units[i].death_dropped
                && w.units[i].hit_at >= 0.0
                && (w.time - w.units[i].hit_at) < 1.0 / 60.0 * 1.5
            {
                w.units[i].death_dropped = true;
                // Only a Grenadier drops a grenade (`c3e6031.pretty.js:5092`).
                if w.units[i].kind == super::world::UnitKind::Grenadier {
                    specials_apply::grenadier_death_drop(w, i);
                }
            }
        }
        // Cohort sizes track living members so `casualtyRatio` moves (`2867`).
        w.sync_cohorts(dt);
    }
}

#[cfg(test)]
#[path = "battle_tests.rs"]
mod tests;
