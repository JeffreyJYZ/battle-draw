//! The world: unit storage, the spatial grid, cohorts and the clock.
//!
//! The unit body itself is [`super::unit`], re-exported here so every existing
//! `world::Unit` / `world::mk_unit` import keeps working.

use super::rng::Rng;
use super::terrain::Terrain;
use crate::types::Vec2;

pub use super::projectile::Projectile;
pub use super::unit::{Unit, UnitKind, kind_of, mk_unit};

pub struct World {
    pub units: Vec<Unit>,
    pub terrains: Vec<Terrain>,
    pub projectiles: Vec<Projectile>,
    pub grid: Vec<Vec<usize>>,
    pub grid_cell: f32,
    pub w: f32,
    pub h: f32,
    pub rng: Rng,
    pub tick: u64,
    pub time: f32,
    pub samples: Vec<(f32, u32, u32)>,
    pub sample_timer: f32,
    pub left_strength: f32,
    pub right_strength: f32,
    pub sounds: crate::audio::Events,
    /// Puff requests the sim raises for the effects layer: landing dust and splash,
    /// trample dust (`c3e6031.pretty.js:11384-11391`, `:21502`).
    pub dust: super::dust::Dust,
    /// Smoothed footfall rate, the reference's `stepsDue` (`c3e6031.pretty.js:8398`).
    pub steps_due: f32,
    /// Per-cohort casualty bookkeeping (`c3e6031:2839`): `joined` is the running
    /// total ever enrolled, `alive` the current size. A `casualtyRatio` is
    /// `1 - alive/joined`.
    pub cohorts: Vec<Cohort>,
    pub records: super::records::Records,
}

/// One extracted cohort (`groups`). `size` is the live count, `joined` the total
/// ever enrolled; `casualty_ratio` is the difference (`c3e6031:2867`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Cohort {
    pub joined: u32,
    pub size: u32,
    pub faction: u8,
}
impl Cohort {
    /// Extracted `casualtyRatio(g)` (`c3e6031:2867`): `1 - size/joined`.
    pub fn casualty_ratio(&self) -> f32 {
        if self.joined == 0 {
            0.0
        } else {
            1.0 - self.size as f32 / self.joined as f32
        }
    }
}

impl World {
    pub fn new(w: f32, h: f32, seed: u64) -> Self {
        Self {
            units: Vec::new(),
            terrains: Vec::new(),
            projectiles: Vec::new(),
            grid: Vec::new(),
            grid_cell: 64.0,
            w,
            h,
            rng: Rng::new(seed),
            tick: 0,
            time: 0.0,
            samples: Vec::new(),
            sample_timer: 0.0,
            left_strength: 0.0,
            right_strength: 0.0,
            sounds: crate::audio::Events::seeded(seed),
            dust: super::dust::Dust::new(),
            steps_due: 0.0,
            cohorts: Vec::new(),
            records: super::records::Records::new(w, h),
        }
    }

    /// Enroll a unit in a cohort, creating it when new. Mirrors the extracted
    /// `createGroup` + `groups.join` (`c3e6031:6876`, `6938`).
    pub fn join_cohort(&mut self, cohort: i32, faction: u8) {
        if cohort < 0 {
            return;
        }
        let c = cohort as usize;
        if c >= self.cohorts.len() {
            self.cohorts.resize(c + 1, Cohort::default());
        }
        if self.cohorts[c].joined == 0 {
            self.cohorts[c].faction = faction;
        }
        self.cohorts[c].joined += 1;
        self.cohorts[c].size += 1;
    }

    /// Extracted `groups.casualtyRatio` for a cohort id; 0 when ungrouped.
    pub fn casualty_ratio(&self, cohort: i32) -> f32 {
        if cohort < 0 {
            return 0.0;
        }
        self.cohorts
            .get(cohort as usize)
            .map(|c| c.casualty_ratio())
            .unwrap_or(0.0)
    }

    /// Recount every cohort's live members so `casualty_ratio` follows deaths
    /// (`c3e6031.pretty.js:2871`, `groups.update`). `joined` never shrinks; only
    /// `size` tracks survivors.
    pub fn sync_cohorts(&mut self) {
        for c in &mut self.cohorts {
            c.size = 0;
        }
        for u in &self.units {
            if u.alive
                && u.cohort >= 0
                && let Some(c) = self.cohorts.get_mut(u.cohort as usize)
            {
                c.size += 1;
            }
        }
    }

    pub fn rebuild_grid(&mut self) {
        let cols = (self.w / self.grid_cell).ceil() as usize + 1;
        let rows = (self.h / self.grid_cell).ceil() as usize + 1;
        let n = cols * rows;
        if self.grid.len() != n {
            self.grid = vec![Vec::new(); n];
        }
        for b in &mut self.grid {
            b.clear();
        }
        for (i, u) in self.units.iter().enumerate() {
            if !u.alive {
                continue;
            }
            let cx = (u.pos.x / self.grid_cell) as usize;
            let cy = (u.pos.y / self.grid_cell) as usize;
            let idx = cy.min(rows - 1) * cols + cx.min(cols - 1);
            self.grid[idx].push(i);
        }
    }

    pub fn team_centroid(&self, team: u8) -> Option<Vec2> {
        let mut sx = 0.0;
        let mut sy = 0.0;
        let mut n = 0u32;
        for u in &self.units {
            // A prop is scenery at a fixed spot: it never pulls a centroid.
            if u.alive && u.team == team && !u.is_prop() {
                sx += u.pos.x;
                sy += u.pos.y;
                n += 1;
            }
        }
        if n == 0 {
            None
        } else {
            Some(Vec2 {
                x: sx / n as f32,
                y: sy / n as f32,
            })
        }
    }

    /// Living combatants on `team`. The extracted count counts only
    /// `TeamLeft`/`TeamRight` (`c3e6031:14224-14234`), so a hill never keeps a
    /// side alive.
    pub fn alive_of(&self, team: u8) -> u32 {
        self.units
            .iter()
            .filter(|u| u.alive && u.team == team && !u.is_prop())
            .count() as u32
    }
}

#[cfg(test)]
#[path = "world_test_util.rs"]
mod test_util;
#[cfg(test)]
pub use test_util::mk_terrain;
#[cfg(test)]
#[path = "retreat_cohort_tests.rs"]
mod retreat_cohort_tests;
