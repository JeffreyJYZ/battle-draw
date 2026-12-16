//! The extracted per-unit projectile block.
//!
//! `assets/data/unit-stats.json` carries a `projectile` object for every ranged
//! brush (Soldier, Flamethrower, Sniper, Grenadier, Archer, Mage). The bundle's
//! ranged brain reads the same numbers from a per-unit config object
//! (`c3e6031.pretty.js:12870-12960`), and the shot itself is
//! `Lt(t, i, angle, config)` (`c3:11437-11495`):
//!
//! ```text
//! speed  = config.projectileSpeed
//! life   = 1.3 * config.range / config.projectileSpeed      // 11455
//! damage = config.damage + rng.signed() * config.damageJitter
//! pen    = config.penetration ?? 1
//! ```
//!
//! Every key is optional: the JSON is an extraction of the bundle's constants
//! and some blocks are partial (`{"speed": null, "spread": null}` for the
//! Archer). A key that is absent keeps the behaviour of the unit that declares
//! none, never an invented value.

use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectileDef {
    pub speed: Option<f32>,
    /// The Flamethrower's own life base, `0.5` (`c3:4859`): its flame lives
    /// `0.5 * rng.range(0.85, 1.1)` per shot, not `1.3 * range / speed`.
    pub flame_life: Option<f32>,
    pub damage: Option<f32>,
    pub radius: Option<f32>,
    pub magazine: Option<f32>,
    /// The magazine under another name: the Flamethrower and Grenadier have
    /// `ammo` where the Soldier has `magazine` (`c3:4849`, `:11180`).
    pub ammo: Option<f32>,
    pub reload_s: Option<f32>,
    pub spread: Option<f32>,
    pub aim_tolerance: Option<f32>,
    pub blast_radius: Option<f32>,
    pub push: Option<f32>,
    pub stun: Option<f32>,
    pub penetration: Option<u8>,
    /// Extracted `tracer` trail length in px (`c3:20446`, Sniper 140).
    pub tracer: Option<f32>,
    pub noise_radius: Option<f32>,
    /// Declared on the Grenadier (0.6) and Mage (0.2) blast blocks but inert
    /// here: the bundle reads `hatChance` at `c3:11162`, and this port has no
    /// hat-knock branch on a blast. Kept as an extracted key, not a stat.
    pub hat_chance: Option<f32>,
    pub plasma: Option<bool>,
    /// Extracted `movingPenalty` (`c3:12345` Soldier 0.8, `:20456` Sniper 3):
    /// the extra spread a moving shooter pays, scaled by speed over walk speed.
    pub moving_penalty: Option<f32>,
}

/// Extracted flight-time factor: `life = 1.3 * range / speed` (`c3:11455`).
pub const LIFE_FACTOR: f32 = 1.3;

/// The Archer's arrow damage and scatter are code constants in the bundle,
/// not config fields (`45 + 6 * rng.signed()`,
/// `docs/research/data/unit_archer.js:129`), so the JSON has `damagePerHit: null`
/// and `damageJitter: null` for it.
pub const ARCHER_DAMAGE: f32 = 45.0;
pub const ARCHER_DAMAGE_JITTER: f32 = 6.0;

/// Extracted arrow-speed line `k = A + distance * S` (module 625,
/// `c3e6031.pretty.js:22379`): `A = 0.45` and `S = 1/520` are module locals
/// beside the Archer's brain. `k` is the flight time in seconds, so the speed
/// is `distance / k`.
pub const ARCHER_SPEED_INTERCEPT: f32 = 0.45;
pub const ARCHER_SPEED_SLOPE: f32 = 1.0 / 520.0;

/// Extracted blast floor for a magic missile, `minFalloff` 0.4 (`c3:19130`).
/// The grenade's 0.2 already lives in [`super::specials::GRENADE_MIN_FALLOFF`].
pub const MAGE_MIN_FALLOFF: f32 = 0.4;

/// Damage and scatter for one shot: the block's own `damage` first, then the
/// brush's `damagePerHit`/`damageJitter`, then the brush's code constant.
pub fn shot_damage(
    name: &str,
    p: &ProjectileDef,
    per_hit: Option<f32>,
    jitter: Option<f32>,
) -> (f32, f32) {
    if let Some(d) = p.damage.or(per_hit) {
        return (d, jitter.unwrap_or(0.0));
    }
    match name {
        "Archer" => (ARCHER_DAMAGE, ARCHER_DAMAGE_JITTER),
        _ => (0.0, jitter.unwrap_or(0.0)),
    }
}

