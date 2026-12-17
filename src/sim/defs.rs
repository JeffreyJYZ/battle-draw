//! Unit definitions loaded from `assets/data/unit-stats.json`.
//!
//! `SIM-EXTRACTION.md` §1 notes `strength` drives threat/odds, not a damage
//! bonus; the JSON has no strength column, so it defaults to `mass` (else 1).

use serde::Deserialize;
use std::sync::LazyLock;

pub use super::defs_table::UNIT_DEFS;
pub use super::defs_table::{
    HILL, HILL_BURN_TIME, HILL_FLAMMABILITY, HILL_HP, HILL_MASS, HILL_RADIUS,
};

#[derive(Clone, Debug, Deserialize)]
pub struct Shield {
    pub arc: f32,
    pub block: f32,
    /// Recoil dealt back to a blocked attacker (`c3e6031.pretty.js:341-350`): 40
    /// on the drilled shield (`:5549`), 0 where the bundle declares none.
    #[serde(default)]
    pub brace: f32,
}

#[path = "flock_def.rs"]
mod flock_def;
pub use flock_def::{Flock, NO_FLOCK};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitDef {
    pub name: String,
    pub hp: f32,
    pub damage_per_hit: Option<f32>,
    /// `damageJitter`: the shot's `rng.signed()` scatter (`c3e6031.pretty.js:11445`).
    #[serde(default)]
    pub damage_jitter: Option<f32>,
    #[serde(default)]
    pub projectile: Option<super::projectile_def::ProjectileDef>,
    pub attack_cooldown_s: Option<f32>,
    pub attack_range: Option<f32>,
    #[serde(default)]
    pub attack_cooldown_jitter: Option<f32>, // `cooldownJitter`, `c3e6031.pretty.js:12956`
    pub walk_speed: Option<f32>,
    pub run_speed: Option<f32>,
    pub max_speed: Option<f32>,
    pub accel: Option<f32>,
    pub decel: Option<f32>,
    pub turn_rate: Option<f32>,
    /// Extracted `turnSpeedFalloff` (`c3e6031.pretty.js:17154`): absent means
    /// the bundle's `Infinity`, so the unit steers holonomically.
    #[serde(default)]
    pub turn_speed_falloff: Option<f32>,
    /// Extracted per-unit `iceGrip` (`c3e6031.pretty.js:1446`, `:15614`,
    /// `:17248`, `:21359`, `:23146`): the bundle's grip on live ice. Absent
    /// means the extracted `S = 0.2` default (`:16688`).
    #[serde(default)]
    pub ice_grip: Option<f32>,
    pub mass: Option<f32>,
    pub radius: f32,
    /// Extracted per-unit `density` (`density ?? 1`, `c3e6031.pretty.js:6358`):
    /// a shot penetrates only when its remaining pen exceeds this body's
    /// density plus any facing shield. Absent means the bundle's default 1.
    #[serde(default)]
    pub density: Option<f32>,
    #[serde(default)]
    pub shield: Option<Shield>,
    #[serde(default)]
    pub water_armor: Option<f32>,
    /// Extracted `sightRange` (`c3e6031:46`, per unit): the radius a unit notices
    /// an enemy at when it is idle. `alertSightRange` is the wider one it uses
    /// once its cohort is already alert.
    #[serde(default = "zero")]
    pub sight_range: f32,
    #[serde(default = "zero")]
    pub alert_sight_range: f32,
    /// Extracted `reactionTime`: seconds a unit stands before it commits to a
    /// newly seen target (`c3e6031:49`, `420` in the brain's `react` gate).
    #[serde(default)]
    pub reaction_time: f32,
    /// Extracted `huntRange`: how far a unit will chase past its sight range.
    /// The bundle spells an unlimited chase `1/0`, which JSON holds as a large
    /// finite number ([`UNLIMITED`]).
    #[serde(default)]
    pub hunt_range: f32,
    /// Extracted `minDistance`: a ranged unit holds this gap from its target and
    /// never closes inside it (`c3e6031:51`).
    #[serde(default)]
    pub min_distance: f32,
    /// The constant a melee brain adds to the two radii when it gates Engage
    /// (`radius_i + radius_e + constant`, e.g. Ape `+7`, Roman `+10`, Zombie `+3`,
    /// Boar `+4`; `c3e6031.pretty.js:17635`, `:15768`, `:15307`, `:22688`).
    /// Ranged defs leave this at 0 because their brain uses `range` instead.
    #[serde(default)]
    pub melee_reach_extra: f32,
    /// Extracted `drilled`: a drilled unit keeps its formation slot exactly and
    /// does not weave while advancing (`c3e6031:52`, `12375`).
    #[serde(default)]
    pub drilled: bool,
    /// Extracted per-unit `waterPace` (`c3e6031:12135` reads it before falling
    /// back to a size-based wade). `None` means the bundle leaves it undefined
    /// for that unit, so the wade default applies.
    #[serde(default)]
    pub water_pace: Option<f32>,
    /// Extracted `plagueCarrier` (`c3e6031:13861` for the Rat): this unit spreads
    /// plague without ever being damaged by it.
    #[serde(default)]
    pub plague_carrier: bool,
    /// Extracted `infectable` declaration (`c3e6031.pretty.js:1468`, `:5153`,
    /// `:5212`, `:15247`, `:18345`, `:20805`): the Zombie bite refuses a body
    /// that declares `infectable: !1` or a risen body. Most brushes declare
    /// `!0`, so the JSON default is true and the exceptions are set in
    /// [`super::defs_table`].
    #[serde(default = "infectable_default")]
    pub infectable: bool,
    /// Extracted `look.hat: !0` (`c3:4933`, `:5583`, `:12410`, `:19177`,
    /// `:20504`, `:22298`): a hatted body can lose its hat to a blast
    /// (`c3:11160`) or a heavy bullet (`c3:6397`). `unit-stats.json` has no
    /// `hat` key, so the table sets it from `hat_for`.
    #[serde(default)]
    pub hat: bool,
    /// Extracted `flammability` (`module527.txt:421` for the hill, `:108` for an
    /// ant): the roll `rng.next() < chance * flammability` that kindles a body
    /// (`c3e6031.pretty.js:11058-11059`).
    #[serde(skip)]
    pub flammability: f32,
    /// Extracted `burnTime` (`module527.txt:422`): how long a kindled body burns,
    /// jittered by `rng.range(0.5, 1.0)` (`c3e6031.pretty.js:11081`).
    #[serde(skip)]
    pub burn_time: f32,
    #[serde(default)]
    pub flock: Option<Flock>,
    #[serde(skip)]
    pub strength: Option<f32>,
    #[serde(skip)]
    pub brush_spacing: f32,
}

