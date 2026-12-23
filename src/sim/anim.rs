//! Per-unit animation state the renderer reads: the mood channel, the sway spring
//! and the walk phase.
//!
//! All three are the bundle's own per-unit draw state, integrated once per sim
//! tick rather than in the renderer:
//!
//! - `mood` is the face channel (`v_walk.w`, `c3e6031.pretty.js:26296`), smoothed
//!   towards its target at `7/s` (`:24198-24200`). A frightened unit is positive,
//!   a charging or striking one negative, and the shader's `beanFace` reads
//!   `angry = max(-mood, 0)` to redden an eye and knit a brow.
//! - `sway` is `v_spring.x`, the damped spring behind a lagging weapon, ear or
//!   plume (`:26178-26198`), integrated in [`super::sway`].
//! - `walk_phase` is `v_walk.x`, the stride phase (`:26293`).
//!
//! A unit also carries an eat timer here: a Giant that brings down a small
//! victim holds its meal for [`EAT_TIME`], which is the port's cut of the
//! bundle's grab-and-eat carry (`docs/research/data/unit_giant.js` `carry`).

use super::defs::UNIT_DEFS;
use super::state;
use super::unit_kind::UnitKind;
use super::world::Unit;
use std::f32::consts::TAU;

#[path = "anim_fx.rs"]
pub mod fx;
#[path = "anim_gait.rs"]
mod gait;

/// Extracted mood smoothing rate, `7 * frameDt` clamped to 1
/// (`c3e6031.pretty.js:24199`).
pub const MOOD_RATE: f32 = 7.0;
/// How long a Giant holds its meal after a kill, in seconds. The bundle's eat
/// runs through its carry sub-state (`carry: function`, `docs/research/data/unit_giant.js`);
/// this port has no giant carry, so the hold is the render-visible span of it.
pub const EAT_TIME: f32 = 1.0;
/// The victim mass a Giant can eat: the bundle's grab test is `mass < 2.5`
/// (`docs/research/data/unit_giant.js`, `u.mass[e] < 2.5`).
pub const EAT_MASS: f32 = 2.5;
/// The bundle's Giant wind-up window: `cooldown / 0.6` (`c3:24145-24153`).
pub const GIANT_WINDUP_WINDOW: f32 = 0.6;
/// Its smoothing rate, `min(1, 10 * frameDt)` (`:24145-24153`).
pub const GIANT_WINDUP_RATE: f32 = 10.0;

/// The walk and face state a unit integrates every tick.
///
/// Kept as one member of [`Unit`] so the body's own field list stays short and
/// every consumer reaches it as `u.anim.sway`, never a set of loose floats.
#[derive(Clone, Copy, Debug, Default)]
pub struct Anim {
    /// The smoothed mood channel, `v_walk.w`: > 0 frightened, < 0 angry.
    pub mood: f32,
    /// The sway spring's value, `v_spring.x`, clamped to ±[`super::sway::LIMIT`].
    pub sway: f32,
    /// The sway spring's velocity.
    pub sway_v: f32,
    /// Last tick's velocity x, for the start/stop/turn kick (`:26187`).
    pub last_vx: f32,
    /// The walk cycle phase in radians, `v_walk.x`.
    pub walk_phase: f32,
    /// The stride size, `v_walk.y`: the smoothed gait amplitude, up to `1.3` and
    /// `1.6x` while fleeing. `beanFeet` clamps it to 0..1; a held weapon reads
    /// `min(stride, 1)`.
    pub stride_size: f32,
    /// The stride amplitude before the flee multiplier, the bundle's `st`
    /// (`c3e6031.pretty.js:24187`): kept so the multiplier lands after smoothing,
    /// as the bundle applies it.
    pub stride_amp: f32,
    /// The limp channel, `v_walk.z`: rises as HP falls, and an undead body may
    /// carry a fixed limp. `beanFeet` shortens the second foot's lift and shifts
    /// the first foot by `-0.2 * limp`.
    pub limp: f32,
    /// This tick crossed a footfall (`:23962-23968`): the step-sound pass reads it.
    pub footfall: bool,
    /// Seconds of Giant meal left; 0 for every other body.
    pub eat: f32,
    /// The Giant's club wind-up, `v_pose.w` (`c3:24145-24153`): 0..1, smoothed at 10/s
    /// towards `1 - cooldown / 0.6` only while engaging with no active attack. 0 for
    /// every other brush and the moment a blow lands.
    pub windup: f32,
    /// The remaining `Jt` draw state and its sim inputs ([`fx::Fx`]).
    pub fx: fx::Fx,
}

