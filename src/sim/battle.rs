//! Battle setup, per-tick update, win condition.
//!
//! Movement is state-driven (SIM-EXTRACTION.md §2): `Advance` closes on the
//! enemy so two separated teams meet without the renderer repositioning them.
//! Terrain comes from the same drawing as the units (`spawn::spawn_terrain`).

use super::colony::{self, Colony};
use super::combat;
use super::specials_apply;
use super::step;
use super::world::World;
use crate::types::Drawing;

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
}

impl Battle {
    pub fn new_normal(left: &Drawing, right: &Drawing, seed: u64) -> Self {
        let mut w = World::new(1280.0, 720.0, seed);
        // Teams keep their drawn positions; no midpoint shove. If a side was
        // drawn already overlapping, Advance still separates them.
        w.units.extend(super::spawn::spawn_units(left, 0));
        w.units.extend(super::spawn::spawn_units(right, 1));
        for (i, u) in w.units.iter_mut().enumerate() {
            u.id = i as u32;
        }
        // Terrain from the drawing's terrain-brush strokes, both sides. The
        // midline split does not apply: a drawn wall or pool is the field.
        w.terrains.extend(super::spawn::spawn_terrain(left));
        w.terrains.extend(super::spawn::spawn_terrain(right));
        let colonies = (0..2u8)
            .filter_map(|team| w.team_centroid(team).map(|c| Colony::new(team, c)))
            .collect();
        Self {
            world: w,
            mode: Mode::Normal,
            done: false,
            winner: None,
            duration: 0.0,
            colonies,
        }
    }

    pub fn new_team(a: &Drawing, b: &Drawing, seed: u64) -> Self {
        let mut s = Self::new_normal(a, b, seed);
        s.mode = Mode::Team;
        s
    }

    pub fn tick(&mut self, dt: f32) {
        if self.done {
            return;
        }
        self.duration += dt;
        let w = &mut self.world;
        w.tick += 1;
        w.time += dt;
        w.rebuild_grid();

        let n = w.units.len();
        let mut targets: Vec<Option<usize>> = vec![None; n];
        for (i, slot) in targets.iter_mut().enumerate() {
            if w.units[i].alive {
                *slot = step::acquire(w, i);
            }
        }
        // Enemy centroids, computed once: the fallback goal for a unit with
        // nothing in local range.
        let goal = [w.team_centroid(1), w.team_centroid(0)];
        for i in 0..n {
            if !w.units[i].alive {
                continue;
            }
            let g = goal[(w.units[i].team as usize) % 2];
            step::step(w, i, targets[i], g, dt);
        }

        for c in &mut self.colonies {
            colony::tick(w, c);
        }
        super::terrain_hazards::apply(w);
        combat::projectile_hits(w, dt);
        self.lifecycle(dt);
        self.sample(dt);
        self.check_win();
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
            specials_apply::split_slime(w, i);
        }
        // Corpses: an infected body rises; a fresh death with a special runs it.
        let n = w.units.len();
        for i in 0..n {
            if w.units[i].alive {
                continue;
            }
            if w.units[i].infection > 0.0 {
                specials_apply::raise_if_infected(w, i);
                continue;
            }
            if w.units[i].hit_at >= 0.0 && (w.time - w.units[i].hit_at) < 1.0 / 60.0 * 1.5 {
                specials_apply::grenadier_death_drop(w, i);
            }
        }
    }

    fn sample(&mut self, dt: f32) {
        let w = &mut self.world;
        w.sample_timer += dt;
        if w.sample_timer >= 0.25 {
            w.sample_timer = 0.0;
            let left = w.units.iter().filter(|u| u.alive && u.team == 0).count() as u32;
            let right = w.units.iter().filter(|u| u.alive && u.team == 1).count() as u32;
            let t = self.duration;
            w.samples.push((t, left, right));
        }
    }

    fn check_win(&mut self) {
        let left = self.world.units.iter().any(|u| u.alive && u.team == 0);
        let right = self.world.units.iter().any(|u| u.alive && u.team == 1);
        if !left || !right {
            self.done = true;
            self.winner = if left {
                Some(0)
            } else if right {
                Some(1)
            } else {
                None
            };
        }
    }

    pub fn result_metric(&self) -> (u32, u32) {
        let l = self
            .world
            .units
            .iter()
            .filter(|u| u.alive && u.team == 0)
            .count() as u32;
        let r = self
            .world
            .units
            .iter()
            .filter(|u| u.alive && u.team == 1)
            .count() as u32;
        (l, r)
    }

    pub fn tick_force(&mut self, dt: f32) {
        self.done = false;
        self.tick(dt);
        self.done = false;
    }
}

#[cfg(test)]
#[path = "battle_tests.rs"]
mod tests;