fn zero() -> f32 {
    0.0
}

fn infectable_default() -> bool {
    true
}

/// The bundle's `1 / 0` hunt range, held as a finite number so the field can
/// live in JSON. Anything at or above this is an unlimited chase.
pub const UNLIMITED: f32 = 1.0e9;

impl UnitDef {
    /// The flock block, or the no-flock default.
    pub fn flock(&self) -> &Flock {
        self.flock.as_ref().unwrap_or(&NO_FLOCK)
    }

    /// Extracted sight radius: the wider alert radius once the cohort is alert.
    pub fn sight(&self, alert: bool) -> f32 {
        if alert {
            self.alert_sight_range.max(self.sight_range)
        } else {
            self.sight_range
        }
    }

    /// The extracted `waterPace` for this unit, if the bundle names one.
    pub fn water_pace(&self) -> Option<f32> {
        self.water_pace
    }
}

pub fn unit_def_for_brush(brush: u32) -> Option<&'static UnitDef> {
    UNIT_DEFS.get(brush as usize)
}

pub fn index_of(name: &str) -> usize {
    UNIT_DEFS.iter().position(|d| d.name == name).unwrap_or(0)
}

/// Cached def indices, resolved once. The attack path runs per unit per tick,
/// so a linear name scan there is measurable.
pub struct Idx;

impl Idx {
    pub fn of(name: &str) -> usize {
        static CACHE: LazyLock<std::collections::HashMap<&'static str, usize>> =
            LazyLock::new(|| {
                const NAMES: &[&str] = &[
                    "Necromancer",
                    "Archer",
                    "Grenadier",
                    "Ant",
                    "SoldierAnt",
                    "Zombie",
                ];
                NAMES.iter().map(|n| (*n, index_of(n))).collect()
            });
        *CACHE.get(name).unwrap_or(&0)
    }
}