impl Anim {
    /// Fresh state with the bundle's per-unit phase seed: `phase[i]` starts at
    /// `(2.39996 * i) % 2PI` (`c3e6031.pretty.js:23859`), so a crowd is not in
    /// lockstep.
    pub fn seeded(id: u32) -> Self {
        Self {
            walk_phase: (2.39996 * id as f32) % TAU,
            ..Self::default()
        }
    }
}

/// Step one unit's animation channels by `dt`.
pub fn step(u: &mut Unit, dt: f32) {
    step_march(u, dt, None);
}

/// Step one unit's animation channels by `dt`, forcing the walk phase from the
/// bundle's marching clock when `march_clock` is `Some` (`:23934-23940`), with
/// the neutral view environment (no ice, no plague onset).
pub fn step_march(u: &mut Unit, dt: f32, march_clock: Option<f32>) {
    step_march_env(u, dt, march_clock, fx::Env::default());
}

/// Step one unit's animation channels and the `Jt` state with `env`: the
/// bundle's order is gait, look/wt, sway phase, then the turn springs.
pub fn step_march_env(u: &mut Unit, dt: f32, march_clock: Option<f32>, env: fx::Env) {
    gait::step(u, dt);
    mood_step(u, dt);
    windup_step(u, dt);
    u.anim.eat = (u.anim.eat - dt).max(0.0);
    super::sway::advance_phase(u, dt, march_clock);
    fx::step_unit(u, dt, env);
}

/// The Giant wind-up target, the bundle's `t` (`c3:24145-24153`): only while
/// engaging with no active attack pose does the last [`GIANT_WINDUP_WINDOW`] of
/// cooldown raise the club. Every other brush and state keeps a zero target.
pub fn windup_target(u: &Unit) -> f32 {
    if u.kind == UnitKind::Giant && u.state == state::ENGAGE && u.stance.attack <= 0.0 {
        (1.0 - u.cooldown / GIANT_WINDUP_WINDOW).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn windup_step(u: &mut Unit, dt: f32) {
    let target = windup_target(u);
    u.anim.windup = if u.stance.attack > 0.0 {
        0.0
    } else {
        u.anim.windup + (target - u.anim.windup) * (GIANT_WINDUP_RATE * dt).min(1.0)
    };
}

/// The mood target, the bundle's `Mt` (`c3e6031.pretty.js:24189-24197`):
/// `Flee` is frightened (1), a positive fear sample is its own value, `Charge`
/// is -1 and a melee `Engage` -0.6; anything else is neutral.
pub fn mood_target(u: &Unit) -> f32 {
    if u.state == state::FLEE {
        1.0
    } else if u.fear > 0.0 {
        u.fear
    } else if u.state == state::CHARGE {
        -1.0
    } else if u.state == state::ENGAGE && UNIT_DEFS[u.def].projectile.is_none() {
        -0.6
    } else {
        0.0
    }
}

fn mood_step(u: &mut Unit, dt: f32) {
    let target = mood_target(u);
    u.anim.mood += (target - u.anim.mood) * (MOOD_RATE * dt).min(1.0);
}

/// The angry weight a face reads, `max(-mood, 0)` (`beanFace`, `:22213`).
pub fn angry(u: &Unit) -> f32 {
    (-u.anim.mood).max(0.0)
}

/// How far into its meal a Giant is, the raw fraction 0..1: the bundle's `eat = lift - 2.0`
/// (`c3e6031.pretty.js:22213`), which its chomp oscillates on. 0 when not eating.
pub fn eat_fraction(u: &Unit) -> f32 {
    if u.anim.eat <= 0.0 {
        return 0.0;
    }
    (1.0 - u.anim.eat / EAT_TIME).clamp(0.0, 1.0)
}

/// How far into its meal a Giant is, 0..1, shaped like the shader's
/// `eating = smoothstep(0, 0.2, eat)` (`:22213`): 0 when not eating. The 0.2 ramp
/// flattens at 1 for the rest of the meal, which is why the chomp reads
/// [`eat_fraction`] instead.
pub fn eating(u: &Unit) -> f32 {
    let t = (eat_fraction(u) / 0.2).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
#[path = "anim_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "anim_gait_tests.rs"]
mod gait_tests;
