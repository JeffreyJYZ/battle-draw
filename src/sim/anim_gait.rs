//! The walk channels: stride size (`v_walk.y`) and limp (`v_walk.z`).
//!
//! Extracted from the unit draw pass (`c3e6031.pretty.js:23871-23961`,
//! `:24143-24188`) and consumed by `beanFeet` (`:22213`):
//!
//! - stride size is `st * A`, where `st` eases towards `at` at `8/s` and `A` is
//!   `1.6` while fleeing. `at` is `min(1.3, max(0, speed - 8) / (0.6 * walkSpeed))`,
//!   so a standing body is 0, a walk a fraction, and a run past `0.6 * walkSpeed`
//!   saturates. `beanFeet` clamps it to 0..1 and a held weapon reads `min(., 1)`.
//! - limp is `clamp((0.45 - hpRatio) / 0.3, 0, 1)`: none above 45% HP, full at
//!   15%. An undead body (a Zombie brush, or a risen look that is not a Boar,
//!   Slime, Alligator or Cheetah) gets a fixed `0.7` limp on a per-unit roll.
//!
//! The stride target's two extra terms, `0.9 * slip` and `0.9 * stagger`
//! (`:23957-23958`), read the springs in `anim_fx`. The per-unit roll uses the
//! stable [`Unit::id`] where the bundle uses the slot index: the same
//! distribution, not the same body.

use super::super::defs::UNIT_DEFS;
use super::super::state;
use super::super::unit_kind::UnitKind;
use super::super::world::Unit;
use crate::sim::fmath::Det;

/// Stride ease rate, `8 * frameDt` clamped to one (`:23961`).
pub const STRIDE_RATE: f32 = 8.0;
/// The speed below which a body makes no stride, `8` px/s (`:23955`).
pub const STRIDE_DEAD: f32 = 8.0;
/// The walk-speed fraction the ramp spans, `0.6` (`:23955`).
pub const STRIDE_GAIN: f32 = 0.6;
/// The amplitude cap, `1.3` (`:23954`).
pub const STRIDE_MAX: f32 = 1.3;
/// The flee multiplier, `A = 1.6` (`:23872`).
pub const FLEE_STRIDE: f32 = 1.6;
/// HP ratio above which a body does not limp, `0.45` (`:23873`).
pub const LIMP_HP: f32 = 0.45;
/// The HP span over which limp reaches one, `0.3` (`:23873`).
pub const LIMP_SPAN: f32 = 0.3;
/// The fixed limp some undead bodies carry, `0.7` (`:23881`).
pub const UNDEAD_LIMP: f32 = 0.7;
/// The per-unit spread, `0.618034` (`:23881`).
const SPREAD: f32 = 0.618034;

/// The stride target, the bundle's `at`: a speed ramp with an 8 px/s dead zone,
/// raised by `0.9 * slip` and `0.9 * stagger` (`:23951-23959`).
pub fn stride_target(u: &Unit) -> f32 {
    let speed = if u.stun > 0.0 {
        0.0
    } else {
        u.vel.x.det_hypot(u.vel.y)
    };
    let walk = UNIT_DEFS[u.def].walk_speed.unwrap_or(60.0).max(1.0);
    let base = ((speed - STRIDE_DEAD).max(0.0) / (STRIDE_GAIN * walk)).min(STRIDE_MAX);
    base.max(0.9 * u.anim.fx.slip).max(0.9 * u.anim.fx.stagger)
}

/// The limp target, the bundle's `S`: wound-driven, with the undead floor.
pub fn limp_target(u: &Unit) -> f32 {
    let mut limp = ((LIMP_HP - u.hp_ratio()) / LIMP_SPAN).clamp(0.0, 1.0);
    if limps_unevenly(u) && (SPREAD * u.id as f32).rem_euclid(1.0) < 0.3 {
        limp = limp.max(UNDEAD_LIMP);
    }
    limp
}

/// The bundle's `M`: a Zombie brush, or an undead look that is not one of the
/// four brushes it excludes (`:23874-23881`).
fn limps_unevenly(u: &Unit) -> bool {
    let name = &UNIT_DEFS[u.def].name;
    u.kind == UnitKind::Zombie
        || (u.extracted_undead()
            && !matches!(name.as_str(), "Boar" | "Slime" | "Alligator" | "Cheetah"))
}

/// Step stride size and limp for one unit.
pub fn step(u: &mut Unit, dt: f32) {
    let target = stride_target(u);
    u.anim.stride_amp += (target - u.anim.stride_amp) * (STRIDE_RATE * dt).min(1.0);
    let flee = if u.state == state::FLEE {
        FLEE_STRIDE
    } else {
        1.0
    };
    u.anim.stride_size = u.anim.stride_amp * flee;
    u.anim.limp = limp_target(u);
}
