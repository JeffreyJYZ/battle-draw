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
    /// The steam field (`Rt`, `c3e6031.pretty.js:4119-4211`): puffs that conceal
    /// bodies and block sight lines. Stepped by [`super::conceal::pass`].
    pub steam: super::steam::SteamField,
    /// The Snake trail registry and dead FIFO (`t.snakes`,
    /// `c3e6031.pretty.js:21256-21309`), cleared with the rest of the field
    /// state (`:7089`).
    pub snakes: super::snake_bodies::SnakeBodies,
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
    /// Extracted formation front angle (`c3e6031:3966-4049`).
    pub front: f32,
    /// Extracted formation column count (`files`).
    pub files: u32,
    /// Extracted `laidOut[g]`: member count at last layout.
    pub laid_out: u32,
    /// Cohort centroid (`cx,cy`).
    pub cx: f32,
    pub cy: f32,
    /// Cohort offset from home (`offX/offY`).
    pub off_x: f32,
    pub off_y: f32,
    /// Extracted `groups.radius[g]` (`c3e6031.pretty.js:2912-2914`): `1.5 *
    /// sqrt` of the members' centroid variance. The Boar Advance brain reads it
    /// (`:22635`).
    pub radius: f32,
    /// Extracted `groups.contactAge[g]` (`c3e6031.pretty.js:2917`, reset by
    /// `reportContact` `:2862`): seconds since a member last had a target.
    /// A cohort is created at infinity (`:2822`).
    pub contact_age: f32,
    /// Extracted `groups.contactSince[g]` (`c3e6031.pretty.js:2778`): the clock
    /// the current contact streak began, written by `reportContact` only once
    /// the previous contact had aged past 2 s (`:2851`). A Float32Array slot
    /// starts at 0 (`:2732`), and `create` never resets it (`:2820-2837`).
    pub contact_since: f32,
    /// Extracted `groups.intelSince[g]` (`c3e6031.pretty.js:2779`): the clock
    /// the Hunt pass first found intel, set on the 0 -> 1 edge only (`:5868`).
    pub intel_since: f32,
    /// Extracted `groups.inContact[g]` (`:2920`, `markEngaged` `:2865`): a member
    /// is engaged inside the charge ring.
    pub in_contact: bool,
    /// Extracted `groups.contactNow[g]` (`:2782`, `:2865`, `:2920-2921`): the
    /// engagement marks the brain made this tick. `update_cohorts` turns it into
    /// `in_contact` next tick and clears it, so the wheel reads last tick's marks.
    pub contact_now: u16,
    /// Extracted `groups.contactX/contactY[g]` (`:2821`, stored by
    /// `reportContact` `:2860-2862`): the target point of the last reported
    /// contact, the object the front wheels toward while `contact_age < 5`.
    pub contact_x: f32,
    pub contact_y: f32,
    /// Extracted `groups.objX/objY[g]` (`:5918-5920`): the point this tick's
    /// wheel aims at, contact point or intel centroid.
    pub obj_x: f32,
    pub obj_y: f32,
    /// Extracted `groups.wheeling/marching[g]` (`:5937-5953`): the wheel
    /// hysteresis latch, and whether the cohort is aligned enough to march.
    /// `marching` drives the Roman drilled branch and its stride phase
    /// (`:5683`, `:23938`); heard-march audio (`:8421`) is ported
    /// (`docs/reports/2026-12-23-heard-march.md`), while the stamp it times is
    /// `march_stamp`.
    pub wheeling: bool,
    pub marching: bool,
    /// The animation system's own `marching[g]` copy (`:23836-23846`):
    /// last tick's `alive && drilled && marching`, the edge the stamp reads.
    pub march_live: bool,
    /// Extracted `stampAt[g]` (`:23833`, `:23841-23844`): the clock a cohort
    /// stopped marching at, `None` until then (the bundle's `-1e9`). The
    /// 0.22 s size bob counts from it.
    pub march_stamp: Option<f32>,
    /// Extracted `groups.pressureX/pressureY/pressureTotal[g]` (`:2887-2900`):
    /// the member `threatX/threatY/threat` sums, and their `calm*` smooths
    /// (`:5926-5931`) that drive the wheel.
    pub pressure_x: f32,
    pub pressure_y: f32,
    pub pressure_total: f32,
    pub calm_pressure_x: f32,
    pub calm_pressure_y: f32,
    pub calm_pressure_total: f32,
    /// Extracted `groups.volleyAt[g]` (`c3e6031.pretty.js:2836`, `:22408-22412`):
    /// the clock the Archer volley currently scheduled for this cohort will
    /// loose at. A new group starts at `-Infinity` so the first member takes the
    /// "no volley yet" branch.
    pub volley_at: f32,
    /// Extracted `groups.volleyReady[g]` (`:2837`, `:22409-22411`): the clock
    /// the next volley may start, one cadence after the last.
    pub volley_ready: f32,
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
            steam: super::steam::SteamField::new(),
            snakes: super::snake_bodies::SnakeBodies::default(),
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
            // A new group starts with no contact (`c3:2822`).
            self.cohorts[c].contact_age = f32::INFINITY;
            // Extracted `create` initialises both volley clocks (`:2836-2837`):
            // no volley scheduled yet, and the ready gate at 0. No later group
            // pass resets them (`volleyAt` is read only at `:22407-22412`).
            self.cohorts[c].volley_at = f32::NEG_INFINITY;
            self.cohorts[c].volley_ready = 0.0;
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
    pub fn recount_cohort_sizes(&mut self) {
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

    /// Extracted `groups.update` (`c3e6031.pretty.js:2871-2922`), the pass `step`
    /// runs before every system (`:6841`): sizes, centroids, pressure sums,
    /// `contactAge += dt`, alert decay, `inContact` from the previous brain's
    /// `markEngaged`, then `contactNow = 0`.
    pub fn update_cohorts(&mut self, dt: f32) {
        super::formation::formation_sync::update_cohort_state(self, dt);
    }

    /// Extracted `formation` system (`c3e6031.pretty.js:5894-5954`): the charge
    /// release, the periodic re-layout, the front wheel and the march stamp.
    pub fn shape_cohorts(&mut self, dt: f32) {
        super::formation::formation_sync::sync_cohort_formations(self, dt);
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
