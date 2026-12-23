//! Generation reset and brush predicates for `anim_fx_step` (`:23857-23870`,
//! `:26092-26104`, `:26655-26673`).

use crate::sim::defs::UNIT_DEFS;
use crate::sim::world::Unit;

/// Reset the springs on a new generation: `pose`'s gen reset (`:23857-23870`)
/// plus `restSprings` (`:26655-26673`).
pub(super) fn reset(u: &mut Unit) {
    let fx = &mut u.anim.fx;
    fx.gen_id = u.generation;
    fx.look = f32::NAN;
    fx.look_v = 0.0;
    fx.wt = 0.0;
    fx.aim = f32::NAN;
    fx.tilt = 0.0;
    fx.slip = 0.0;
    fx.stagger = 0.0;
    fx.jolt = 0.0;
    fx.jolt_v = 0.0;
    fx.squash_a = 0.0;
    fx.squash_v = 0.0;
    fx.seen_hit = u.hit_at;
    fx.lean = 0.0;
    u.anim.sway = 0.0;
    u.anim.sway_v = 0.0;
    u.anim.last_vx = u.vel.x;
}

/// The bundle brushes whose look shape is Rat, Ant or Piranha (`:26093`).
pub(super) fn is_bt(u: &Unit) -> bool {
    matches!(
        UNIT_DEFS[u.def].name.as_str(),
        "Rat" | "Ant" | "SoldierAnt" | "Piranha"
    )
}

/// Ant and Piranha smooth `Bt` through `this.tilt`; Rat does not (`:26100-26103`).
pub(super) fn smooths_bt(u: &Unit) -> bool {
    matches!(
        UNIT_DEFS[u.def].name.as_str(),
        "Ant" | "SoldierAnt" | "Piranha"
    )
}