impl ProjectileDef {
    fn has_speed(&self) -> bool {
        self.speed.is_some_and(|s| s > 0.0)
    }

    /// Shot speed in px/s at `distance` from the shooter. A declared speed is
    /// the extracted `config.projectileSpeed`; the Archer's null block falls to
    /// the bundle's `distance / (A + distance*S)` arrow line (`c3:22379`).
    pub fn speed_at(&self, distance: f32) -> f32 {
        if self.has_speed() {
            return self.speed.unwrap_or(0.0);
        }
        let d = distance.max(1.0);
        d / (ARCHER_SPEED_INTERCEPT + d * ARCHER_SPEED_SLOPE)
    }

    /// Flight time. A declared speed keeps the extracted `1.3*range/speed`
    /// (`c3:11455`); the Archer's arrow lives exactly `A + distance*S` s, the
    /// time the bundle gives it to reach its aim point (`c3:22379`, `:22387`).
    pub fn life_for(&self, range: f32, distance: f32) -> f32 {
        if self.has_speed() {
            LIFE_FACTOR * range.max(1.0) / self.speed_at(range)
        } else {
            ARCHER_SPEED_INTERCEPT + distance.max(1.0) * ARCHER_SPEED_SLOPE
        }
    }

    /// Angular spread, the extracted `config.spread`.
    pub fn spread(&self) -> f32 {
        self.spread.unwrap_or(0.0)
    }

    /// The extracted spread multiplier from `N` (`c3:12952-12953`):
    /// `1 + 1.2*(1-morale) + (speed/walkSpeed)*movingPenalty`.
    pub fn spread_scale(&self, morale: f32, speed: f32, walk_speed: f32) -> f32 {
        let moving = if walk_speed > 0.0 {
            speed / walk_speed * self.moving_penalty.unwrap_or(0.0)
        } else {
            0.0
        };
        1.0 + 1.2 * (1.0 - morale) + moving
    }

    /// Extracted aim gate (`c3:12949`): the shot is held until the unit's
    /// heading is within `aimTolerance` of the aim angle.
    pub fn aim_tolerance(&self) -> f32 {
        self.aim_tolerance.unwrap_or(f32::INFINITY)
    }

    /// Shot damage: the block's own `damage` when it names one, else the
    /// brush's `damagePerHit` (the bundle reads both from the same config).
    pub fn damage(&self, per_hit: Option<f32>) -> f32 {
        self.damage.or(per_hit).unwrap_or(0.0)
    }

    /// Rounds in a full magazine: `magazine`, else `ammo`, else one shot.
    pub fn magazine(&self) -> f32 {
        self.magazine.or(self.ammo).unwrap_or(1.0).max(1.0)
    }

    /// Seconds to reload a magazine, `config.reloadTime`.
    pub fn reload(&self) -> f32 {
        self.reload_s.unwrap_or(0.0)
    }

    /// Blast radius carried by the projectile: the Grenadier's `blastRadius`
    /// 50, or the Mage's `radius` 30 (the bundle's `F.radius`, `c3:19128`).
    pub fn blast(&self) -> f32 {
        self.blast_radius.or(self.radius).unwrap_or(0.0)
    }

    /// Extracted `minFalloff` for the blast this block carries.
    pub fn min_falloff(&self) -> f32 {
        if self.plasma() {
            MAGE_MIN_FALLOFF
        } else if self.blast() > 0.0 {
            super::specials::GRENADE_MIN_FALLOFF
        } else {
            0.0
        }
    }

    pub fn push(&self) -> f32 {
        self.push.unwrap_or(0.0)
    }

    pub fn stun(&self) -> f32 {
        self.stun.unwrap_or(0.0)
    }

    pub fn penetration(&self) -> f32 {
        self.penetration.unwrap_or(1) as f32
    }

    pub fn noise(&self) -> f32 {
        self.noise_radius.unwrap_or(0.0)
    }

    pub fn tracer(&self) -> f32 {
        self.tracer.unwrap_or(0.0)
    }

    pub fn plasma(&self) -> bool {
        self.plasma.unwrap_or(false)
    }
}
