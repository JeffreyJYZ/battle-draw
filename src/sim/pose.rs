//! The pose a unit's body is drawn in, resolved from the sim's own action state.
//!
//! The reference picks a silhouette branch inside its unit shader (`c3e6031.pretty.js:22213`,
//! the `bean()` jaw / `prone` / `hang` / agape branches) from state it keeps per unit. This port
//! keeps that state in [`super::stance`], so every id below is resolved from a real ramp rather
//! than from a caller's guess.
//!
//! Split from `snapshot.rs` so the view struct and the state mapping stay separate files.

use super::unit::Unit;
use crate::sim::fmath::Det;

/// The unit is standing still: the resting silhouette.
pub const POSE_REST: u8 = 0;
/// The unit is moving. The shader animates a walk with limbs (`footStep`, `:22213`), which a
/// static silhouette cannot show, so the renderer draws the resting body for it.
pub const POSE_WALK: u8 = 1;
/// A zombie's jaw hanging open; the shader's default `jaw` is 1.0 (open).
pub const POSE_JAW_OPEN: u8 = 2;
/// A zombie's jaw clamped shut in a bite, a row of teeth.
pub const POSE_JAW_SHUT: u8 = 3;
/// A sniper lying prone (`pose.w`, `c3e6031.pretty.js:2781`: `smoothstep(0.0, 1.0, pose.w)` over
/// the `PRONE_BODY_*` mix). Driven by [`super::stance::Stance::prone`].
pub const POSE_PRONE: u8 = 4;
/// An ape hanging by one arm (`more.y` 6..7, `:22213` `APE_HANG_GRIP`). Driven by
/// [`super::stance::Stance::climb`] while a tree is held.
pub const POSE_HANG: u8 = 5;
/// A snake's jaws agape, mid-strike (`pose.y > 0.25` in the snake branch).
pub const POSE_AGAPE: u8 = 6;
/// A Roman's own look; the variant rides in [`super::snapshot::SnapUnit::pose_variant`].
pub const POSE_ROMAN: u8 = 7;

/// Brush ids, in the catalogue order `src/data.rs` lists them in. Named here because the pose
/// mapping is per brush and a positional literal at the call site would not say why.
pub const BRUSH_SNIPER: usize = 2;
pub const BRUSH_ROMAN: usize = 3;
pub const BRUSH_APE: usize = 11;
pub const BRUSH_SNAKE: usize = 14;
pub const BRUSH_ZOMBIE: usize = 16;

/// A body below this speed reads as standing still, in px/s.
const WALK_EPS: f32 = 1.0;

/// Extracted: a sniper is drawn prone once the ramp is most of the way down. The shader's own
/// curve is `smoothstep(0.0, 1.0, pose.w)` (`:2781`), so anything past half already reads as flat;
/// the mapping switches where the silhouette is unambiguously the low one.
const PRONE_AT: f32 = 0.5;

/// Extracted: `ct()` reports `6 + min(0.999, climb)` (`c3e6031.pretty.js:17943`) and the shader
/// treats `more.y` 6..7 as hanging. Any climb past the ground pose is therefore a hang.
const HANG_AT: f32 = 0.0;

/// Extracted `ZOMBIE_HOLD` (`c3e6031.pretty.js:22213`), a fraction of the attack pose, not
/// seconds: the shader computes `t = 1 - pose.y` and clamps the jaws shut while `t < 0.4`, so the
/// bite reads shut from the snap until 40% of the way through.
const ZOMBIE_HOLD: f32 = 0.4;

/// Extracted: the shader draws the head agape whenever `pose.y` is up and shuts it below 0.02
/// (`c3e6031.pretty.js:22213`, the `v_pose.y < 0.02` guards around the skull and mouth line).
const SNAKE_GAPE_AT: f32 = 0.02;

/// Extracted `pose.y`: 1 at the strike falling to 0 (`c3e6031.pretty.js:6159-6163`), which the
/// shader's zombie-jaw and snake-gape branches read directly. `None` at rest, which is what the
/// shader's `pose.y > 0.0` guards test.
fn pose_attack(u: &Unit) -> Option<f32> {
    (u.stance.attack > 0.0).then_some(u.stance.attack)
}

/// The pose this unit draws in, as `(pose, variant)`.
///
/// A zombie always draws a jaw (its face hangs open at rest, as the shader's default does) and
/// clamps it shut through the bite; a snake draws its gape while it strikes and its rest shape
/// otherwise; a Roman always draws its own look; an ape hangs while it holds a tree; a sniper lies
/// down while it is prone. Every other brush splits on whether it is moving.
pub fn pose_for(u: &Unit) -> (u8, u8) {
    let moving = u.vel.x.det_hypot(u.vel.y) > WALK_EPS;
    let base = if moving { POSE_WALK } else { POSE_REST };
    match u.def {
        BRUSH_ZOMBIE => {
            // Extracted `:2831-2834`: the jaw is driven by the attack pose while a bite is running,
            // and hangs open (`jaw` 1.0) at rest. `t` is how far through the 0.3 s pose it is.
            let shut = pose_attack(u).is_some_and(|a| 1.0 - a < ZOMBIE_HOLD);
            (if shut { POSE_JAW_SHUT } else { POSE_JAW_OPEN }, 0)
        }
        BRUSH_SNAKE => {
            // Extracted `:22213`: the head gapes while `pose.y` is up, shuts below 0.02.
            let gape = pose_attack(u).is_some_and(|a| a > SNAKE_GAPE_AT);
            (if gape { POSE_AGAPE } else { base }, 0)
        }
        BRUSH_ROMAN => (POSE_ROMAN, 0),
        BRUSH_APE if u.stance.perch > 0 && u.stance.climb > HANG_AT => (POSE_HANG, 0),
        BRUSH_SNIPER if u.stance.prone >= PRONE_AT => (POSE_PRONE, 0),
        _ => (base, 0),
    }
}

#[cfg(test)]
#[path = "pose_tests.rs"]
mod tests;
