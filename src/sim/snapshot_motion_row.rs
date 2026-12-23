//! Build one unit's [`SnapMotion`] row from the world and the unit's integrated
//! animation state (split from `snapshot_rebuild.rs` to keep both under the cap).

use super::super::anim::fx as anim_fx;
use super::super::defs::UNIT_DEFS;
use super::super::world::{Unit, World};
use super::SnapMotion;
use crate::sim::fmath::Det;

/// The extracted eye-dart spread, `0.618034` (`c3e6031.pretty.js:26375`,
/// `(0.618034 * i) % 1`): each Giant's pupil is on its own beat.
const DART_SPREAD: f32 = 0.618034;

pub(super) fn row(
    w: &World,
    i: usize,
    u: &Unit,
    giant: bool,
    dragon: super::super::dragon::Pose,
) -> SnapMotion {
    let fx = &u.anim.fx;
    // Snake records take the bundle's writeSnake path and skip the general Jt
    // block (`:25988-25990`), so no general lean/spin applies to them.
    let snake = UNIT_DEFS[u.def].name == "Snake";
    SnapMotion {
        mood: u.anim.mood,
        angry: super::super::anim::angry(u),
        sway: u.anim.sway,
        walk_phase: u.anim.walk_phase,
        stride_size: u.anim.stride_size,
        limp: u.anim.limp,
        eating: super::super::anim::eating(u),
        eat: super::super::anim::eat_fraction(u),
        undead: u.extracted_undead(),
        skeleton: u.skeleton,
        hatless: u.hatless,
        attack: u.stance.attack,
        aim: fx.aim_or(u.facing),
        daze: super::motion_rows::daze(u.stun),
        flinch_at: u.flinch_at,
        time: w.time,
        index: i as f32,
        dart_seed: (DART_SPREAD * i as f32).det_fmod(1.0),
        hop_lift: u.slime.lift,
        march_dip: crate::sim::roman_march::stamp_dip_at(w, i),
        giant_tree: u.giant.role,
        giant_lift: u.giant.lift(w.time),
        giant_windup: if giant { u.anim.windup } else { 0.0 },
        giant_attack: if giant { u.stance.attack } else { 0.0 },
        raise: super::motion_rows::mage_raise(u.def, u.sub_state, u.timer, w.time),
        dragon_wings: dragon.wings,
        dragon_flap: dragon.flap,
        dragon_jaws: dragon.jaws,
        dragon_tail: dragon.tail,
        dragon_head: dragon.head,
        lean: if snake {
            0.0
        } else {
            fx.lean + anim_fx::spin_turn(u, w.time)
        },
        squash_a: fx.squash_a,
    }
}
