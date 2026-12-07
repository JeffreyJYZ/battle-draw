//! The Necromancer's extracted numbers, split from the brain so both files
//! stay under the repo's per-file cap.
//!
//! Source: `c3e6031.pretty.js:18301-18304` (`x = 300`, `k = 90`, `A = 1.2`),
//! `:18441-18468` (shock radius and weights, cooldown) and `:18483-18558` (the
//! role gate, the hop and the seek split).

/// The `x = 300` of the push-away ramp and the enemy scan (`c3:18374`, `18569`).
pub const ENEMY_SIGHT: f32 = 300.0;
/// Bodies within this radius of the target corpse rise, the extracted `k = 90`.
pub const RAISE_RADIUS: f32 = 90.0;
/// Wind-up, the extracted `A = 1.2` (`c3:18553`).
pub const RAISE_TIME: f32 = 1.2;
/// Cooldown paid by a successful raise (`c3:18468`).
pub const RAISE_COOLDOWN: f32 = 0.5;
/// The target corpse of another Necromancer is off limits within `2 * k`.
pub const RESERVE: f32 = 2.0 * RAISE_RADIUS;
/// Morale shock radius, the extracted `C = 240`.
pub const SHOCK_RADIUS: f32 = 240.0;
pub const SHOCK_BASE: f32 = 0.8;
pub const SHOCK_PER_BODY: f32 = 0.05;
pub const SHOCK_MAX: f32 = 1.0;
/// A risen body is never larger than this, the extracted `r.h = 46`.
pub const MAX_RISEN_RADIUS: f32 = 46.0;
/// The `subState` a Necromancer is in while winding up (`_ = 1`).
pub const RAISING: u8 = 1;
/// A hop waits this long after the last one, `t.time - hopStart >= 6`
/// (`c3:18379`, `:18528`).
pub const HOP_COOLDOWN: f32 = 6.0;
/// A hop lands this far from the corpse, on the Necromancer's side (`c3:18535`).
pub const HOP_GAP: f32 = 28.0;
/// A hop needs no enemy this close to the corpse (`c3:18529`), and a raise is
/// dropped when an enemy is this close to the Necromancer (`c3:18403`).
pub const HOP_CLEAR: f32 = 120.0;
/// Past this distance the Necromancer walks to the corpse instead of raising
/// (`c3:18541`); inside it the raise starts at once (`:18551`).
pub const SEEK_RANGE: f32 = 320.0;
/// The role gate opens after this long without a blow (`c3:18486`).
pub const ROLE_QUIET: f32 = 8.0;
/// Inside this window after a blow only the one-faction branch can open it
/// (`c3:18487`).
pub const ROLE_GRACE: f32 = 1.5;
