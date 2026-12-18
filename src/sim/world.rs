//! The world: unit storage, the spatial grid, cohorts and the clock.
//!
//! The unit body itself is [`super::unit`], re-exported here so every existing
//! `world::Unit` / `world::mk_unit` import keeps working.

use super::rng::Rng;
use super::terrain::Terrain;
use super::terrain_ice::IceField;
use super::terrain_mask::WaterField;
use crate::types::Vec2;

pub use super::projectile::Projectile;
pub use super::unit::{Unit, UnitKind, kind_of, mk_unit};

#[path = "world_lattices.rs"]
mod lattices;

pub struct World {
    pub units: Vec<Unit>,
    pub terrains: Vec<Terrain>,
    /// Per-mine arming fuses (`t.mines.fuse`, `c3:20061-20065`), keyed by the
    /// mine terrain's centre so removing one terrain never shifts another mine's
    /// state. An absent entry is the bundle's unarmed `fuse < 0`.
    pub mine_fuses: Vec<(Vec2, f32)>,
    /// Per-barrel fuses (`S()`, `c3:18255-18263`, fixed `time + 3.5`), keyed by
    /// centre like `mine_fuses`; touch, shot and 70 px chain arm through here.
    pub barrel_fuses: Vec<(Vec2, f32)>,
    /// The union water field over every water footprint, and the ice sheet's
    /// per-cell hp over the same lattice. Both are rebuilt from `terrains` by
    /// [`World::rebuild_water`], never edited in place.
    pub water: WaterField,
    pub ice: IceField,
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
    /// Blast requests, the bundle's `t.blasts` ring: a renderer reads these to
    /// draw the kind-3 Shockwave ring (`c3e6031.pretty.js:27863-27888`).
    pub blasts: super::blast_ring::Blasts,
    pub hats: super::hat_pool::HatPool,
    pub peels: super::peel_pool::PeelPool,
    /// Smoothed footfall rate, the reference's `stepsDue` (`c3e6031.pretty.js:8398`).
    pub steps_due: f32,
    /// Per-cohort casualty bookkeeping (`c3e6031:2839`): `joined` is the running
    /// total ever enrolled, `alive` the current size. A `casualtyRatio` is
    /// `1 - alive/joined`.
    pub cohorts: Vec<Cohort>,
    pub records: super::records::Records,
    pub stats: super::stats_counters::StatsCounters,
}

/// One extracted cohort (`groups`). `size` is the live count, `joined` the total
/// ever enrolled; `casualty_ratio` is the difference (`c3e6031:2867`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Cohort {
    pub joined: u32,
    pub size: u32,
    pub faction: u8,
    /// Extracted `groups.charging[g]` (`c3e6031.pretty.js:2829`, `:5622`): the
    /// drilled cohort has already emitted its one `Charge` for this approach.
    pub charging: bool,
    /// Extracted `groups.alert[g]` (`c3e6031.pretty.js:6055`, `:22742`): the
    /// Boar's shot alarm widens the whole cohort's sight for a few seconds.
    pub alert: f32,
    /// Extracted `groups.hasIntel[g]` (`c3e6031.pretty.js:5845-5868`): the cohort
    /// hunt pass found an enemy cohort inside its `huntRange`.
    pub has_intel: bool,
    /// Extracted `groups.intelX[Y][g]` (`:5864-5866`): that cohort's centroid.
    pub intel_x: f32,
    pub intel_y: f32,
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
            mine_fuses: Vec::new(),
            barrel_fuses: Vec::new(),
            water: WaterField::default(),
            ice: IceField::default(),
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
            blasts: super::blast_ring::Blasts::new(),
            hats: super::hat_pool::HatPool::new(),
            peels: super::peel_pool::PeelPool::new(),
            steps_due: 0.0,
            cohorts: Vec::new(),
            records: super::records::Records::new(w, h),
            stats: super::stats_counters::StatsCounters::new(),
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
        // Extracted `formation` pass (`c3e6031.pretty.js:5901-5913`): a charging
        // cohort leaves its charge once it is out of contact. This port has no
        // `contactAge`, so a cohort with no member inside the charge ring drops
        // the flag and may charge again on the next approach.
        for g in 0..self.cohorts.len() {
            if !self.cohorts[g].charging {
                continue;
            }
            let reach = super::charge::CHARGE_RANGE * super::charge::CHARGE_RANGE;
            let in_contact = self.units.iter().any(|u| {
                u.alive
                    && u.cohort == g as i32
                    && u.target.is_some_and(|t| {
                        self.units.get(t).is_some_and(|v| {
                            v.alive
                                && (v.pos.x - u.pos.x) * (v.pos.x - u.pos.x)
                                    + (v.pos.y - u.pos.y) * (v.pos.y - u.pos.y)
                                    < reach
                        })
                    })
            });
            if !in_contact {
                self.cohorts[g].charging = false;
            }
        }
    }

    /// Extracted `groups.update` alert decay (`c3e6031.pretty.js:2918-2919`):
    /// `alert[g]` bleeds to zero at one second per second. Decayed once per tick
    /// from the sim clock, before the perception pass reads it for sight.
    pub fn decay_cohort_alerts(&mut self, dt: f32) {
        for c in &mut self.cohorts {
            if c.alert > 0.0 {
                c.alert = (c.alert - dt).max(0.0);
            }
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

    /// Every unit the side has ever fielded (`total[side]`, `c3:9888-9909`):
    /// dead bodies stay in `units`, so this includes split children, raised
    /// corpses and colony births. It is the outcome band's denominator.
    pub fn fielded_of(&self, team: u8) -> u32 {
        self.units
            .iter()
            .filter(|u| u.team == team && !u.is_prop())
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
