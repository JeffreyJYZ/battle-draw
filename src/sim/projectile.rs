//! A live projectile: the entity a projectile block spawns.
//!
//! Split from [`super::world`] so the world container stays under the repo's
//! per-file cap; the definition the shot is built from is [`super::projectile_def`]
//! and the per-tick travel is [`super::projectile_step`].

use crate::types::Vec2;

/// Extracted wall restitution (`c3e6031.pretty.js:3721-3722`): a lobbed
/// projectile that meets a solid wall reverses both velocity components and
/// keeps half their speed, `vx *= -0.5; vy *= -0.5`.
pub const WALL_RESTITUTION: f32 = 0.5;
/// Extracted ground-bounce speed scale (`c3:3788`): `n = 0.5`, or `0.85` on ice.
pub const BOUNCE_SCALE: f32 = 0.5;
pub const ICE_BOUNCE_SCALE: f32 = 0.85;
/// Extracted ground-bounce scatter (`c3:3787`): `a = 0.5 * rng.signed()`, and a
/// third as much on ice.
pub const BOUNCE_SCATTER: f32 = 0.5;
pub const ICE_BOUNCE_SCATTER: f32 = 0.3;
/// Extracted refill fuse after a bounce (`c3:3793`): `max(0.18, 0.4*maxLife)`.
pub const BOUNCE_MIN_LIFE: f32 = 0.18;
pub const BOUNCE_LIFE_FRACTION: f32 = 0.4;
/// Extracted throw bound `rng.int(4)` (`c3:5078`): a thrown grenade relights
/// 0 to 3 times; the JSON block's `bounces: 4` is this argument, not a config
/// field, so the struct no longer carries it.
pub const GRENADE_BOUNCES: i32 = 4;
/// Extracted wall-clear threshold (`c3:3712`): a projectile meets a wall only
/// while `4*apex*r*(1-r) < 10`, so an arcing grenade passes over one mid-arc.
pub const WALL_CLEAR_HEIGHT: f32 = 10.0;
/// Extracted apex loss on a ground relight (`c3:3797`): `apex *= 0.3`, and
/// `0.12` on ice.
pub const APEX_BOUNCE_SCALE: f32 = 0.3;
pub const ICE_APEX_BOUNCE_SCALE: f32 = 0.12;

#[derive(Clone, Copy, Debug, Default)]
pub struct Projectile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub damage: f32,
    pub team: u8,
    pub alive: bool,
    pub life: f32,
    /// Life the projectile had when it was last relit, so a ground bounce can
    /// reset to a fraction of it (`c3:3793`, `c3:3796`).
    pub max_life: f32,
    /// Blast radius on expiry or contact (0 = no blast). A grenade's is
    /// `Ee.radius` 50, a plasma bolt's `F.radius` 30.
    pub blast: f32,
    /// Arc height in px (`apex`, `c3:12641`): a launched grenade carries
    /// `0.3 * distance` (`:5076`), a death-dropped one 5 (`:5115`), an arrow
    /// `0.35 * distance` (`:22396`). 0 for a flat shot.
    pub apex: f32,
    /// Extracted `minFalloff` floor: 0.2 on a grenade blast (`c3:4884`),
    /// 0.4 on a magic missile (`c3:19130`).
    pub min_falloff: f32,
    /// Blast knockback, the extracted `push` (`c3:11159`).
    pub push: f32,
    /// Blast stun seconds, the extracted `stun` (`c3:11159`).
    pub stun: f32,
    /// Blast noise radius, the extracted `noiseRadius` (`c3:11183`).
    pub noise_radius: f32,
    /// Extracted remaining penetration (`c3:11469`, spent in `ct`/`ot`,
    /// `c3:3529`, `3543`). 1 by default, 3 for a Sniper.
    pub penetration: f32,
    /// The last body it passed through (`passed`, `c3:3530`), so it is not hit
    /// twice. `-1` when it has passed none.
    pub passed: i32,
    /// Ground relights left (`bounces`, `c3:3780`).
    pub bounces: u8,
    /// Ice-boost marker: an expiry on ice doubles the drawn scale once and
    /// grants one more bounce (`c3:3777`).
    pub scale: f32,
    /// A plasma bolt (`plasma: true`): it ignores deep water's damping and
    /// bursts on contact instead of passing (`c3:11109`, `c3:6341`).
    pub plasma: bool,
    /// A Ninja shuriken (`shuriken: true`): the explicit identity the bundle
    /// carries as `P.a` (`:12581-12588`). Set only by the shuriken spawn
    /// (`ninja_shuriken.rs`), never inferred from mutable flight state, so a
    /// zero-penetration grenade or arrow is not mistaken for one.
    pub shuriken: bool,
    /// Extracted tracer trail length in px (`c3:11466`), 0 when untraced.
    /// Drawing only; the sim carries it for the renderer.
    pub trail: f32,
    /// The firing unit's index, `-1` for a spawn with no owner
    /// (`c3e6031.pretty.js:11450-11460`, `owner` with `ownerGen`). A hit only
    /// credits it while the unit is alive (`isCurrent`, `:3615-3616`).
    pub owner: i32,
    /// Extracted `p.alight` (spawn default 0, `c3:12690-12724`): the Dragon's
    /// fireball sets it (`:1986`), an Archer's arrow copies its spawner's
    /// `kindled` flag (`:22397`), and the Flamethrower's closure never sets it
    /// (`:4844-4871`), so a flame stays non-alight. It picks the Flame hit arms
    /// (`c3:3644-3661`) and the arrow ignite arms (`:3863`, `:3913`).
    pub alight: bool,
}

/// The arc a shared ranged shot spawns with: an Archer's arrow is
/// `0.35 * w` (`c3:22396`), where the bundle's `w` is the distance from the
/// muzzle to the post-spread aim point, and this port's `speed * life` is
/// exactly `distance`; every other shared shot is flat. The bundle's
/// post-spread aim point is not modelled here (the port spreads by angle),
/// which is the recorded gap.
pub fn shot_apex(name: &str, distance: f32) -> f32 {
    if name == "Archer" {
        0.35 * distance
    } else {
        0.0
    }
}

#[cfg(test)]
#[path = "alight_tests.rs"]
mod alight_tests;

#[cfg(test)]
#[path = "projectile_apex_tests.rs"]
mod apex_tests;

impl Projectile {
    /// Flight progress `r = 1 - life/maxLife` (`c3:3710`). A shot with no
    /// recorded life reads as fully flown, so a fixture's default draws flat.
    pub fn flight(&self) -> f32 {
        if self.max_life <= 0.0 {
            return 1.0;
        }
        (1.0 - self.life / self.max_life).clamp(0.0, 1.0)
    }

    /// Arc height above the ground right now: `4*apex*r*(1-r)` (`c3:3712`,
    /// `:28116`). Zero at launch and at landing, `apex` at mid-flight.
    pub fn arc_height(&self) -> f32 {
        let r = self.flight();
        4.0 * self.apex * r * (1.0 - r)
    }

    /// A lobbed projectile (a grenade): it has a blast but is not a plasma
    /// bolt, so it flies over bodies and bounces off walls (`c3:3721`).
    pub fn lobbed(&self) -> bool {
        self.blast > 0.0 && !self.plasma
    }
}
